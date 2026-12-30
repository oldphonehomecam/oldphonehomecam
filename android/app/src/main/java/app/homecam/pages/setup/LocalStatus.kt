/* Icon-anchored status header for LocalBox (searching, found + IP, multi-home, or missing). */
package app.homecam.pages.setup

import android.view.View
import android.widget.ImageView
import androidx.core.view.isVisible
import app.homecam.R
import app.homecam.components.Kind
import app.homecam.components.Ui
import app.homecam.components.button
import app.homecam.components.checkDrawable
import app.homecam.components.hostIp
import app.homecam.components.iconRow
import app.homecam.components.offlineDrawable
import app.homecam.components.quiet
import app.homecam.components.ringDrawable
import app.homecam.components.text
import app.homecam.models.Found

internal class LocalStatus(private val ui: Ui, cancelSwitch: () -> Unit) {
    private val ctx = ui.ctx
    private val icon = ImageView(ctx).apply { importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO }
    private val title = ui.text("", bold = true)
    private val detail = ui.quiet("", 14f).apply { fontFeatureSettings = "tnum" }
    private val cancelEdit = ui.button(ctx.getString(R.string.cancel), Kind.Quiet) { cancelSwitch() }
    val view: View = ui.iconRow(
        icon,
        20,
        ui.column().apply {
            addView(title)
            addView(detail, ui.gap(top = 2))
        },
        cancelEdit
    )

    fun show(f: Found?, many: Boolean, missing: Boolean, editing: Boolean) {
        cancelEdit.isVisible = editing
        val sz = ui.dp(20)
        val (draw, head, sub) = when {
            f != null -> Triple(
                checkDrawable(ui.ok, sz),
                ctx.getString(R.string.setup_home_found, f.name),
                ctx.getString(R.string.setup_home_found_detail, hostIp(f.url))
            )

            many -> Triple(ringDrawable(ui.ink, sz), ctx.getString(R.string.setup_which_home), "")

            missing -> Triple(
                offlineDrawable(ui.bad, sz),
                ctx.getString(R.string.setup_computer_missing),
                ctx.getString(R.string.setup_computer_missing_help)
            )

            else -> Triple(ringDrawable(ui.muted, sz), ctx.getString(R.string.setup_searching_computer), "")
        }
        icon.setImageDrawable(draw)
        title.text = head
        detail.text = sub
        detail.isVisible = sub.isNotEmpty()
    }
}
