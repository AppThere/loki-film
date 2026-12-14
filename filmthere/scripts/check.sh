#!/bin/sh
# Every check for Loki Film's Compose front end, as CI runs them. Needs Loki Text checked out beside this repository
# (../loki-text, for Loki Kit and the suite's versions), the Android SDK (ANDROID_HOME) and JDK 17 or later. On Linux,
# run it under `xvfb-run --auto-servernum` when there is no display.
set -eu
cd "$(dirname "$0")/.."
# Gradle builds the engine with cargo: a lockfile it had to change is not the one in the repository.
lock=$(cksum Cargo.lock)
cargo fmt --all --check
cargo clippy -p loki-ffi --all-targets --locked -- -D warnings
# A debug build, with its overflow checks and debug assertions: the bridge must turn any failure into an error.
cargo test -p loki-ffi --locked
# The app's tests run on the JVM against the real engine. They don't build what is only for Android, so its Kotlin is
# compiled, and its manifest and resources are processed.
./gradlew :app:jvmTest :app:compileDebugKotlinAndroid :app:processDebugResources --console=plain
[ "$lock" = "$(cksum Cargo.lock)" ] || { echo "The build changed filmthere/Cargo.lock: commit the change" >&2; exit 1; }
