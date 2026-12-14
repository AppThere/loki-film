//! What one frame of playback costs through the C ABI today (AppThere/loki-text#156).
//!
//! Opens the demo project, then for each frame does what a playing monitor would: one `loki_call`
//! to move the playhead a frame, one `loki_render_page` for the picture, and frees both. It prints
//! the time each part takes at a few preview scales, beside the budget at the sequence's rate, and
//! what sending the same picture inside the JSON reply (base64) would add.
//!
//! `cargo run --release -p loki-ffi --example playback_cost [frames]`

use std::ffi::{CStr, CString, c_char};
use std::hint::black_box;
use std::time::{Duration, Instant};

use loki_ffi::{LokiSession, loki_buffer_free, loki_call, loki_render_page, loki_session_free, loki_session_new, loki_string_free};
use serde_json::Value;

fn call(s: *mut LokiSession, method: &str, params: &str) -> Result<Value, String> {
    let m = CString::new(method).map_err(|e| e.to_string())?;
    let p = CString::new(params).map_err(|e| e.to_string())?;
    // SAFETY: `s` is a live session from `loki_session_new`, used from this thread only; both
    // strings are NUL-terminated and outlive the call.
    let out: *mut c_char = unsafe { loki_call(s, m.as_ptr(), p.as_ptr()) };
    if out.is_null() {
        return Err("null reply".into());
    }
    // SAFETY: a NUL-terminated string from `loki_call`, read before it is freed.
    let text = unsafe { CStr::from_ptr(out) }.to_string_lossy().into_owned();
    // SAFETY: from `loki_call`, freed once.
    unsafe { loki_string_free(out) };
    let v: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    if v["ok"] == Value::Bool(true) { Ok(v["result"].clone()) } else { Err(v["error"].to_string()) }
}

/// Renders the frame at the playhead; returns its size and a copy of its bytes, as a JVM binding
/// would copy them into a `ByteArray`.
fn render(s: *mut LokiSession, scale: f32) -> Option<(u32, u32, Vec<u8>)> {
    let (mut w, mut h, mut pages) = (0u32, 0u32, 0u32);
    // SAFETY: as in `call`; the out-pointers are to locals.
    let p = unsafe { loki_render_page(s, 0, scale, &mut w, &mut h, &mut pages) };
    if p.is_null() {
        return None;
    }
    let len = w as usize * h as usize * 4;
    // SAFETY: `p` points to `len` bytes from `loki_render_page`, not yet freed.
    let copy = unsafe { std::slice::from_raw_parts(p, len) }.to_vec();
    // SAFETY: exactly what `loki_render_page` returned, freed once.
    unsafe { loki_buffer_free(p, len) };
    Some((w, h, copy))
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let n = (u32::from(c[0]) << 16) | (u32::from(*c.get(1).unwrap_or(&0)) << 8) | u32::from(*c.get(2).unwrap_or(&0));
        for i in 0..4 {
            if i <= c.len() {
                out.push(char::from(B64[(n >> (18 - 6 * i)) as usize & 63]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

/// Median and 95th percentile, in milliseconds.
fn summary(mut v: Vec<Duration>) -> (f64, f64) {
    v.sort();
    let at = |q: f64| ms(v[((v.len() - 1) as f64 * q).round() as usize]);
    (at(0.5), at(0.95))
}

fn main() {
    let frames: usize = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(120);
    let s = loki_session_new();
    if s.is_null() {
        eprintln!("no session");
        std::process::exit(1);
    }
    let run = |id: &str, params: &str| call(s, "engine.execute", &format!(r#"{{"command":"{id}","params":{params}}}"#));
    if let Err(e) = run("file.openDemoProject", "{}").and_then(|_| run("playhead.set", r#"{"frame":0}"#)) {
        eprintln!("demo project: {e}");
        std::process::exit(1);
    }
    let surface = call(s, "loki.surface", "{}").unwrap_or_default();
    let (sw, sh) = (surface["width"].as_u64().unwrap_or(0), surface["height"].as_u64().unwrap_or(0));
    // The demo sequence's rate (SequenceSettings::default()).
    let budget = 1000.0 / 23.976;
    println!("demo sequence {sw}x{sh} at 23.976 fps: {budget:.1} ms a frame; {frames} frames per row");
    println!("{:>6} {:>11} {:>14} {:>14} {:>14} {:>14}", "scale", "picture", "step (JSON)", "render+copy", "as base64", "total");
    for scale in [0.25f32, 0.5, 1.0] {
        // One warm-up frame: caches, the first decode.
        black_box(render(s, scale));
        let (mut step, mut draw, mut b64) = (Vec::new(), Vec::new(), Vec::new());
        let mut size = (0, 0);
        for _ in 0..frames {
            let t = Instant::now();
            if run("playhead.stepForward", "{}").is_err() {
                // The end of the sequence: back to the start, outside the timing.
                let _ = run("playhead.set", r#"{"frame":0}"#);
                continue;
            }
            step.push(t.elapsed());
            let t = Instant::now();
            let Some((w, h, px)) = render(s, scale) else {
                eprintln!("render failed at scale {scale}");
                std::process::exit(1);
            };
            draw.push(t.elapsed());
            size = (w, h);
            // What a JSON-only path would add: the picture as a base64 string in a reply, and
            // parsing it back out.
            let t = Instant::now();
            let reply = serde_json::json!({"ok": true, "result": {"width": w, "height": h, "rgba": base64(&px)}}).to_string();
            let back: Value = serde_json::from_str(&reply).unwrap_or_default();
            black_box(back["result"]["rgba"].as_str().map(str::len));
            b64.push(t.elapsed());
        }
        let (s50, s95) = summary(step);
        let (d50, d95) = summary(draw);
        let (b50, b95) = summary(b64);
        println!(
            "{scale:>6} {:>11} {:>14} {:>14} {:>14} {:>14}",
            format!("{}x{}", size.0, size.1),
            format!("{s50:.2} / {s95:.2}"),
            format!("{d50:.2} / {d95:.2}"),
            format!("{b50:.2} / {b95:.2}"),
            format!("{:.1}", s50 + d50),
        );
    }
    println!("(median / 95th percentile, ms; total = step + render+copy medians, without base64)");
    // SAFETY: from `loki_session_new`, freed once, not used after.
    unsafe { loki_session_free(s) };
}
