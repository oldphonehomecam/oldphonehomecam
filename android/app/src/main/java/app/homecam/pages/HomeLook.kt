/* The look for a home on this Wi-Fi while the screen is open. */
package app.homecam.pages

import app.homecam.adapters.discovery.Discover
import app.homecam.models.Found

class HomeLook(private val screen: Screen) {
    /** a home this Wi-Fi announced, and whether the first look (8 s) is over */
    @Volatile var found: Found? = null
        private set
    var looked = false
        private set
    private val discover = Discover(screen.activity) { f ->
        if (found == null) {
            found = f
            screen.activity.runOnUiThread { screen.refresh() }
        }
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
        found = null
    }

    private fun sayWhenOver() {
        screen.main.postDelayed({
            looked = true
            screen.refresh()
        }, 8_000)
    }
}
