/* Looks for a home computer on this Wi-Fi before the camera starts. */
package app.homecam.actions

import app.homecam.adapters.core.askHome
import org.json.JSONObject

/** Asks the computer at [first], else the one [announced] meanwhile, for 10 s: the home that
 *  answered (null: none did), and the address asked last. Not on the main thread. */
fun findHome(first: String, announced: () -> String?): Pair<JSONObject?, String> {
    val until = System.currentTimeMillis() + 10_000
    var addr = first
    var home = askHome(addr)
    while (home == null && System.currentTimeMillis() < until) {
        Thread.sleep(if (addr.isEmpty()) 500 else 2_000)
        if (addr.isEmpty()) addr = announced() ?: ""
        home = askHome(addr)
    }
    return home to addr
}
