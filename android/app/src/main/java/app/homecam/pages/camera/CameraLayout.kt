/* Camera tab spatial layout: top Band & pinned Stop when on, expanding/compact Stage & pinned Start when off. */
package app.homecam.pages.camera

import android.content.res.Configuration
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.ScrollView
import androidx.core.view.isVisible
import app.homecam.components.Ui

class CameraLayout(
    private val ui: Ui,
    private val stage: View,
    heading: Heading,
    private val off: CameraOff,
    private val on: CameraOn
) {
    private val leftPane = FrameLayout(ui.ctx).apply { setPadding(ui.dp(16), ui.dp(12), ui.dp(8), ui.dp(12)) }
    private val headBox = ui.column().apply {
        addView(heading.title)
        addView(heading.lead, ui.gap(top = 2))
    }
    private val topChrome = ui.column().apply {
        setPadding(ui.dp(16), ui.dp(12), ui.dp(16), ui.dp(8))
        addView(headBox)
        addView(on.top, ui.gap(top = 8))
    }
    private val scrollHeadSlot = FrameLayout(ui.ctx).apply { setPadding(0, ui.dp(4), 0, ui.dp(8)) }
    private val scrollStageSlot = FrameLayout(ui.ctx)
    private val rightPane = ui.column().apply {
        val body = ui.column().apply {
            setPadding(ui.dp(16), ui.dp(8), ui.dp(16), ui.dp(20))
            addView(scrollHeadSlot, ui.gap())
            addView(on.leadPrivacy, ui.gap(top = 2, bottom = 8))
            addView(scrollStageSlot, ui.gap(bottom = 12))
            addView(off.view)
            addView(on.belowStage)
        }
        val scroller = ScrollView(ui.ctx).apply { isFillViewport = true }.also { it.addView(body) }
        addView(topChrome, ui.gap())
        addView(scroller, LinearLayout.LayoutParams(-1, 0, 1f))
        addView(off.footer, ui.gap())
        addView(on.footer, ui.gap())
    }
    val view = LinearLayout(ui.ctx).apply {
        setBackgroundColor(ui.bg)
        addView(leftPane)
        addView(rightPane)
    }
    private var lastKey = ""
    private var lastStageH = -2

    fun arrange(running: Boolean, qrActive: Boolean, showStartFooter: Boolean, overlayShown: Boolean = false) {
        val cfg = ui.ctx.resources.configuration
        val standing = cfg.orientation == Configuration.ORIENTATION_PORTRAIT
        val compact = standing && (ui.scale >= 1.3f || cfg.screenHeightDp < 680)
        val key = "$standing:$running:$compact"
        if (key != lastKey) applyMode(key, standing, running, compact)
        if (standing) sizeStage(running, qrActive, overlayShown)
        on.leadPrivacy.isVisible = running
        on.belowStage.isVisible = running
        on.footer.isVisible = running
        off.view.isVisible = !running
        off.footer.isVisible = !running && showStartFooter
    }

    private fun sizeStage(running: Boolean, qrActive: Boolean, overlayShown: Boolean) {
        val want = when {
            !running && overlayShown -> -1
            running -> 200
            qrActive -> 280
            else -> 160
        }
        if (want == lastStageH) return
        lastStageH = want
        stage.minimumHeight = if (want < 0) ui.dp(180) else 0
        stage.layoutParams = FrameLayout.LayoutParams(-1, if (want < 0) -2 else ui.dp(want))
    }

    private fun applyMode(key: String, standing: Boolean, running: Boolean, compact: Boolean) {
        lastKey = key
        view.orientation = if (standing) LinearLayout.VERTICAL else LinearLayout.HORIZONTAL
        leftPane.isVisible = !standing
        leftPane.layoutParams = LinearLayout.LayoutParams(0, -1, 1f)
        rightPane.layoutParams = LinearLayout.LayoutParams(if (standing) -1 else 0, -1, if (standing) 0f else 1.2f)
        val pinHead = !standing || (running && !compact)
        move(headBox, if (pinHead) topChrome else scrollHeadSlot, if (pinHead) 0 else -1)
        topChrome.isVisible = pinHead || running
        on.top.isVisible = running
        scrollHeadSlot.isVisible = !pinHead
        scrollStageSlot.isVisible = standing
        move(stage, if (standing) scrollStageSlot else leftPane)
        if (!standing) stage.layoutParams = FrameLayout.LayoutParams(-1, -1)
        lastStageH = -2
    }

    private fun move(child: View, target: ViewGroup, index: Int = -1) {
        if (child.parent === target) return
        (child.parent as? ViewGroup)?.removeView(child)
        target.addView(child, index)
    }
}
