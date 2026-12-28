/* Questions to the Rust core that need no running camera: this camera's id, and which home answers. */
package app.homecam.adapters.core

import android.content.Context
import app.homecam.Native
import org.json.JSONObject

/** Where the core keeps this camera's key, outbox and videos. */
val Context.cameraFolder: String get() = filesDir.resolve("camera").path

fun Context.cameraId(): String = Native.cameraId(cameraFolder)

/** The home that the home computer at [a] serves; null when none answers. */
fun askHome(a: String): JSONObject? {
    if (a.isEmpty()) return null
    return try {
        JSONObject(Native.discover(a))
    } catch (_: IllegalStateException) {
        null
    }
}
