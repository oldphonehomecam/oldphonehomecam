/* The Camera tab while it records: what it does, Stop, what is wrong, and the details. */
package app.homecam.pages.camera

import android.view.View
import android.widget.LinearLayout
import androidx.core.app.NotificationManagerCompat
import app.homecam.R
import app.homecam.actions.CameraWords
import app.homecam.components.Kind
import app.homecam.components.button
import app.homecam.components.dot
import app.homecam.components.notice
import app.homecam.components.quiet
import app.homecam.components.text
import app.homecam.models.Notice
import app.homecam.models.Tone
import app.homecam.pages.Screen
import app.homecam.pages.askToNotify

/** Its button does [stop]. */
class CameraOn(screen: Screen, stop: () -> Unit) {
    private val ctx = screen.activity
    private val ui = screen.ui
    private val headline = ui.text("", 18f, bold = true)
    private val sub = ui.quiet("", 14f)
    private val status = LinearLayout(ctx).apply {
        orientation = LinearLayout.HORIZONTAL
        accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
        addView(
            ui.dot(ui.live),
            LinearLayout.LayoutParams(ui.dp(10), ui.dp(10)).apply {
                topMargin = ui.dp(9)
                marginEnd = ui.dp(12)
            }
        )
        addView(
            ui.column().apply {
                addView(headline)
                addView(sub, ui.gap(top = 2))
            },
            LinearLayout.LayoutParams(0, -2, 1f)
        )
    }
    private val notices = ui.column()
    private var noticesKey = ""
    private val details = Details(ui) { screen.refresh() }
    val view = ui.column().apply {
        addView(status)
        addView(ui.button(ctx.getString(R.string.camera_stop), Kind.Danger) { stop() }, ui.gap(top = 12))
        addView(ui.quiet(ctx.getString(R.string.camera_screen_off_help), 14f), ui.gap(top = 8))
        addView(notices, ui.gap(top = 4))
        addView(details.view, ui.gap(top = 16))
    }

    fun show(words: CameraWords) {
        headline.text = words.headline
        sub.text = words.sub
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
