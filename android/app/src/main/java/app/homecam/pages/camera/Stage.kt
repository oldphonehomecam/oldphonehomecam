/* The camera's picture on the screen: M4-clean top badges, QR reticle, and expanding overlays. */
package app.homecam.pages.camera

import android.graphics.Color
import android.text.TextUtils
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
import app.homecam.components.dotDrawable
import app.homecam.components.liveDot
import app.homecam.pages.Screen

/** Its button does [switchLens]. */
class Stage(screen: Screen, switchLens: () -> Unit) {
    private val ctx = screen.activity
    private val ui = screen.ui
    private val preview = PreviewView(ctx).apply {
        scaleType = PreviewView.ScaleType.FIT_CENTER
        contentDescription = ctx.getString(R.string.camera_preview_description)
    }
    private val badge = ui.badge().apply {
        maxLines = 1
        compoundDrawablePadding = ui.dp(6)
    }
    private val watching = ui.badge(dot = true).apply {
        text = ctx.getString(R.string.camera_viewer_badge)
        maxLines = 1
        ellipsize = TextUtils.TruncateAt.END
        visibility = View.GONE
    }
    private val topBar = stageTopBar(ui, badge, watching)
    private val reticle = QrReticle(ui).apply { visibility = View.GONE }
    private val qrCaption = ui.badge().apply {
        maxLines = 2
        gravity = Gravity.CENTER
        setPadding(ui.dp(12), ui.dp(6), ui.dp(12), ui.dp(6))
        visibility = View.GONE
    }
    private val lens = ui.button(ctx.getString(R.string.camera_switch_front), Kind.OnPicture) { switchLens() }
    private val overlay = StageOverlay(ui)
    private var lastRecKey = ""
    val overlayShown: Boolean get() = overlay.visible
    val view: View = FrameLayout(ctx).apply {
        background = ui.round(Color.BLACK, 12)
        clipToOutline = true
        addView(preview, FrameLayout.LayoutParams(-1, -1))
        addView(reticle, FrameLayout.LayoutParams(-1, -1))
        addView(topBar, FrameLayout.LayoutParams(-1, -2, Gravity.TOP))
        addView(qrCaption, margin(Gravity.BOTTOM or Gravity.CENTER_HORIZONTAL, 16, 12))
        addView(lens, margin(Gravity.BOTTOM or Gravity.END, 8, 8))
        addView(this@Stage.overlay.view, FrameLayout.LayoutParams(-1, -1))
    }
    val surface: Preview.SurfaceProvider get() = preview.surfaceProvider

    private fun margin(where: Int, x: Int, y: Int) =
        FrameLayout.LayoutParams(-2, -2, where).apply { setMargins(ui.dp(x), ui.dp(y), ui.dp(x), ui.dp(y)) }

    fun showRecording(recording: Boolean, live: Boolean) {
        if ("$recording:$live" == lastRecKey && topBar.isVisible && !overlay.visible) return
        lastRecKey = "$recording:$live"
        overlay.hide()
        setQr(false, false)
        lens.isVisible = false
        topBar.isVisible = true
        badge.isVisible = true
        badge.text = ctx.getString(if (recording) R.string.camera_recording_badge else R.string.camera_on_badge)
        val dot = if (recording) ui.liveDot() else ui.dotDrawable(ui.here)
        badge.setCompoundDrawablesRelativeWithIntrinsicBounds(dot, null, null, null)
        watching.isVisible = live
    }

    fun hideWatching() = run { watching.isVisible = false }

    /** Nothing records: aiming preview, or active QR viewfinder (hides lens switch while scanning). */
    fun showIdle(shown: Boolean, scanning: Boolean, locked: Boolean, lenses: Int, front: Boolean) {
        lastRecKey = ""
        val qr = shown && (scanning || locked) && !overlay.visible
        setQr(qr, locked)
        topBar.isVisible = shown && !qr && !overlay.visible
        badge.isVisible = topBar.isVisible
        badge.text = ctx.getString(R.string.camera_not_recording)
        badge.setCompoundDrawablesRelative(null, null, null, null)
        lens.isVisible = shown && !qr && lenses > 1 && !overlay.visible
        lens.text = ctx.getString(if (front) R.string.camera_switch_back else R.string.camera_switch_front)
    }

    private fun setQr(active: Boolean, locked: Boolean) {
        reticle.isVisible = active
        reticle.locked = locked
        qrCaption.isVisible = active
        if (active) qrCaption.text = ctx.getString(if (locked) R.string.setup_qr_found else R.string.setup_qr_aim)
    }

    fun say(what: String, more: String, label: String?, action: () -> Unit) {
        lastRecKey = ""
        overlay.show(what, more, label, action)
        topBar.isVisible = false
        setQr(false, false)
        lens.isVisible = false
    }

    fun sayNothing() = overlay.hide()
}
