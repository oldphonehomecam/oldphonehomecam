/* Joining with a cloud account: QR-first CTA, collapsible password drawer, and inline home picker. */
package app.homecam.pages.setup

import android.widget.LinearLayout
import androidx.annotation.StringRes
import androidx.core.view.isVisible
import app.homecam.R
import app.homecam.components.Kind
import app.homecam.components.button
import app.homecam.models.Home
import app.homecam.pages.Screen

class CloudBox(
    private val screen: Screen,
    scan: () -> Unit,
    cancelScan: () -> Unit,
    signIn: () -> Unit,
    cancelSwitch: () -> Unit
) {
    private val ctx = screen.activity
    private val ui = screen.ui
    private val qr = CloudQrSection(screen, scan, cancelScan, cancelSwitch)
    val drawer = CloudPassword(screen, signIn)
    val picker = CloudHomePicker(ui)
    val server get() = drawer.server
    val password get() = drawer.password
    val code get() = drawer.code
    var needCode: Boolean
        get() = drawer.needCode
        set(value) {
            drawer.needCode = value
        }

    private val divider = ui.divider()
    private val passwordToggle = ui.button(ctx.getString(R.string.setup_password_toggle), Kind.Quiet) {
        drawer.open = !drawer.open
        screen.refresh()
        if (drawer.open) password.requestFocus()
    }
    private val mainContent = ui.column().apply {
        addView(qr.view)
        addView(divider, LinearLayout.LayoutParams(-1, ui.dp(1)).apply { topMargin = ui.dp(14) })
        addView(passwordToggle, ui.narrow(top = 6))
        addView(drawer.view)
    }
    val view = ui.panel(padding = 16).apply {
        addView(mainContent)
        addView(picker.view)
    }

    fun refresh() {
        val qrActive = screen.scanningQr || screen.qrLocked
        val picking = picker.isOpen && !qrActive
        mainContent.isVisible = !picking
        picker.view.isVisible = picking
        if (picking) return
        qr.refresh(qrActive, drawer.open)
        divider.isVisible = !qrActive
        passwordToggle.isVisible = !qrActive
        passwordToggle.text =
            ctx.getString(if (drawer.open) R.string.setup_password_toggle_open else R.string.setup_password_toggle)
        drawer.view.isVisible = !qrActive && drawer.open
        if (!qrActive) drawer.refresh()
    }

    fun openPassword() {
        drawer.open = true
        screen.refresh()
    }

    fun focusCancelScan() = qr.focusCancel()

    fun pickHome(homes: List<Home>, onPick: (Home) -> Unit, onCancel: () -> Unit) {
        picker.open(homes, onPick) {
            onCancel()
            screen.refresh()
        }
        screen.refresh()
    }

    fun closeSubState(): Boolean = when {
        picker.close() -> true.also { screen.refresh() }

        drawer.showCustom -> {
            drawer.showCustom = false
            screen.refresh()
            true
        }

        drawer.open -> {
            drawer.open = false
            screen.refresh()
            true
        }

        else -> false
    }

    fun showQrError(text: String?) = qr.showError(text)

    fun showError(text: String?, markPassword: Boolean = false, markCode: Boolean = false) {
        if (picker.isOpen) picker.showError(text) else drawer.showError(text, markPassword, markCode)
        if (text == null) qr.showError(null)
    }

    fun signInWaits(@StringRes why: Int?) = if (picker.isOpen) picker.setBusy(why != null) else drawer.waits(why)

    fun scanWaits(@StringRes why: Int?) = qr.waits(why)

    fun clearSecrets() {
        picker.close()
        drawer.clearSecrets()
    }
}
