/* Intents that open the app into Camera (start/pairing) or Watch/Alerts (deep links & notifications). */
package app.homecam.pages

import android.content.Intent
import app.homecam.adapters.notifications.START
import app.homecam.adapters.notifications.WATCH_URL
import app.homecam.adapters.preferences.serverOrigin
import app.homecam.adapters.qr.pairingCode
import app.homecam.models.Mode
import app.homecam.models.Tab
import app.homecam.pages.camera.CameraPage

private fun isWatchPath(path: String?): Boolean =
    path != null && (path == "/watch" || path == "/alerts" || path.startsWith("/watch/") || path.startsWith("/alerts/"))

internal fun startsCamera(i: Intent?): Boolean {
    if (i == null || !i.getStringExtra(WATCH_URL).isNullOrBlank()) return false
    if (i.getBooleanExtra(START, false)) return true
    return i.action == Intent.ACTION_VIEW && !i.dataString.isNullOrBlank() && !isWatchPath(i.data?.path)
}

internal fun handleLaunchIntent(i: Intent?, screen: Screen, tabs: Tabs, camera: CameraPage) {
    if (i == null) return
    val watchUrl = i.getStringExtra(WATCH_URL)
    when {
        !watchUrl.isNullOrBlank() -> {
            i.removeExtra(WATCH_URL)
            screen.main.post { openWatchDeepLink(watchUrl, screen, tabs, camera) }
        }

        i.getBooleanExtra(START, false) -> {
            i.removeExtra(START)
            screen.main.post {
                tabs.select(Tab.Camera)
                camera.startAgain()
            }
        }

        i.action == Intent.ACTION_VIEW -> handleViewIntent(i, screen, tabs, camera)
    }
}

private fun openWatchDeepLink(url: String, screen: Screen, tabs: Tabs, camera: CameraPage) {
    if (screen.mode != Mode.Cloud) camera.setup.selectMode(Mode.Cloud)
    tabs.select(Tab.Watch, save = false)
    val path = url.removePrefix(screen.saved.serverOrigin()).takeIf { it.startsWith("/") } ?: "/watch"
    tabs.openPage(path, force = true)
}

private fun handleViewIntent(i: Intent, screen: Screen, tabs: Tabs, camera: CameraPage) {
    val raw = i.dataString ?: return
    val path = i.data?.path
    val homeId = i.data?.getQueryParameter("home_id")
    i.data = null
    if (isWatchPath(path)) {
        screen.main.post { openWatchDeepLink(raw, screen, tabs, camera) }
        return
    }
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
