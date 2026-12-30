/* Compact 2-column details fold with tabular numbers and TalkBack expand/collapse semantics. */
package app.homecam.pages.camera

import android.graphics.Paint
import android.os.Bundle
import android.view.Gravity
import android.view.View
import android.widget.LinearLayout
import androidx.core.view.AccessibilityDelegateCompat
import androidx.core.view.ViewCompat
import androidx.core.view.accessibility.AccessibilityNodeInfoCompat
import androidx.core.view.accessibility.AccessibilityNodeInfoCompat.ACTION_COLLAPSE
import androidx.core.view.accessibility.AccessibilityNodeInfoCompat.ACTION_EXPAND
import androidx.core.view.isVisible
import app.homecam.R
import app.homecam.components.Ui
import app.homecam.components.quiet
import app.homecam.components.text

/** Opened or closed, it asks for a [refresh]. */
class Details(private val ui: Ui, private val refresh: () -> Unit) {
    private val ctx = ui.ctx
    private var open = false
    private var shownKey = ""
    private val hint = ui.text(ctx.getString(R.string.camera_details_show), 14f, ui.ink, bold = true).apply {
        paintFlags = paintFlags or Paint.UNDERLINE_TEXT_FLAG
    }
    private val body = ui.column().apply {
        visibility = View.GONE
        setPadding(ui.dp(16), 0, ui.dp(16), ui.dp(8))
    }
    private val head = LinearLayout(ctx).apply {
        orientation = LinearLayout.HORIZONTAL
        gravity = Gravity.CENTER_VERTICAL
        minimumHeight = ui.dp(48)
        background = ui.ripple(null, radius = 12)
        setPadding(ui.dp(16), 0, ui.dp(16), 0)
        isClickable = true
        isFocusable = true
        addView(ui.text(ctx.getString(R.string.camera_details), bold = true), LinearLayout.LayoutParams(0, -2, 1f))
        addView(hint)
        setOnClickListener { toggle() }
    }
    val view = ui.panel(padding = 0).apply {
        addView(head)
        addView(body)
    }

    init {
        ViewCompat.setAccessibilityDelegate(
            head,
            object : AccessibilityDelegateCompat() {
                override fun onInitializeAccessibilityNodeInfo(host: View, info: AccessibilityNodeInfoCompat) {
                    super.onInitializeAccessibilityNodeInfo(host, info)
                    info.stateDescription = ctx.getString(if (open) R.string.a11y_expanded else R.string.a11y_collapsed)
                    info.addAction(if (open) ACTION_COLLAPSE else ACTION_EXPAND)
                }

                override fun performAccessibilityAction(host: View, action: Int, args: Bundle?): Boolean {
                    val want = (action == ACTION_EXPAND && !open) || (action == ACTION_COLLAPSE && open)
                    if (want) {
                        toggle()
                        return true
                    }
                    return super.performAccessibilityAction(host, action, args)
                }
            }
        )
    }

    private fun toggle() {
        open = !open
        shownKey = ""
        refresh()
    }

    fun show(details: List<Pair<String, String>>) {
        hint.text = ctx.getString(if (open) R.string.camera_details_hide else R.string.camera_details_show)
        body.isVisible = open
        val key = details.toString()
        if (!open || key == shownKey) return
        shownKey = key
        body.removeAllViews()
        val stack = ui.scale >= 1.5f
        for ((k, v) in details) {
            body.addView(ui.divider(), LinearLayout.LayoutParams(-1, ui.dp(1)))
            body.addView(row(k, v, stack))
        }
    }

    private fun row(k: String, v: String, stack: Boolean) = LinearLayout(ctx).apply {
        orientation = if (stack) LinearLayout.VERTICAL else LinearLayout.HORIZONTAL
        gravity = if (stack) Gravity.START else Gravity.CENTER_VERTICAL
        setPadding(0, ui.dp(8), 0, ui.dp(8))
        val label = ui.quiet(k, 14f)
        val value = ui.text(v, 14f).apply {
            fontFeatureSettings = "tnum"
            setTextIsSelectable(true)
            if (!stack) gravity = Gravity.END
        }
        if (stack) {
            addView(label)
            addView(value, ui.gap(top = 2))
        } else {
            addView(label, LinearLayout.LayoutParams(0, -2, 0.44f).apply { marginEnd = ui.dp(8) })
            addView(value, LinearLayout.LayoutParams(0, -2, 0.56f))
        }
    }
}
