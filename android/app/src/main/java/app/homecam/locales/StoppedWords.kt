/* Why the camera stopped by itself, from the core's reason. */
package app.homecam.locales

import android.content.Context
import app.homecam.R

fun stopped(ctx: Context, failed: String): String = when {
    failed.contains("started again somewhere else") -> ctx.getString(R.string.camera_stopped_replaced)

    failed == "update" -> ctx.getString(R.string.camera_stopped_update)

    failed == "restart" -> ctx.getString(R.string.camera_stopped_restart)

    failed == "killed" -> ctx.getString(R.string.camera_stopped_android)

    // Recognize the reason already stored by older Android builds too.
    failed == "camera_permission_lost" || failed == "Android stopped it and didn't let it use the camera again." ->
        ctx.getString(R.string.camera_stopped_permission)

    failed.contains("removed this camera") -> ctx.getString(R.string.camera_stopped_removed)

    failed.startsWith("storage:") -> ctx.getString(R.string.camera_stopped_storage, failed.substringAfter(':').trim())

    failed.contains("encoder") -> ctx.getString(R.string.camera_stopped_encoder)

    failed.startsWith("start_failed:") || failed.startsWith("could not start:") ->
        ctx.getString(R.string.camera_stopped_start, failed.substringAfter(':').trim())

    else -> ctx.getString(R.string.camera_stopped_other, sentence(failed))
}
