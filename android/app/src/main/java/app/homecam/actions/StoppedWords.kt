/* Why the camera stopped by itself, in words. */
package app.homecam.actions

import android.content.Context
import app.homecam.R
import app.homecam.models.Stop
import app.homecam.models.Stop.Why

fun stopped(ctx: Context, stop: Stop): String = when (stop.why) {
    Why.Person -> ctx.getString(R.string.camera_off_help)
    Why.Replaced -> ctx.getString(R.string.camera_stopped_replaced)
    Why.Removed -> ctx.getString(R.string.camera_stopped_removed)
    Why.Storage -> ctx.getString(R.string.camera_stopped_storage, stop.detail)
    Why.Encoder -> ctx.getString(R.string.camera_stopped_encoder)
    Why.Updated -> ctx.getString(R.string.camera_stopped_update)
    Why.Restarted -> ctx.getString(R.string.camera_stopped_restart)
    Why.Killed -> ctx.getString(R.string.camera_stopped_android)
    Why.NoPermission -> ctx.getString(R.string.camera_stopped_permission)
    Why.NotStarted -> ctx.getString(R.string.camera_stopped_start, stop.detail)
}
