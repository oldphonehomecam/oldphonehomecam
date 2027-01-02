/* What Android must allow a camera: the camera itself, and notifications. */
package app.homecam.pages

import android.Manifest
import android.app.Activity
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import android.provider.Settings
import androidx.core.content.ContextCompat
import androidx.core.content.edit
import app.homecam.actions.PushRegistration
import app.homecam.adapters.preferences.saved
import app.homecam.models.Mode

/** What was asked for, by the number Android answers with. */
const val BEGIN = 1
const val SHOW = 2
const val NOTIFY = 3
const val SCAN = 4

fun Activity.mayUseCamera(): Boolean = allows(Manifest.permission.CAMERA)

private fun Activity.allows(permission: String) =
    ContextCompat.checkSelfPermission(this, permission) == PackageManager.PERMISSION_GRANTED

private fun Activity.mayAskToNotify() = Build.VERSION.SDK_INT >= 33 && !saved.getBoolean("denied_notify", false)

/** Asks for what starting the camera still needs; false when nothing is missing. */
fun Activity.askToBegin(): Boolean {
    val need = buildList {
        add(Manifest.permission.CAMERA)
        if (mayAskToNotify()) add(Manifest.permission.POST_NOTIFICATIONS)
    }.filter { !allows(it) }
    if (need.isEmpty()) return false
    requestPermissions(need.toTypedArray(), BEGIN)
    return true
}

fun Activity.askToShowCamera() = requestPermissions(arrayOf(Manifest.permission.CAMERA), SHOW)

/** Android won't ask again: only its settings can allow the camera now. */
fun Activity.cameraRefusedForGood(): Boolean =
    saved.getBoolean("denied_camera", false) && !shouldShowRequestPermissionRationale(Manifest.permission.CAMERA)

fun Activity.askToNotify() {
    if (mayAskToNotify()) {
        requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), NOTIFY)
    } else {
        startActivity(
            Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE, packageName)
        )
    }
}

/** Ask once for Android 13+ notification permission on viewer-only phones receiving alert pushes. */
fun Activity.askToNotifyIfNeeded() {
    if (mayAskToNotify() && !allows(Manifest.permission.POST_NOTIFICATIONS)) {
        requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), NOTIFY)
    }
}

/** Register for cloud push alerts when in Cloud mode, then prompt once for notification permission on Android 13+. */
fun Activity.syncCloudPush(mode: Mode) {
    if (mode != Mode.Cloud) return
    PushRegistration.sync(this) { runOnUiThread { if (!isFinishing && !isDestroyed) askToNotifyIfNeeded() } }
}

/** Remembers each no. */
fun Activity.keepRefusals(perms: Array<out String>, results: IntArray) {
    perms.forEachIndexed { i, p ->
        if (results.getOrNull(i) == PackageManager.PERMISSION_DENIED) {
            when (p) {
                Manifest.permission.CAMERA -> saved.edit { putBoolean("denied_camera", true) }
                "android.permission.POST_NOTIFICATIONS" -> saved.edit { putBoolean("denied_notify", true) }
            }
        }
    }
}
