/* Maps LocalWatch discovery state to its semantic icon, heading, and subtitle. */
package app.homecam.pages

import android.graphics.drawable.Drawable
import app.homecam.R
import app.homecam.components.Ui
import app.homecam.components.checkDrawable
import app.homecam.components.hostIp
import app.homecam.components.offlineDrawable
import app.homecam.components.ringDrawable
import app.homecam.models.Found

internal fun watchCardContent(
    ui: Ui,
    f: Found?,
    probing: Boolean,
    many: Boolean,
    missing: Boolean
): Triple<Drawable, String, String> {
    val ctx = ui.ctx
    val sz = ui.dp(24)
    return when {
        probing && f != null -> Triple(
            ringDrawable(ui.muted, sz),
            ctx.getString(R.string.camera_connecting),
            ctx.getString(R.string.setup_home_found_detail, hostIp(f.url))
        )

        f != null -> Triple(
            checkDrawable(ui.ok, sz),
            ctx.getString(R.string.watch_home_title, f.name),
            ctx.getString(R.string.watch_local_address, hostIp(f.url))
        )

        many -> Triple(
            ringDrawable(ui.ink, sz),
            ctx.getString(R.string.setup_which_home),
            ctx.getString(R.string.watch_pick_home)
        )

        missing -> Triple(
            offlineDrawable(ui.bad, sz),
            ctx.getString(R.string.watch_home_missing),
            ctx.getString(R.string.watch_check_wifi)
        )

        else -> Triple(
            ringDrawable(ui.muted, sz),
            ctx.getString(R.string.watch_searching),
            ctx.getString(R.string.watch_check_wifi)
        )
    }
}
