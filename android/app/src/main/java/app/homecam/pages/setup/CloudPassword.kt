/* Collapsible password sign-in drawer inside CloudBox, with Show/Hide, calm 2FA banner, and custom address. */
package app.homecam.pages.setup

import android.view.View
import android.view.inputmethod.EditorInfo
import androidx.annotation.StringRes
import androidx.core.view.isVisible
import androidx.core.widget.doOnTextChanged
import app.homecam.R
import app.homecam.adapters.preferences.saved
import app.homecam.components.FieldKind
import app.homecam.components.Kind
import app.homecam.components.button
import app.homecam.components.error
import app.homecam.components.field
import app.homecam.components.notice
import app.homecam.components.setInvalid
import app.homecam.components.showError
import app.homecam.config.DEFAULT_SERVER
import app.homecam.models.Notice
import app.homecam.models.Tone
import app.homecam.pages.Screen

class CloudPassword(private val screen: Screen, signIn: () -> Unit) {
    private val ctx = screen.activity
    private val ui = screen.ui
    var open = false
    var showCustom = false
    var needCode = false

    private val passwordField = ui.field(
        ctx.getString(R.string.setup_owner_password),
        ctx.getString(R.string.setup_owner_password_help),
        kind = FieldKind.Password,
        ime = EditorInfo.IME_ACTION_DONE,
        onAction = signIn
    )
    private val codeNotice = ui.notice(Notice(Tone.Info, ctx.getString(R.string.setup_code_required), "")).apply {
        accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
        visibility = View.GONE
    }
    private val codeField = ui.field(
        ctx.getString(R.string.setup_code),
        ctx.getString(R.string.setup_code_help),
        kind = FieldKind.Number,
        ime = EditorInfo.IME_ACTION_DONE,
        onAction = signIn
    )
    private val serverField = ui.field(
        ctx.getString(R.string.setup_server_address),
        ctx.getString(R.string.setup_default_server, DEFAULT_SERVER),
        kind = FieldKind.Uri,
        ime = EditorInfo.IME_ACTION_DONE,
        onAction = signIn
    )
    val server =
        serverField.second.apply { setText(ctx.saved.getString("server", DEFAULT_SERVER)?.ifBlank { DEFAULT_SERVER }) }
    val password = passwordField.second
    val code = codeField.second
    private val problem = ui.error()
    private val signInButton = ui.button(ctx.getString(R.string.setup_sign_in), Kind.Primary) { signIn() }
    private val customToggle = ui.button(ctx.getString(R.string.setup_custom_server), Kind.Quiet) {
        showCustom = !showCustom
        screen.refresh()
    }
    val view = ui.column().apply {
        visibility = View.GONE
        addView(passwordField.first, ui.gap(top = 8))
        addView(codeNotice, ui.gap(top = 12))
        addView(codeField.first.apply { visibility = View.GONE }, ui.gap(top = 10))
        addView(problem, ui.gap(top = 8))
        addView(signInButton, ui.gap(top = 12))
        addView(customToggle, ui.narrow(top = 4))
        addView(serverField.first.apply { visibility = View.GONE }, ui.gap(top = 8))
    }

    init {
        password.doOnTextChanged { _, _, _, _ -> password.setInvalid(ui, false) }
        code.doOnTextChanged { _, _, _, _ -> code.setInvalid(ui, false) }
    }

    fun refresh() {
        view.isVisible = open
        codeNotice.isVisible = needCode
        codeField.first.isVisible = needCode
        serverField.first.isVisible = showCustom
        customToggle.text =
            ctx.getString(if (showCustom) R.string.setup_hide_custom_server else R.string.setup_custom_server)
    }

    fun showError(text: String?, markPassword: Boolean = false, markCode: Boolean = false) {
        problem.showError(text)
        password.setInvalid(ui, markPassword && text != null)
        code.setInvalid(ui, markCode && text != null)
    }

    fun waits(@StringRes why: Int?) {
        signInButton.isEnabled = why == null
        signInButton.text = ctx.getString(why ?: R.string.setup_sign_in)
    }

    fun clearSecrets() {
        password.setText("")
        code.setText("")
        needCode = false
    }
}
