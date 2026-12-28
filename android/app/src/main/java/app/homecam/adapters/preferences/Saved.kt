/* What the app keeps on this phone between runs: the home, the camera's name, the choices made. */
package app.homecam.adapters.preferences

import android.content.Context
import android.content.SharedPreferences
import androidx.core.content.edit
import app.homecam.config.DEFAULT_SERVER
import app.homecam.models.Stop

val Context.saved: SharedPreferences get() = getSharedPreferences("homecam", Context.MODE_PRIVATE)

/** The text kept as [key], empty when there is none. */
fun SharedPreferences.text(key: String): String = getString(key, "") ?: ""

fun SharedPreferences.isPaired(): Boolean =
    !getString("home_id", "").isNullOrEmpty() && !getString("computer", "").isNullOrEmpty()

fun SharedPreferences.serverOrigin(): String =
    getString("server", DEFAULT_SERVER)?.trim()?.ifBlank { DEFAULT_SERVER }?.trimEnd('/') ?: DEFAULT_SERVER

/** This phone was paired with a home on the server. */
fun SharedPreferences.saveCloudPair(server: String, endpoint: String, homeId: String, homeName: String) = edit {
    putString("server", server)
    putString("computer", endpoint)
    putString("home_id", homeId)
    putString("home", homeName)
    putString("mode", "cloud")
    remove("ended")
}

/** The camera that starts now: its name, its home, and where it sends. */
fun SharedPreferences.saveCamera(computers: String, name: String, homeId: String, home: String, mode: String) = edit {
    putString("computer", computers)
    putString("name", name)
    putString("home_id", homeId)
    putString("home", home)
    putString("mode", mode)
    remove("ended")
}

/** The camera is on, in this [boot] of the phone: with no service running later, Android stopped it. */
fun SharedPreferences.saveOn(boot: Int) = edit { putBoolean("on", true).putInt("boot", boot).remove("ended") }

/** The camera is off, and why. */
fun SharedPreferences.saveOff(why: Stop?) = edit { putBoolean("on", false).putString("ended", why?.toString()) }
