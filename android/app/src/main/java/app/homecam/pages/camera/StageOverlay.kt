/* Scrollable, high-contrast scrim card displayed inside Stage when the camera picture cannot be shown. */
package app.homecam.pages.camera

import android.graphics.Color
import android.view.Gravity
import android.view.View
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import androidx.core.graphics.toColorInt
import androidx.core.view.isVisible
import app.homecam.components.Kind
import app.homecam.components.Ui
import app.homecam.components.button
import app.homecam.components.offlineDrawable
import app.homecam.components.text
import app.homecam.components.todoDrawable

internal fun stageTopBar(ui: Ui, badge: View, watching: View) = LinearLayout(ui.ctx).apply {
    gravity = Gravity.CENTER_VERTICAL
    setPadding(ui.dp(8), ui.dp(8), ui.dp(8), ui.dp(8))
    addView(badge, LinearLayout.LayoutParams(-2, -2))
    val right = FrameLayout(ui.ctx).apply { addView(watching, FrameLayout.LayoutParams(-2, -2, Gravity.END)) }
    addView(right, LinearLayout.LayoutParams(0, -2, 1f).apply { marginStart = ui.dp(8) })
}

internal class StageOverlay(private val ui: Ui) {
    private val mark = ImageView(ui.ctx).apply { importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO }
    private val title = ui.text("", 18f, Color.WHITE, bold = true).apply { gravity = Gravity.CENTER }
    private val line = ui.text("", 14f, Color.WHITE).apply { gravity = Gravity.CENTER }
    private val button = ui.button("", Kind.Primary) {}.apply {
        setTextColor("#171613".toColorInt())
        background = ui.ripple(ui.round("#f1eee6".toColorInt(), 10), radius = 10)
        setPadding(ui.dp(20), ui.dp(12), ui.dp(20), ui.dp(12))
    }
    private var lastKey = ""
    val view: View = ScrollView(ui.ctx).apply {
        isFillViewport = true
        setBackgroundColor(Color.argb(128, 0, 0, 0))
        visibility = View.GONE
        val card = ui.column().apply {
            background = ui.round(ui.scrim, 12)
            gravity = Gravity.CENTER_HORIZONTAL
            setPadding(ui.dp(16), ui.dp(16), ui.dp(16), ui.dp(16))
            addView(mark, LinearLayout.LayoutParams(ui.dp(28), ui.dp(28)))
            addView(title, ui.gap(top = 8))
            addView(line, ui.gap(top = 6))
            addView(button, ui.narrow(top = 14))
        }
        val wrap = FrameLayout(ui.ctx).apply {
            setPadding(ui.dp(12), ui.dp(12), ui.dp(12), ui.dp(12))
            addView(card, FrameLayout.LayoutParams(-2, -2, Gravity.CENTER))
        }
        addView(wrap, FrameLayout.LayoutParams(-1, -2))
    }
    val visible: Boolean get() = view.isVisible

    fun show(what: String, more: String, label: String?, action: () -> Unit) {
        val key = "$what|$more|$label"
        if (view.isVisible && key == lastKey) return
        lastKey = key
        val sz = ui.dp(28)
        mark.setImageDrawable(if (label != null) todoDrawable(ui.here, sz) else offlineDrawable(Color.WHITE, sz))
        view.isVisible = true
        title.text = what
        line.text = more
        button.isVisible = label != null
        button.text = label ?: ""
        button.setOnClickListener { action() }
    }

    fun hide() {
        lastKey = ""
        view.isVisible = false
    }
}
