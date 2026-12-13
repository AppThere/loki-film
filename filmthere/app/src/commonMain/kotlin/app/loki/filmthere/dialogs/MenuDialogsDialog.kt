package app.loki.filmthere.dialogs

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Checkbox
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Slider
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import com.appthere.loki.kit.SheetDialog
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

/**
 * Menu dialogs: translated from `panels/menu_dialogs.rs` (fn `show`, line 501) by egui2compose.
 *
 * The controls and their order are the desktop dialog's. NOT translated: the starting values (the
 * desktop reads them from its own state), anything it draws by hand, and enabling rules. The
 * parameter names are guessed from the Rust fields each control was bound to: check them against
 * the command's params doc before trusting OK.
 *   command: file.mediaProperties
 *   params:  {"items":[id]?}
 */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun MenuDialogsDialog(onRun: (command: String, params: JsonObject) -> Unit, onDismiss: () -> Unit) {
    var f0 by remember { mutableStateOf("") }
    var f1 by remember { mutableStateOf("") }
    var f2 by remember { mutableStateOf("") }
    var f3 by remember { mutableStateOf(false) }
    var f4 by remember { mutableStateOf("") }
    var f5 by remember { mutableStateOf(0.0f) }
    SheetDialog(
        "Menu dialogs", "", onDismiss,
        buttons = {
            TextButton(onClick = onDismiss) { Text("Cancel") }
            TextButton(onClick = {
                val params = buildJsonObject {
                if (f0.isNotBlank()) put("t", f0)
                if (f1.isNotBlank()) put("t", f1)
                if (f2.isNotBlank()) put("v", f2)
                put("on", f3)
                if (f4.isNotBlank()) put("v", f4)
                put("v", f5)
                }
                onRun("file.mediaProperties", params)
                onDismiss()
            }) { Text("OK") }
        },
    ) {
        Column(Modifier.verticalScroll(rememberScrollState()).padding(horizontal = 20.dp).padding(bottom = 12.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            OutlinedTextField(f0, { f0 = it }, label = { Text("Find") }, singleLine = true, modifier = Modifier.fillMaxWidth())
            OutlinedTextField(f1, { f1 = it }, label = { Text("T") }, singleLine = true, modifier = Modifier.fillMaxWidth())
            OutlinedTextField(f2, { f2 = it }, label = { Text("Project: {name}") }, singleLine = true, modifier = Modifier.fillMaxWidth())
            Row(Modifier.fillMaxWidth().clickable { f3 = !f3 }, verticalAlignment = Alignment.CenterVertically) {
                Checkbox(f3, { f3 = it })
                Text("Ingest")
            }
            OutlinedTextField(f4, { f4 = it }, label = { Text("Destination") }, singleLine = true, modifier = Modifier.fillMaxWidth())
            Text("Sensitivity" + ": " + (kotlin.math.round(f5 * 100f) / 100f), style = MaterialTheme.typography.labelLarge)
            Slider(f5, { f5 = it }, valueRange = minOf(0.0f, 100.0f)..maxOf(0.0f, 100.0f))
            // egui button "Browse…"
            // egui button "Same as Project"
        }
    }
}
