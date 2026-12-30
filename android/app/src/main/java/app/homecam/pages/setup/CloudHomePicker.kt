/* Inline warm card home picker for multi-home Cloud accounts (replaces OEM AlertDialog). */
package app.homecam.pages.setup

import android.view.Gravity
import android.view.View
import android.widget.LinearLayout
import androidx.core.view.isVisible
import app.homecam.R
import app.homecam.components.Kind
import app.homecam.components.Ui
import app.homecam.components.button
import app.homecam.components.choiceCard
import app.homecam.components.error
import app.homecam.components.h2
import app.homecam.components.quiet
import app.homecam.components.showError
import app.homecam.models.Home

class CloudHomePicker(private val ui: Ui) {
    private val ctx = ui.ctx
    private var onCancel: (() -> Unit)? = null
    private val heading = ui.h2(ctx.getString(R.string.setup_choose_home)).apply { isFocusable = true }
    private val cancel = ui.button(ctx.getString(R.string.cancel), Kind.Quiet) { close() }
    private val list = ui.column()
    private val status = ui.quiet(ctx.getString(R.string.setup_pairing), 14f).apply { visibility = View.GONE }
    private val problem = ui.error()
    val view = ui.column().apply {
        visibility = View.GONE
        addView(
            LinearLayout(ctx).apply {
                orientation = LinearLayout.HORIZONTAL
                gravity = Gravity.CENTER_VERTICAL
                addView(heading, LinearLayout.LayoutParams(0, -2, 1f))
                addView(cancel)
            }
        )
        addView(ui.quiet(ctx.getString(R.string.setup_choose_home_help), 14f), ui.gap(top = 4))
        addView(list, ui.gap(top = 8))
        addView(status, ui.gap(top = 10))
        addView(problem, ui.gap(top = 8))
    }

    var isOpen: Boolean = false
        private set

    fun open(homes: List<Home>, onPick: (Home) -> Unit, cancelAction: () -> Unit) {
        onCancel = cancelAction
        isOpen = true
        problem.showError(null)
        status.isVisible = false
        list.removeAllViews()
        for (h in homes) {
            list.addView(ui.choiceCard(h.name) { onPick(h) }, ui.gap(top = 8))
        }
        view.isVisible = true
        heading.post { heading.requestFocus() }
    }

    fun setBusy(busy: Boolean) {
        status.isVisible = busy
        cancel.isEnabled = !busy
        for (i in 0 until list.childCount) {
            val child = list.getChildAt(i)
            child.isEnabled = !busy
            child.alpha = if (busy) 0.45f else 1f
        }
    }

    fun showError(text: String?) = problem.showError(text)

    /** Closes the picker without touching the typed password. Returns true if it was open. */
    fun close(): Boolean {
        if (!isOpen) return false
        isOpen = false
        view.isVisible = false
        problem.showError(null)
        status.isVisible = false
        onCancel?.invoke()
        return true
    }
}
