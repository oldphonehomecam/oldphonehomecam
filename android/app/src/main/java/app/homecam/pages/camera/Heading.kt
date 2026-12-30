/* The Camera tab's title, and the home it's for; it says aloud when the camera goes on or off. */
package app.homecam.pages.camera

import android.view.View
import android.view.accessibility.AccessibilityEvent
import androidx.core.view.isVisible
import app.homecam.R
import app.homecam.adapters.preferences.isPaired
import app.homecam.adapters.preferences.text
import app.homecam.components.h1
import app.homecam.components.quiet
import app.homecam.pages.Screen

class Heading(private val screen: Screen) {
    private val ctx = screen.activity
    private var wasOn = false
    val title = screen.ui.h1(ctx.getString(R.string.camera_setup_title))
    val lead = screen.ui.quiet()

    /** The camera went on or off since the last look: said through [page]. */
    fun announce(on: Boolean, page: View) {
        if (on == wasOn) return
        wasOn = on
        @Suppress("DEPRECATION")
        page.announceForAccessibility(
            ctx.getString(if (on) R.string.camera_announce_on else R.string.camera_announce_off)
        )
        if (on) {
            title.post {
                title.requestFocus()
                title.sendAccessibilityEvent(AccessibilityEvent.TYPE_VIEW_FOCUSED)
            }
        } else {
            screen.previewOn = false
        }
    }

    fun refresh(on: Boolean) {
        val saved = screen.saved
        val home = saved.text("home")
        title.text = if (on) saved.getString("name", "") else ctx.getString(R.string.camera_setup_title)
        lead.text = if (home.isNotEmpty() && saved.isPaired() && !screen.editHome) {
            val label = if (saved.getString("mode", "local") ==
                "cloud"
            ) {
                R.string.camera_for_cloud_home
            } else {
                R.string.camera_for_wifi_home
            }
            ctx.getString(label, home)
        } else {
            ""
        }
        lead.isVisible = lead.text.isNotEmpty()
    }
}
