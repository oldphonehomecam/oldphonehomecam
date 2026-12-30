/* The look for homes on this Wi-Fi while the screen is open (mDNS + saved/manual LAN probe). */
package app.homecam.pages

import app.homecam.actions.findHome
import app.homecam.actions.probeOne
import app.homecam.actions.probeSaved
import app.homecam.adapters.discovery.Discover
import app.homecam.adapters.preferences.text
import app.homecam.models.Found
import app.homecam.services.typedAddress
import kotlin.concurrent.thread

class HomeLook(private val screen: Screen) {
    private val foundList = mutableListOf<Found>()
    private val secureUrls = mutableMapOf<String, String>()
    private val probing = mutableSetOf<String>()
    val homes: List<Found> get() = synchronized(foundList) { foundList.toList() }

    @Volatile var chosen: Found? = null
        private set

    /** The active home: chosen, matching the saved home id, or the only one found. */
    val found: Found?
        get() = chosen ?: homes.let { list ->
            val savedId = screen.saved.getString("home_id", "") ?: ""
            list.firstOrNull { savedId.isNotEmpty() && it.homeId == savedId } ?: list.singleOrNull()
        }

    var looked = false
        private set

    private val discover = Discover(screen.activity) { addFound(it) }
    private val timeout = Runnable {
        looked = true
        screen.refresh()
    }

    private fun addFound(f: Found, secure: String? = null, select: Boolean = false) {
        val added = synchronized(foundList) {
            val key = f.homeId.ifEmpty { f.url }
            foundList.none { it.homeId.ifEmpty { it.url } == key }.also { if (it) foundList.add(f) }
        }
        if (added || secure != null || select) {
            screen.activity.runOnUiThread {
                if (secure != null) secureUrls[f.url] = secure
                if (select) chosen = f
                screen.refresh()
            }
        }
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
        screen.main.removeCallbacks(timeout)
        discover.start()
        val saved = screen.saved.text("computer")
        if (saved.isNotBlank() && !saved.contains("/ws/camera")) {
            thread { probeSaved(saved)?.let { addFound(it.first, it.second) } }
        }
        screen.main.postDelayed(timeout, 8_000)
    }

    fun stop() {
        screen.main.removeCallbacks(timeout)
        discover.stop()
    }

    fun again(show: () -> Unit) {
        looked = false
        discover.stop()
        start()
        show()
    }

    fun forget() {
        chosen = null
        synchronized(foundList) { foundList.clear() }
    }

    /** Probes a typed LAN address on mDNS-blocked networks. */
    fun probeManual(raw: String, done: (Boolean) -> Unit) {
        val addr = typedAddress(raw)
        if (addr.isEmpty()) return done(false)
        thread {
            val hit = probeOne(addr)
            if (hit != null) addFound(hit.first, hit.second, select = true)
            screen.activity.runOnUiThread { done(hit != null) }
        }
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

    fun isProbing(f: Found): Boolean = !f.url.startsWith("https://") && probing.contains(f.url)
}
