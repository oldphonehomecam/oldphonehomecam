/* Why the camera stopped by itself, in words. */
package app.homecam.actions

import android.content.Context
import androidx.annotation.StringRes
import app.homecam.R
import app.homecam.models.Stop
import app.homecam.models.Stop.Why

/** The sentence for each reason; those in [withDetail] also say the stop's detail. */
@StringRes
fun stoppedText(why: Why): Int = when (why) {
    Why.Person -> R.string.camera_off_help
    Why.Replaced -> R.string.camera_stopped_replaced
    Why.Removed -> R.string.camera_stopped_removed
    Why.Storage -> R.string.camera_stopped_storage
    Why.Encoder -> R.string.camera_stopped_encoder
    Why.Updated -> R.string.camera_stopped_update
    Why.Restarted -> R.string.camera_stopped_restart
    Why.Killed -> R.string.camera_stopped_android
    Why.NoPermission -> R.string.camera_stopped_permission
    Why.NotStarted -> R.string.camera_stopped_start
}

/** The reasons whose sentence says what broke. */
val withDetail = setOf(Why.Storage, Why.NotStarted)

fun stopped(ctx: Context, stop: Stop): String = if (stop.why in withDetail) {
    ctx.getString(stoppedText(stop.why), stop.detail)
} else {
    ctx.getString(stoppedText(stop.why))
}
