/* Stage helper messages (missing/busy camera, permissions) and QR lock-on haptic feedback. */
package app.homecam.pages.camera

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.os.Build
import android.provider.Settings
import android.view.HapticFeedbackConstants
import androidx.core.net.toUri
import app.homecam.R
import app.homecam.pages.askToShowCamera
import app.homecam.pages.cameraRefusedForGood

fun Stage.hapticConfirm() {
    val flag = if (Build.VERSION.SDK_INT >= 30) HapticFeedbackConstants.CONFIRM else HapticFeedbackConstants.VIRTUAL_KEY
    view.performHapticFeedback(flag)
}

fun Stage.sayMissing(ctx: Context) =
    say(ctx.getString(R.string.camera_missing), ctx.getString(R.string.camera_missing_help), null) {}

/** Another app has it; the button tries [again]. */
fun Stage.sayBusy(ctx: Context, again: () -> Unit) = say(
    ctx.getString(R.string.camera_busy),
    ctx.getString(R.string.camera_busy_help),
    ctx.getString(R.string.try_again)
) { again() }

/** The app may not use the camera: how to allow it. */
fun Stage.askForCamera(ctx: Activity) {
    if (ctx.cameraRefusedForGood()) {
        say(
            ctx.getString(R.string.camera_permission_blocked),
            ctx.getString(R.string.camera_permission_settings_help),
            ctx.getString(R.string.camera_open_settings)
        ) {
            ctx.startActivity(
                Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, "package:${ctx.packageName}".toUri())
            )
        }
    } else {
        say(
            ctx.getString(R.string.camera_permission_needed),
            ctx.getString(R.string.camera_permission_help),
            ctx.getString(R.string.camera_allow)
        ) { ctx.askToShowCamera() }
    }
}
