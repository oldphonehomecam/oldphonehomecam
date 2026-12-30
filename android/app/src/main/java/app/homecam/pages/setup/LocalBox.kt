/* Joining the home computer on this Wi-Fi: icon-anchored status, IP choices, or manual address. */
package app.homecam.pages.setup

import android.view.View
import android.view.inputmethod.EditorInfo
import androidx.core.view.isVisible
import androidx.core.widget.doOnTextChanged
import app.homecam.R
import app.homecam.adapters.preferences.saved
import app.homecam.adapters.preferences.text
import app.homecam.components.FieldKind
import app.homecam.components.HomeChoices
import app.homecam.components.Kind
import app.homecam.components.button
import app.homecam.components.error
import app.homecam.components.field
import app.homecam.components.guideButton
import app.homecam.components.setInvalid
import app.homecam.components.showError
import app.homecam.pages.Screen
import app.homecam.services.addressToEdit
import app.homecam.services.typedAddress

class LocalBox(private val screen: Screen, cancelSwitch: () -> Unit) {
    private val ctx = screen.activity
    private val ui = screen.ui
    private val status = LocalStatus(ui, cancelSwitch)
    private val choices = HomeChoices(ui) {
        problem.showError(null)
        screen.look.choose(it)
    }
    private val pickAnother = ui.button(ctx.getString(R.string.watch_switch_home), Kind.Quiet) {
        screen.look.pickAnother()
    }.apply { visibility = View.GONE }
    private val field = ui.field(
        ctx.getString(R.string.setup_home_address),
        ctx.getString(R.string.setup_home_address_help),
        kind = FieldKind.Uri,
        ime = EditorInfo.IME_ACTION_NEXT
    )
    private val fieldBox = field.first.apply { visibility = View.GONE }
    private val computer = field.second.apply {
        setText(addressToEdit(ctx.saved.text("computer")))
        doOnTextChanged { _, _, _, _ ->
            setInvalid(ui, false)
            problem.showError(null)
        }
    }
    private val problem = ui.error()
    var manual = false
    private val toggle = ui.button(ctx.getString(R.string.setup_manual_address), Kind.Quiet) {
        manual = !manual
        screen.refresh()
        if (manual) computer.requestFocus()
    }
    private val guide = ui.guideButton()
    val view = ui.panel(padding = 16).apply {
        visibility = View.GONE
        addView(status.view)
        addView(choices.view, ui.gap(top = 8))
        addView(pickAnother, ui.narrow(top = 4))
        addView(fieldBox, ui.gap(top = 10))
        addView(problem, ui.gap(top = 8))
        addView(toggle, ui.narrow(top = 4))
        addView(guide, ui.narrow(top = 4))
    }

    fun closeManual(): Boolean {
        if (!manual) return false
        manual = false
        screen.refresh()
        return true
    }

    fun showError(text: String?) = problem.showError(text)

    fun focusChoices() {
        view.parent?.requestChildFocus(view, choices.view)
        choices.view.requestFocus()
    }

    fun markInvalid() {
        computer.setInvalid(ui, true)
        computer.requestFocus()
    }

    fun address(): String = (if (fieldBox.isVisible) typed() else "").ifEmpty { screen.look.found?.url ?: typed() }

    private fun typed() = typedAddress(computer.text.toString())

    fun refresh() {
        val f = screen.look.found
        val many = screen.look.homes.size > 1
        val missing = f == null && !many && screen.look.looked
        if (f != null) problem.showError(null)
        status.show(f, many, missing, screen.editHome)
        choices.show(if (f == null && many) screen.look.homes else emptyList())
        pickAnother.isVisible = f != null && many
        fieldBox.isVisible = manual || missing
        guide.isVisible = missing
        toggle.text = ctx.getString(if (manual) R.string.setup_hide_manual_address else R.string.setup_manual_address)
        toggle.isVisible = !missing
    }
}
