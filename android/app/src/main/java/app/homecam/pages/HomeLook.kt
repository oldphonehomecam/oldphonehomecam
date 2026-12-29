/* The look for homes on this Wi-Fi while the screen is open. */
package app.homecam.pages

import app.homecam.actions.findHome
import app.homecam.adapters.discovery.Discover
import app.homecam.models.Found
import kotlin.concurrent.thread

class HomeLook(private val screen: Screen) {
    private val foundList = mutableListOf<Found>()
    private val secureUrls = mutableMapOf<String, String>()
    private val probing = mutableSetOf<String>()

    /** Every distinct home this Wi-Fi announced. */
    val homes: List<Found> get() = synchronized(foundList) { foundList.toList() }

    /** The home chosen explicitly by the person when several exist on this Wi-Fi. */
    @Volatile var chosen: Found? = null
        private set

    /** The active home: chosen, matching the saved home id, or the only one found (never a guess among several). */
    val found: Found?
        get() {
            chosen?.let { return it }
            val list = homes
            val savedId = screen.saved.getString("home_id", "") ?: ""
            if (savedId.isNotEmpty()) list.firstOrNull { it.homeId == savedId }?.let { return it }
            return list.singleOrNull()
        }

    var looked = false
        private set

    private val discover = Discover(screen.activity) { f ->
        val added = synchronized(foundList) {
            val key = f.homeId.ifEmpty { f.url }
            if (foundList.none { it.homeId.ifEmpty { it.url } == key }) {
                foundList.add(f)
                true
            } else {
                false
            }
        }
        if (added) screen.activity.runOnUiThread { screen.refresh() }
    }

    fun choose(home: Found) {
        chosen = home
        screen.refresh()
    }

    fun pickAnother() {
        chosen = null
        screen.refresh()
    }

    fun start() {
        discover.start()
        sayWhenOver()
    }

    fun stop() = discover.stop()

    fun restart() {
        discover.stop()
        discover.start()
    }

    /** Looks from the start; [show] shows that it looks. */
    fun again(show: () -> Unit) {
        looked = false
        restart()
        show()
        sayWhenOver()
    }

    fun forget() {
        chosen = null
        synchronized(foundList) { foundList.clear() }
    }

    /** Returns the home's HTTPS address if known, probing `/api/discover` once in the background. */
    fun secureUrl(f: Found): String? {
        if (f.url.startsWith("https://")) return f.url
        secureUrls[f.url]?.let { return it.ifEmpty { null } }
        if (probing.add(f.url)) {
            thread {
                val url = findHome(f.url) { null }.first?.optString("secure").orEmpty()
                screen.activity.runOnUiThread {
                    secureUrls[f.url] = url
                    probing.remove(f.url)
                    screen.refresh()
                }
            }
        }
        return null
    }

    private fun sayWhenOver() {
        screen.main.postDelayed({
            looked = true
            screen.refresh()
        }, 8_000)
    }
}
