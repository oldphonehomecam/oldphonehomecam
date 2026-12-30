/* Collapsible manual home-address fallback inside LocalWatch for mDNS-blocked Wi-Fi networks. */
package app.homecam.pages

import android.content.Context
import android.content.Intent
import android.view.View
import android.view.inputmethod.EditorInfo
import androidx.core.net.toUri
import androidx.core.view.isVisible
import androidx.core.widget.doOnTextChanged
import app.homecam.R
import app.homecam.adapters.preferences.saved
import app.homecam.adapters.preferences.text
import app.homecam.components.FieldKind
import app.homecam.components.Kind
import app.homecam.components.button
import app.homecam.components.error
import app.homecam.components.field
import app.homecam.components.setInvalid
import app.homecam.components.showError
import app.homecam.services.addressToEdit

internal fun openWatchBrowser(ctx: Context, url: String) {
    runCatching { ctx.startActivity(Intent(Intent.ACTION_VIEW, "${url.trimEnd('/')}/watch".toUri())) }
}

internal class LocalWatchManual(private val screen: Screen) {
    private val ctx = screen.activity
    private val ui = screen.ui
    private var open = false
    private val field = ui.field(
        ctx.getString(R.string.setup_home_address),
        ctx.getString(R.string.setup_home_address_help),
        kind = FieldKind.Uri,
        ime = EditorInfo.IME_ACTION_GO,
        onAction = { submit() }
    )
    private val input = field.second.apply {
        setText(addressToEdit(ctx.saved.text("computer")))
        doOnTextChanged { _, _, _, _ ->
            setInvalid(ui, false)
            problem.showError(null)
        }
    }
    private val problem = ui.error()
    private val connect = ui.button(ctx.getString(R.string.watch_connect_manual), Kind.Secondary) { submit() }
    private val drawer = ui.column().apply {
        visibility = View.GONE
        addView(field.first, ui.gap(top = 8))
        addView(problem, ui.gap(top = 6))
        addView(connect, ui.gap(top = 10))
    }
    private val toggle = ui.button(ctx.getString(R.string.setup_manual_address), Kind.Quiet) {
        open = !open
        sync()
        if (open) input.requestFocus()
    }
    val view = ui.column().apply {
        visibility = View.GONE
        addView(toggle, ui.narrow(top = 4))
        addView(drawer)
    }

    fun show(visible: Boolean) {
        view.isVisible = visible
        if (!visible) open = false
        sync()
    }

    fun close(): Boolean {
        if (!open) return false
        open = false
        sync()
        return true
    }

    private fun sync() {
        drawer.isVisible = open
        toggle.text = ctx.getString(if (open) R.string.setup_hide_manual_address else R.string.setup_manual_address)
    }

    private fun submit() {
        problem.showError(null)
        connect.isEnabled = false
        connect.text = ctx.getString(R.string.camera_connecting)
        screen.look.probeManual(input.text.toString()) { ok ->
            connect.isEnabled = true
            connect.text = ctx.getString(R.string.watch_connect_manual)
            if (!ok) {
                input.setInvalid(ui, true)
                problem.showError(ctx.getString(R.string.setup_home_unreachable))
            }
        }
    }
}
