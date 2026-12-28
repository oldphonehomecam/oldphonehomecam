/* Starting the camera: the name, the permissions, the home, then the service that records. */
package app.homecam.pages.setup

import android.content.Intent
import androidx.core.content.ContextCompat
import app.homecam.R
import app.homecam.actions.CameraService
import app.homecam.actions.findHome
import app.homecam.adapters.preferences.saveCamera
import app.homecam.adapters.preferences.saveCloudPair
import app.homecam.adapters.preferences.text
import app.homecam.pages.Screen
import app.homecam.pages.askToBegin
import app.homecam.services.addresses
import app.homecam.services.secureFirst
import kotlin.concurrent.thread
import org.json.JSONObject

/** Before the service starts it does [stopScan]; once it runs, [showRecording]. */
class StartCamera(
    private val screen: Screen,
    private val ready: ReadyBox,
    private val local: LocalBox,
    private val stopScan: () -> Unit,
    private val showRecording: () -> Unit
) {
    private val ctx = screen.activity

    /** The home this phone was paired with before. */
    private class Before(val computer: String, val homeId: String, val home: String)

    fun begin() {
        val n = ready.name
        ready.showError(null)
        if (n.isEmpty() || n.length > 60) {
            ready.showError(
                ctx.getString(if (n.isEmpty()) R.string.camera_name_required else R.string.camera_name_too_long)
            )
            ready.askName()
            return
        }
        if (ctx.askToBegin()) return

        // Fast path: already paired to Cloud -> start recording immediately (no 10s LAN scan!)
        val before = Before(screen.saved.text("computer"), screen.saved.text("home_id"), screen.saved.text("home"))
        if (!screen.editHome && before.homeId.isNotEmpty() && before.computer.contains("/ws/camera")) {
            go(before.computer, before.homeId, before.home, "cloud")
            return
        }

        // Local Wi-Fi path: discover LAN home computer (10 s) or start with saved LAN home
        val a = local.address()
        ready.searching(true)
        thread {
            val (home, address) = findHome(a) { screen.look.found?.url }
            ctx.runOnUiThread { looked(home, address, before) }
        }
    }

    private fun looked(home: JSONObject?, address: String, before: Before) {
        ready.searching(false)
        when {
            home != null -> {
                val computers = secureFirst(home.optString("secure"), address)
                go(computers, home.getString("id"), home.getString("name"), "local")
            }

            before.homeId.isNotEmpty() && !screen.editHome ->
                go(addresses(listOf(address, before.computer)), before.homeId, before.home, "local")

            else -> {
                local.manual = true
                ready.showError(ctx.getString(R.string.setup_home_unreachable))
                screen.refresh()
            }
        }
    }

    private fun go(computers: String, homeId: String, home: String, mode: String) {
        stopScan()
        screen.editHome = false
        screen.saved.saveCamera(computers, ready.name, homeId, home, mode)
        CameraService.ended = null
        ContextCompat.startForegroundService(ctx, Intent(ctx, CameraService::class.java))
        screen.main.postDelayed({ showRecording() }, 500)
        screen.refresh()
    }

    /** The server let this phone in as a camera of a home: start, once it has a name. */
    fun paired(server: String, endpoint: String, homeId: String, homeName: String) {
        screen.saved.saveCloudPair(server, endpoint, homeId, homeName)
        screen.editHome = false
        screen.refresh()
        if (ready.name.isNotEmpty()) begin() else ready.askName()
    }
}
