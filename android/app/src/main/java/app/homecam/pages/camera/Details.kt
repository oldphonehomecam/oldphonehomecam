/* The details of a running camera, folded until someone opens them. */
package app.homecam.pages.camera

import android.view.Gravity
import android.view.View
import android.widget.LinearLayout
import androidx.core.view.isVisible
import app.homecam.R
import app.homecam.components.Ui
import app.homecam.components.quiet
import app.homecam.components.text

/** Opened or closed, it asks for a [refresh]. */
class Details(private val ui: Ui, refresh: () -> Unit) {
    private val ctx = ui.ctx
    private var open = false
    private var shownKey = ""
    private val hint = ui.text(ctx.getString(R.string.camera_details_show), 14f, ui.accent, bold = true)
    private val body = ui.column().apply {
        visibility = View.GONE
        setPadding(ui.dp(16), 0, ui.dp(16), ui.dp(12))
    }
    private val head = LinearLayout(ctx).apply {
        orientation = LinearLayout.HORIZONTAL
        gravity = Gravity.CENTER_VERTICAL
        minimumHeight = ui.dp(48)
        setPadding(ui.dp(16), 0, ui.dp(16), 0)
        isClickable = true
        isFocusable = true
        addView(ui.text(ctx.getString(R.string.camera_details), bold = true), LinearLayout.LayoutParams(0, -2, 1f))
        addView(hint)
        setOnClickListener {
            open = !open
            shownKey = ""
            refresh()
        }
    }
    val view = ui.column().apply {
        background = ui.round(ui.surface, 14)
        addView(head)
        addView(body)
    }

    fun show(details: List<Pair<String, String>>) {
        hint.text = ctx.getString(if (open) R.string.camera_details_hide else R.string.camera_details_show)
        body.isVisible = open
        val key = details.toString()
        if (!open || key == shownKey) return
        shownKey = key
        body.removeAllViews()
        for ((k, v) in details) {
            body.addView(ui.quiet(k, 14f), ui.gap(top = 8))
            body.addView(ui.text(v).apply { setTextIsSelectable(true) })
        }
    }
}
