/* Intents that open the app straight into the camera tab: notification start or a web pairing link. */
package app.homecam.pages

import android.content.Intent
import app.homecam.adapters.notifications.START
import app.homecam.adapters.qr.pairingCode
import app.homecam.models.Tab
import app.homecam.pages.camera.CameraPage

internal fun startsCamera(i: Intent?): Boolean =
    i?.getBooleanExtra(START, false) == true || (i?.action == Intent.ACTION_VIEW && !i.dataString.isNullOrBlank())

internal fun handleLaunchIntent(i: Intent?, screen: Screen, tabs: Tabs, camera: CameraPage) {
    if (i == null) return
    if (i.getBooleanExtra(START, false)) {
        i.removeExtra(START)
        screen.main.post {
            tabs.select(Tab.Camera)
            camera.startAgain()
        }
        return
    }
    if (i.action != Intent.ACTION_VIEW) return
    val raw = i.dataString ?: return
    val homeId = i.data?.getQueryParameter("home_id")
    i.data = null
    val qr = pairingCode(raw)
    screen.main.post {
        if (qr != null) {
            tabs.select(Tab.Camera)
            camera.setup.pairFromLink(qr)
        } else {
            tabs.openCameraFor(homeId)
        }
    }
}
