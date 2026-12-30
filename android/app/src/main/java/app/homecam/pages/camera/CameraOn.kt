/* The Camera tab while it records: top 3-metre Band, scrollable notices/Details, pinned Stop. */
package app.homecam.pages.camera

import android.view.View
import android.widget.LinearLayout
import androidx.core.app.NotificationManagerCompat
import app.homecam.R
import app.homecam.actions.CameraWords
import app.homecam.components.Band
import app.homecam.components.Kind
import app.homecam.components.button
import app.homecam.components.notice
import app.homecam.components.quiet
import app.homecam.models.Notice
import app.homecam.models.Tone
import app.homecam.pages.Screen
import app.homecam.pages.askToNotify

/** Its pinned footer button does [stop] in 1 tap with zero scrolling. */
class CameraOn(private val screen: Screen, stop: () -> Unit) {
    private val ctx = screen.activity
    private val ui = screen.ui
    private val band = Band(ui)
    private val privacy = ui.quiet("", 14f)
    private val notices = ui.column()
    private var noticesKey = ""
    private val details = Details(ui) { screen.refresh() }

    val top: View = band
    val leadPrivacy: View = privacy
    val belowStage: View = ui.column().apply {
        addView(ui.quiet(ctx.getString(R.string.camera_screen_off_help), 14f))
        addView(notices, ui.gap(top = 4))
        addView(details.view, ui.gap(top = 12))
    }
    val footer: View = ui.column().apply {
        setBackgroundColor(ui.bg)
        addView(ui.divider(), LinearLayout.LayoutParams(-1, ui.dp(1)))
        addView(
            ui.button(ctx.getString(R.string.camera_stop), Kind.Danger) { stop() },
            LinearLayout.LayoutParams(-1, -2).apply {
                setMargins(ui.dp(16), ui.dp(12), ui.dp(16), ui.dp(24))
            }
        )
    }

    fun show(words: CameraWords) {
        val cloud = screen.saved.getString("mode", "local") == "cloud"
        privacy.text = ctx.getString(if (cloud) R.string.camera_privacy_cloud else R.string.camera_privacy_local)
        val look = when {
            words.stopped -> Band.Look.Off
            words.recording -> Band.Look.Recording
            else -> Band.Look.On
        }
        band.show(look, words.headline, words.sub, words.inTheWay)
        showNotices(words.notices)
        details.show(words.details)
    }

    private fun showNotices(list: List<Notice>) {
        val noNotify = !NotificationManagerCompat.from(ctx).areNotificationsEnabled()
        val key = list.joinToString("|") + noNotify
        if (key == noticesKey) return
        noticesKey = key
        notices.removeAllViews()
        for (n in list) notices.addView(ui.notice(n), ui.gap(top = 12))
        if (noNotify) {
            notices.addView(
                ui.notice(
                    Notice(
                        Tone.Warn,
                        ctx.getString(R.string.camera_notifications_off),
                        ctx.getString(R.string.camera_notifications_help)
                    ),
                    ui.button(ctx.getString(R.string.camera_allow_notifications)) { ctx.askToNotify() }
                ),
                ui.gap(top = 12)
            )
        }
    }
}
