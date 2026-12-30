/* Starting the camera: the name, permissions, cancellable LAN search, then the recording service. */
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
import java.util.concurrent.atomic.AtomicBoolean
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
    private var activeCancel: AtomicBoolean? = null

    private class Before(val computer: String, val homeId: String, val home: String)

    fun begin() {
        val n = ready.name
        ready.showError(null)
        local.showError(null)
        if (n.isEmpty() || n.length > 60) {
            val err = if (n.isEmpty()) R.string.camera_name_required else R.string.camera_name_too_long
            ready.showError(ctx.getString(err))
            return ready.askName().let {}
        }
        if (ctx.askToBegin()) return
        val before = Before(screen.saved.text("computer"), screen.saved.text("home_id"), screen.saved.text("home"))
        if (!screen.editHome && before.homeId.isNotEmpty() && before.computer.contains("/ws/camera")) {
            return go(before.computer, before.homeId, before.home, "cloud")
        }
        val a = local.address()
        if (screen.look.homes.size > 1 && screen.look.found == null && a.isEmpty()) {
            local.showError(ctx.getString(R.string.setup_pick_home_first))
            return local.focusChoices()
        }
        val cancelFlag = AtomicBoolean(false)
        activeCancel = cancelFlag
        ready.searching(true)
        thread {
            val (home, address) = findHome(a, { cancelFlag.get() }) { screen.look.found?.url }
            ctx.runOnUiThread {
                if (cancelFlag.get()) return@runOnUiThread
                activeCancel = null
                looked(home, address, before)
            }
        }
    }

    /** Aborts an in-flight LAN search immediately; false when none was running. */
    fun cancelSearch(): Boolean {
        val flag = activeCancel ?: return false
        flag.set(true)
        activeCancel = null
        ready.searching(false)
        return true
    }

    private fun looked(home: JSONObject?, address: String, before: Before) {
        ready.searching(false)
        when {
            home != null -> go(
                secureFirst(home.optString("secure"), address),
                home.getString("id"),
                home.getString("name"),
                "local"
            )

            before.homeId.isNotEmpty() && !screen.editHome ->
                go(addresses(listOf(address, before.computer)), before.homeId, before.home, "local")

            else -> {
                local.manual = true
                local.showError(ctx.getString(R.string.setup_home_unreachable))
                screen.refresh()
                local.markInvalid()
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

    /** The home accepted this phone: start right away if already named, else focus the name & chips. */
    fun paired(server: String, endpoint: String, homeId: String, homeName: String) {
        screen.saved.saveCloudPair(server, endpoint, homeId, homeName)
        screen.editHome = false
        screen.refresh()
        if (ready.name.isNotEmpty()) begin() else ready.askName()
    }
}
