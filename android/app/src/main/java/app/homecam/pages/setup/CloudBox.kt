/* Joining with a cloud account: scan a QR code, or sign in with the password. */
package app.homecam.pages.setup

import android.view.View
import androidx.annotation.StringRes
import androidx.core.view.isVisible
import app.homecam.R
import app.homecam.actions.reasonWords
import app.homecam.adapters.http.DisplayError
import app.homecam.adapters.http.Refused
import app.homecam.adapters.preferences.saved
import app.homecam.components.Kind
import app.homecam.components.button
import app.homecam.components.error
import app.homecam.components.field
import app.homecam.components.showError
import app.homecam.components.text
import app.homecam.config.DEFAULT_SERVER
import app.homecam.pages.Screen

/** What each button does is given: [scan] a code, [cancelScan], [signIn] with what is typed. */
class CloudBox(private val screen: Screen, scan: () -> Unit, cancelScan: () -> Unit, signIn: () -> Unit) {
    private val ctx = screen.activity
    private val ui = screen.ui
    private var showCustomServer = false
    var needCode = false

    // Scan QR (primary, 0 typing) OR password sign-in (default server built-in)
    private val scanButton = ui.button(ctx.getString(R.string.setup_scan_qr), Kind.Primary) { scan() }
    private val cancelButton = ui.button(ctx.getString(R.string.setup_cancel_qr), Kind.Secondary) { cancelScan() }
        .apply { visibility = View.GONE }
    private val serverField =
        ui.field(
            ctx.getString(R.string.setup_server_address),
            ctx.getString(R.string.setup_default_server, DEFAULT_SERVER),
            uri = true
        )
    private val passwordField =
        ui.field(
            ctx.getString(R.string.setup_owner_password),
            ctx.getString(R.string.setup_password_help),
            password = true
        )
    private val codeField =
        ui.field(ctx.getString(R.string.setup_code), ctx.getString(R.string.setup_code_help), number = true)
    val server =
        serverField.second.apply { setText(ctx.saved.getString("server", DEFAULT_SERVER)?.ifBlank { DEFAULT_SERVER }) }
    val password = passwordField.second
    val code = codeField.second
    private val signInButton = ui.button(ctx.getString(R.string.setup_sign_in), Kind.Secondary) { signIn() }
    private val serverToggle = ui.button(ctx.getString(R.string.setup_custom_server), Kind.Quiet) {
        showCustomServer = !showCustomServer
        screen.refresh()
    }
    private val problem = ui.error()
    val view = ui.panel(padding = 16).apply {
        addView(ui.text(ctx.getString(R.string.setup_qr_help), 14f, ui.muted))
        addView(scanButton, ui.gap(top = 12))
        addView(cancelButton, ui.gap(top = 8))
        addView(passwordField.first, ui.gap(top = 16))
        addView(codeField.first.apply { visibility = View.GONE }, ui.gap(top = 12))
        addView(serverField.first.apply { visibility = View.GONE }, ui.gap(top = 12))
        addView(signInButton, ui.gap(top = 12))
        addView(problem, ui.gap(top = 8))
        addView(serverToggle, ui.narrow(top = 4))
    }

    fun refresh() {
        scanButton.isVisible = !screen.scanningQr
        cancelButton.isVisible = screen.scanningQr
        serverField.first.isVisible = showCustomServer
        serverToggle.text =
            ctx.getString(if (showCustomServer) R.string.setup_hide_custom_server else R.string.setup_custom_server)
        codeField.first.isVisible = needCode
    }

    /** Closes the custom server field on Back; false when it was already closed. */
    fun closeCustomServer(): Boolean {
        if (!showCustomServer) return false
        showCustomServer = false
        screen.refresh()
        return true
    }

    /** Null: what was wrong isn't any more. */
    fun showError(text: String?) = problem.showError(text)

    fun showError(error: Throwable, @StringRes fallback: Int) {
        val message = when (error) {
            is DisplayError -> ctx.getString(error.text, *error.args)
            is Refused -> reasonWords(ctx, error.reason)
            else -> ctx.getString(fallback)
        }
        showError(ctx.getString(R.string.setup_error_warning, message))
    }

    /** The sign-in button waits, and says for what; null: it can be pressed again. */
    fun signInWaits(@StringRes why: Int?) {
        signInButton.isEnabled = why == null
        signInButton.text = ctx.getString(why ?: R.string.setup_sign_in)
    }

    /** The same for the button that scans. */
    fun scanWaits(@StringRes why: Int?) {
        scanButton.isEnabled = why == null
        scanButton.text = ctx.getString(why ?: R.string.setup_scan_qr)
    }
}
