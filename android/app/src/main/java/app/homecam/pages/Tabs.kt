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

    /** All of it: the open tab, and the bar below. */
    val view = screen.ui.shell(listOf(web.view, watch.view, camera.view), bar.view)

    /** The tab by its [name], as it was kept; the settings only with an account. */
    private fun named(name: String?): Tab = when (name) {
        "watch" -> Tab.Watch
        "account" -> if (screen.mode == Mode.Cloud) Tab.Account else Tab.Watch
        else -> Tab.Camera
    }

    /** The first tab: the one open [before], the camera when it runs or [starts], else the last one used. */
    fun first(before: String?, starts: Boolean): Tab = when {
        before != null -> named(before)

        CameraService.running != null || starts -> Tab.Camera

        // a new phone is here to become a camera
        else -> named(screen.saved.getString("tab", "camera"))
    }

    private fun keep(tab: Tab) = screen.saved.edit { putString("tab", tab.name.lowercase()) }

    fun select(next: Tab, save: Boolean = true) {
        web.leaveFull()
        val same = screen.tab == next
        val prev = screen.tab
        if (save && !same) returnTab = if (next == Tab.Camera) prev else null
        screen.tab = next
        if (save) keep(next)
        if (prev == Tab.Camera && next != Tab.Camera) camera.leave()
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

    private fun openPage(path: String, force: Boolean = false, resetHistory: Boolean = false) {
        watch.view.isVisible = false
        web.view.isVisible = true
        web.open("${screen.saved.serverOrigin()}$path", force = force, resetHistory = resetHistory)
    }

    /** Back within the open tab; false: there is nothing to go back to. */
    fun back(): Boolean = when {
        web.leaveFull() -> true

        screen.tab != Tab.Camera -> web.goBack()

        camera.setup.back() -> true

        else -> returnTab?.takeIf { it != Tab.Camera }?.also {
            returnTab = null
            select(it)
        } != null
    }

    /** A web page asks to record: with this phone, for that home. */
    fun openCameraFor(homeId: String?) {
        if (!homeId.isNullOrBlank()) {
            camera.setup.signIn.pendingHome = homeId
            screen.mode = Mode.Cloud
            if (screen.saved.text("home_id") != homeId) screen.editHome = true
        }
        select(Tab.Camera)
    }

    /** The web page moved between watching and the settings by itself. */
    fun follow(path: String) {
        if (screen.tab == Tab.Camera) return
        val next = when {
            path == "/watch" -> Tab.Watch
            path == "/account" || path == "/settings" -> if (screen.mode == Mode.Cloud) Tab.Account else return
            else -> return
        }
        if (screen.tab != next) {
            screen.tab = next
            keep(next)
            style()
        }
    }

    private fun style() =
        bar.show(screen.tab, recording = CameraService.running != null, withAccount = screen.mode == Mode.Cloud)

    fun refresh() {
        style()
        if (screen.tab == Tab.Camera) return camera.refresh()
        if (screen.tab == Tab.Watch && screen.mode == Mode.Local) watch.refresh()
        if (CameraService.running == null) screen.activity.keepScreenOn(false)
    }
}
