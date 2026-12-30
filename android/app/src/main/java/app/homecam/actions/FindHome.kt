/* Looks for a home computer on this Wi-Fi before the camera starts, or probes a known LAN address. */
package app.homecam.actions

import app.homecam.adapters.core.askHome
import app.homecam.models.Found
import org.json.JSONObject

/** Asks the computer at [first], else the one [announced] meanwhile, for 10 s (or until [cancelled]):
 *  the home that answered (null: none did), and the address asked last. Not on the main thread. */
fun findHome(first: String, cancelled: () -> Boolean = { false }, announced: () -> String?): Pair<JSONObject?, String> {
    val until = System.currentTimeMillis() + 10_000
    var addr = first
    var home = if (cancelled()) null else askHome(addr)
    while (home == null && !cancelled() && System.currentTimeMillis() < until) {
        val waitUntil = System.currentTimeMillis() + if (addr.isEmpty()) 500 else 2_000
        while (!cancelled() && System.currentTimeMillis() < waitUntil) {
            Thread.sleep(100)
        }
        if (cancelled()) break
        if (addr.isEmpty()) addr = announced() ?: ""
        home = askHome(addr)
    }
    return home to addr
}

/** Single fast probe of a LAN address; returns the Found home and its optional HTTPS URL. */
fun probeOne(url: String): Pair<Found, String>? {
    if (url.isBlank() || url.contains("/ws/camera")) return null
    val info = askHome(url) ?: return null
    val home = Found(info.optString("name").ifEmpty { "Home" }, url, info.optString("id"))
    return home to info.optString("secure")
}

/** Probes each saved local address (newline-separated) until one answers. */
fun probeSaved(saved: String): Pair<Found, String>? {
    for (line in saved.lineSequence()) {
        val url = line.trim()
        if (url.startsWith("http://") || url.startsWith("https://")) {
            probeOne(url)?.let { return it }
        }
    }
    return null
}
