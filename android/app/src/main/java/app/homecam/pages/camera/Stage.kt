/* The camera's picture on the screen, with its badges, the lens button, and a message in its place. */
package app.homecam.pages.camera

import android.graphics.Color
import android.view.Gravity
import android.view.View
import android.widget.FrameLayout
import androidx.camera.core.Preview
import androidx.camera.view.PreviewView
import androidx.core.view.isVisible
import app.homecam.R
import app.homecam.components.Kind
import app.homecam.components.badge
import app.homecam.components.button
import app.homecam.components.liveDot
import app.homecam.components.text
import app.homecam.pages.Screen

/** Its button does [switchLens]. */
class Stage(screen: Screen, switchLens: () -> Unit) {
    private val ctx = screen.activity
    private val ui = screen.ui
    private val preview = PreviewView(ctx).apply {
        scaleType = PreviewView.ScaleType.FIT_CENTER
        contentDescription = ctx.getString(R.string.camera_preview_description)
    }
    private val badge = ui.badge()
    private val watching = ui.badge().apply {
        text = ctx.getString(R.string.camera_viewer_badge)
        visibility = View.GONE
    }
    private val lens = ui.button(ctx.getString(R.string.camera_switch_front), Kind.OnPicture) { switchLens() }
        .apply { background = ui.round(ui.scrim, 6, 1, Color.argb(178, 255, 255, 255)) }
    private val title = ui.text("", 18f, Color.WHITE, bold = true).apply { gravity = Gravity.CENTER }
    private val line = ui.text("", 16f, Color.WHITE).apply { gravity = Gravity.CENTER }
    private val button = ui.button("", Kind.OnPicture) {}
    private val message = ui.column().apply {
        gravity = Gravity.CENTER
        setPadding(ui.dp(24), 0, ui.dp(24), 0)
        visibility = View.GONE
        addView(title)
        addView(line, ui.gap(top = 4))
        addView(button, ui.narrow(top = 12))
    }
    val view: View = FrameLayout(ctx).apply {
        background = ui.round(Color.BLACK, 14)
        clipToOutline = true
        addView(preview, FrameLayout.LayoutParams(-1, -1))
        addView(message, FrameLayout.LayoutParams(-1, -1))
        addView(badge, corner(Gravity.TOP or Gravity.START))
        addView(watching, corner(Gravity.TOP or Gravity.END))
        addView(lens, corner(Gravity.BOTTOM or Gravity.END))
    }

    /** Where CameraX draws the picture. */
    val surface: Preview.SurfaceProvider get() = preview.surfaceProvider

    private fun corner(where: Int) = FrameLayout.LayoutParams(-2, -2, where).apply {
        val pad = ui.dp(8)
        setMargins(pad, pad, pad, pad)
    }

    fun showRecording(recording: Boolean, live: Boolean) {
        message.isVisible = false
        lens.isVisible = false
        badge.isVisible = true
        badge.text = ctx.getString(if (recording) R.string.camera_recording_badge else R.string.camera_on_badge)
        badge.setCompoundDrawablesRelativeWithIntrinsicBounds(ui.liveDot(), null, null, null)
        badge.compoundDrawablePadding = ui.dp(6)
        watching.isVisible = live
    }

    fun hideWatching() {
        watching.isVisible = false
    }

    /** Nothing records: the picture is there only ([shown]) to point the phone, or to scan a code. */
    fun showIdle(shown: Boolean, scanning: Boolean, lenses: Int, front: Boolean) {
        badge.isVisible = shown && !message.isVisible
        badge.text = ctx.getString(if (scanning) R.string.setup_qr_aim else R.string.camera_not_recording)
        badge.setCompoundDrawablesRelative(null, null, null, null)
        lens.isVisible = shown && lenses > 1 && !message.isVisible
        lens.text = ctx.getString(if (front) R.string.camera_switch_back else R.string.camera_switch_front)
    }

    /** Says this in the picture's place, with a [label]led button when there is something to do. */
    fun say(what: String, more: String, label: String?, action: () -> Unit) {
        message.isVisible = true
        title.text = what
        line.text = more
        button.isVisible = label != null
        button.text = label ?: ""
        button.setOnClickListener { action() }
        badge.isVisible = false
        lens.isVisible = false
    }

    fun sayNothing() {
        message.isVisible = false
    }
}
