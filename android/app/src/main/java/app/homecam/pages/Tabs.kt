/* Which of the three tabs is open, and what each shows. */
package app.homecam.pages

import androidx.core.content.edit
import androidx.core.view.isVisible
import app.homecam.actions.CameraService
import app.homecam.adapters.preferences.serverOrigin
import app.homecam.adapters.preferences.text
import app.homecam.components.BottomBar
import app.homecam.components.WebPanel
import app.homecam.components.shell
import app.homecam.models.Mode
import app.homecam.models.Tab
import app.homecam.pages.camera.CameraPage

class Tabs(private val screen: Screen, private val web: WebPanel, private val camera: CameraPage) {
    private val watch = LocalWatch(screen, web) {
        camera.setup.selectMode(Mode.Cloud)
        select(Tab.Watch, save = false)
    }
    private val bar = BottomBar(screen.ui) { select(it) }
    private var returnTab: Tab? = null
    val view = screen.ui.shell(listOf(web.view, watch.view, camera.view), bar.view) { ime ->
        if (screen.imeOpen != ime) {
            screen.imeOpen = ime
            camera.arrange()
        }
    }

    /** The first tab: [before], the camera when running or [starts], else the last one used. */
    fun first(before: String?, starts: Boolean): Tab = when {
        before == null && (CameraService.running != null || starts) -> Tab.Camera
        (before ?: screen.saved.getString("tab", "camera")) == "watch" -> Tab.Watch
        (before ?: screen.saved.getString("tab", "camera")) == "account" && screen.mode == Mode.Cloud -> Tab.Account
        (before ?: screen.saved.getString("tab", "camera")) == "account" -> Tab.Watch
        else -> Tab.Camera
    }

    fun select(next: Tab, save: Boolean = true) {
        web.leaveFull()
        val same = screen.tab == next
        if (save && !same) returnTab = if (next == Tab.Camera) screen.tab else null
        if (screen.tab == Tab.Camera && next != Tab.Camera) camera.leave()
        screen.tab = next
        if (save) screen.saved.edit { putString("tab", next.name.lowercase()) }
        camera.view.isVisible = next == Tab.Camera
        val reset = !same || save
        when (next) {
            Tab.Watch -> if (screen.mode == Mode.Local) watch.refresh(same) else openPage("/watch", same, reset)

            Tab.Account -> openPage("/account", same, reset)

            Tab.Camera -> {
                watch.view.isVisible = false
                web.view.isVisible = false
                camera.showRecording()
                screen.refresh()
            }
        }
        style()
    }

    /** Escapes from an unreachable Cloud WebPanel straight into Local Wi-Fi Watch. */
    fun watchLocal() = camera.setup.selectMode(Mode.Local).also { select(Tab.Watch, save = false) }

    internal fun openPage(path: String, force: Boolean = false, resetHistory: Boolean = false) {
        watch.view.isVisible = false
        web.view.isVisible = true
        web.open("${screen.saved.serverOrigin()}$path", force = force, resetHistory = resetHistory)
    }

    /** Back within the open tab; false: there is nothing to go back to. */
    fun back(): Boolean = when {
        web.leaveFull() -> true
        screen.tab == Tab.Watch && screen.mode == Mode.Local && watch.back() -> true
        screen.tab != Tab.Camera -> web.goBack()
        camera.setup.back() -> true
        else -> returnTab?.takeIf { it != Tab.Camera }?.also { returnTab = null }?.let { select(it) } != null
    }

    /** A web page asks to record: with this phone, for that home. */
    fun openCameraFor(homeId: String?) {
        if (homeId.isNullOrBlank()) return select(Tab.Camera)
        camera.setup.signIn.pendingHome = homeId
        screen.mode = Mode.Cloud
        if (screen.saved.text("home_id") != homeId) {
            screen.editHome = true
            camera.setup.cloud.openPassword()
        }
        select(Tab.Camera)
    }

    /** The web page moved between watching and the settings by itself. */
    fun follow(path: String) {
        val next = when {
            screen.tab == Tab.Camera -> null
            path == "/watch" || path == "/alerts" -> Tab.Watch
            (path == "/account" || path == "/settings") && screen.mode == Mode.Cloud -> Tab.Account
            else -> null
        } ?: return
        if (screen.tab == next) return
        screen.tab = next
        screen.saved.edit { putString("tab", next.name.lowercase()) }
        style()
    }

    private fun style() = CameraService.running.let { svc ->
        bar.show(screen.tab, svc != null, svc?.status?.recording == true, screen.mode == Mode.Cloud)
    }

    fun refresh() {
        style()
        if (screen.tab == Tab.Camera) return camera.refresh()
        if (screen.tab == Tab.Watch && screen.mode == Mode.Local) watch.refresh()
        if (CameraService.running == null) screen.activity.keepScreenOn(false)
    }
}
