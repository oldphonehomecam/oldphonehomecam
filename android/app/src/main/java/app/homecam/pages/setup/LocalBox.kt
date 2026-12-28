/* Joining the home computer on this Wi-Fi (self-hosted, no account needed): the one found, or its address typed. */
package app.homecam.pages.setup

import android.view.View
import androidx.core.view.isVisible
import app.homecam.R
import app.homecam.adapters.preferences.saved
import app.homecam.adapters.preferences.text
import app.homecam.components.Kind
import app.homecam.components.button
import app.homecam.components.field
import app.homecam.components.guideButton
import app.homecam.components.text
import app.homecam.pages.Screen
import app.homecam.services.addressToEdit
import app.homecam.services.typedAddress

class LocalBox(private val screen: Screen) {
    private val ctx = screen.activity
    private val ui = screen.ui
    private val foundLine = ui.text("")
    private val field =
        ui.field(
            ctx.getString(R.string.setup_home_address),
            ctx.getString(R.string.setup_home_address_help),
            uri = true
        )
    private val fieldBox = field.first.apply { visibility = View.GONE }
    private val computer = field.second.apply { setText(addressToEdit(ctx.saved.text("computer"))) }

    /** the person wants to type the address, or has to */
    var manual = false
    private val toggle = ui.button(ctx.getString(R.string.setup_manual_address), Kind.Quiet) {
        manual = !manual
        screen.refresh()
        if (manual) computer.requestFocus()
    }
    private val guide = ui.guideButton()
    val view = ui.panel(padding = 16).apply {
        visibility = View.GONE
        addView(foundLine)
        addView(fieldBox, ui.gap(top = 8))
        addView(toggle, ui.narrow(top = 6))
        addView(guide, ui.narrow(top = 4))
    }

    /** Where to look for the home computer: the address typed when its field shows, else the one found. */
    fun address(): String = (if (fieldBox.isVisible) typed() else "").ifEmpty { screen.look.found?.url ?: typed() }

    private fun typed() = typedAddress(computer.text.toString())

    fun refresh() {
        val f = screen.look.found
        val looked = screen.look.looked
        foundLine.text = when {
            f != null -> ctx.getString(
                R.string.setup_home_found,
                f.name,
                f.url.removePrefix("http://").substringBefore(':')
            )

            looked -> ctx.getString(R.string.setup_computer_missing)

            else -> ctx.getString(R.string.setup_searching_computer)
        }
        fieldBox.isVisible = manual || (f == null && looked)
        guide.isVisible = f == null && looked
        toggle.isVisible = !fieldBox.isVisible || manual
    }
}
