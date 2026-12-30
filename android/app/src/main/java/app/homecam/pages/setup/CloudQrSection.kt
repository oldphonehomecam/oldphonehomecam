/* QR-first pairing header and scan/cancel controls inside CloudBox. */
package app.homecam.pages.setup

import android.view.Gravity
import android.view.View
import android.widget.LinearLayout
import androidx.annotation.StringRes
import androidx.core.view.isVisible
import app.homecam.R
import app.homecam.components.Kind
import app.homecam.components.button
import app.homecam.components.error
import app.homecam.components.h2
import app.homecam.components.qrDrawable
import app.homecam.components.quiet
import app.homecam.components.restyle
import app.homecam.components.showError
import app.homecam.pages.Screen

class CloudQrSection(private val screen: Screen, scan: () -> Unit, stop: () -> Unit, exit: () -> Unit) {
    private val ctx = screen.activity
    private val ui = screen.ui
    private val cancelEdit = ui.button(ctx.getString(R.string.cancel), Kind.Quiet) { exit() }
    private val headerRow = LinearLayout(ctx).apply {
        orientation = LinearLayout.HORIZONTAL
        gravity = Gravity.CENTER_VERTICAL
        addView(ui.h2(ctx.getString(R.string.setup_cloud_title)), LinearLayout.LayoutParams(0, -2, 1f))
        addView(cancelEdit)
    }
    private val qrHelp = ui.quiet(ctx.getString(R.string.setup_qr_help), 14f)
    private val scanButton = ui.button(ctx.getString(R.string.setup_scan_qr), Kind.Primary) { scan() }
    private val qrProblem = ui.error()
    private val cancelButton = ui.button(ctx.getString(R.string.setup_cancel_qr), Kind.Secondary) { stop() }
        .apply { visibility = View.GONE }
    private var lastScanKind: Kind? = null
    val view = ui.column().apply {
        addView(headerRow)
        addView(qrHelp, ui.gap(top = 6))
        addView(scanButton, ui.gap(top = 12))
        addView(qrProblem, ui.gap(top = 8))
        addView(cancelButton)
    }

    fun refresh(qrActive: Boolean, passwordOpen: Boolean) {
        headerRow.isVisible = !qrActive
        cancelEdit.isVisible = screen.editHome && !qrActive
        qrHelp.isVisible = !qrActive
        scanButton.isVisible = !qrActive
        cancelButton.isVisible = qrActive
        cancelButton.isEnabled = !screen.qrLocked
        cancelButton.text = ctx.getString(if (screen.qrLocked) R.string.setup_pairing else R.string.setup_cancel_qr)
        val kind = if (passwordOpen) Kind.Secondary else Kind.Primary
        if (kind != lastScanKind) {
            lastScanKind = kind
            ui.restyle(scanButton, kind)
            val icon = qrDrawable(if (kind == Kind.Primary) ui.onInk else ui.ink, ui.dp(20))
            scanButton.setCompoundDrawablesRelativeWithIntrinsicBounds(icon, null, null, null)
            scanButton.compoundDrawablePadding = ui.dp(8)
        }
    }

    fun focusCancel() = cancelButton.post { cancelButton.requestFocus() }

    fun showError(text: String?) = qrProblem.showError(text)

    fun waits(@StringRes why: Int?) {
        scanButton.isEnabled = why == null
        scanButton.text = ctx.getString(why ?: R.string.setup_scan_qr)
    }
}
