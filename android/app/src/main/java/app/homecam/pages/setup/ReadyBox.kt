/* Ready to record: the camera's name, Start, and the way to another home. */
package app.homecam.pages.setup

import androidx.core.view.isVisible
import app.homecam.R
import app.homecam.adapters.preferences.saved
import app.homecam.components.Kind
import app.homecam.components.button
import app.homecam.components.error
import app.homecam.components.field
import app.homecam.components.showError
import app.homecam.pages.Screen

/** The Start button does [begin]; the other one [switchHome]. */
class ReadyBox(screen: Screen, begin: () -> Unit, switchHome: () -> Unit) {
    private val ctx = screen.activity
    private val ui = screen.ui
    private val field = ui.field(ctx.getString(R.string.camera_name), ctx.getString(R.string.camera_name_help))
    private val nameField = field.second.apply { setText(ctx.saved.getString("name", "")) }
    private val problem = ui.error()
    private val start = ui.button(ctx.getString(R.string.camera_start), Kind.Primary) { begin() }
    private val switch = ui.button(ctx.getString(R.string.camera_switch_home), Kind.Quiet) { switchHome() }
    val view = ui.column().apply {
        addView(field.first)
        addView(problem, ui.gap(top = 4))
        addView(start, ui.gap(top = 12))
        addView(switch, ui.narrow(top = 4))
    }
    val name: String get() = nameField.text.toString().trim()

    fun showError(text: String?) = problem.showError(text)

    fun askName() {
        nameField.requestFocus()
    }

    fun focusStart() {
        start.post { start.requestFocus() }
    }

    fun canSwitch(yes: Boolean) {
        switch.isVisible = yes
    }

    /** Start waits while it looks for the home. */
    fun searching(now: Boolean) {
        start.isEnabled = !now
        start.text = ctx.getString(if (now) R.string.setup_searching_home else R.string.camera_start)
    }
}
