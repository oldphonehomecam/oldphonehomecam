/* The Camera tab: this phone's picture, and beside or below it the setup or what the camera does. */
package app.homecam.pages.camera

import android.content.Intent
import androidx.core.content.edit
import androidx.core.view.isVisible
import app.homecam.actions.CameraService
import app.homecam.actions.CameraWords
import app.homecam.adapters.preferences.text
import app.homecam.models.HomeLink
import app.homecam.models.Stop
import app.homecam.pages.BEGIN
import app.homecam.pages.SCAN
import app.homecam.pages.Screen
import app.homecam.pages.keepRefusals
import app.homecam.pages.keepScreenOn
import app.homecam.pages.mayUseCamera
import app.homecam.pages.setup.Setup
import org.json.JSONObject

class CameraPage(private val screen: Screen) {
    private val ctx = screen.activity
    private val heading = Heading(screen)
    val setup: Setup = Setup(screen) { showRecording() }
    private val off = CameraOff(screen, setup)
    private val on = CameraOn(screen) { stopCamera() }
    private val stage = Stage(screen) { picture.switchLens() }
    private val picture: IdlePicture = IdlePicture(screen, stage, setup.scan)
    private val layout = CameraLayout(screen.ui, stage.view, listOf(heading.title, heading.lead, off.view, on.view))
    val view = layout.view

    /** The phone was turned: the picture goes beside the rest, or above it. */
    fun arrange() = layout.arrange()

    fun start() = picture.followTurns()

    fun stop() {
        picture.stopFollowing()
        CameraService.running?.showOn(null)
    }

    /** Shows the running camera's picture here. */
    fun showRecording() {
        CameraService.running?.showOn(stage.surface)
    }

    /** Another tab opens. */
    fun leave() {
        setup.scan.stop()
        if (CameraService.running != null) CameraService.running?.showOn(null) else picture.release()
    }

    /** The notification asked for it: starts the camera, if it's off and has a home. */
    fun startAgain() {
        if (CameraService.running == null &&
            !screen.saved.getString("home_id", "").isNullOrEmpty()
        ) {
            setup.starter.begin()
        }
    }

    private fun stopCamera() {
        CameraService.ended = Stop(Stop.Why.Person)
        ctx.stopService(Intent(ctx, CameraService::class.java))
        screen.refresh()
        setup.ready.focusStart()
    }

    /** What the person answered to Android's question about the permissions. */
    fun answered(code: Int, perms: Array<out String>, results: IntArray) {
        ctx.keepRefusals(perms, results)
        screen.previewOn = false
        val camera = ctx.mayUseCamera()
        when {
            code == BEGIN && camera -> setup.starter.begin()
            code == SCAN && camera -> setup.scan.start()
            else -> screen.refresh()
        }
    }

    fun refresh() {
        val service = CameraService.running
        val running = service != null
        heading.announce(running, view)
        off.view.isVisible = !running
        on.view.isVisible = running
        ctx.keepScreenOn(running)
        heading.refresh(running)
        if (service != null) return showOn(CameraWords(ctx, JSONObject(service.status), screen.saved.text("name")))
        stage.hideWatching()
        off.refresh()
        picture.refresh()
    }

    private fun showOn(words: CameraWords) {
        val link = words.link
        if (link is HomeLink.In &&
            link.home != screen.saved.getString("home", "")
        ) {
            screen.saved.edit { putString("home", link.home) }
        }
        stage.showRecording(words.recording, words.live)
        on.show(words)
    }
}
