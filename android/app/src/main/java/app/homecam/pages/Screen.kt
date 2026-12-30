/* What the parts of the app's one screen share. */
package app.homecam.pages

import android.app.Activity
import android.content.SharedPreferences
import android.os.Handler
import android.os.Looper
import android.view.WindowManager
import androidx.appcompat.app.AppCompatActivity
import app.homecam.adapters.preferences.saved
import app.homecam.components.Ui
import app.homecam.models.Mode
import app.homecam.models.Tab

/** The activity, its look, what is chosen now, and how to show it all again. Main thread only,
 *  but for [scanningQr] and [qrLocked]. */
class Screen(val activity: AppCompatActivity, val ui: Ui) {
    val main = Handler(Looper.getMainLooper())
    val saved: SharedPreferences get() = activity.saved
    var mode = if (saved.getString("mode", "local") == "cloud") Mode.Cloud else Mode.Local
    var tab = Tab.Watch

    /** the home this phone was paired with is being changed */
    var editHome = false

    @Volatile var scanningQr = false

    /** a QR code was just decoded and /api/pair is in flight (keeps viewfinder locked green) */
    @Volatile var qrLocked = false

    /** the soft keyboard is open: hide pinned footers so the active field stays clear */
    var imeOpen = false

    /** the camera's picture shows (or is about to) while nothing records */
    var previewOn = false
    val look = HomeLook(this)

    /** Shows the state as it is now, in every part. */
    var refresh: () -> Unit = {}
}

/** The screen stays lit while it shows a running camera. */
fun Activity.keepScreenOn(on: Boolean) {
    if (on) {
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
    } else {
        window.clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
    }
}
