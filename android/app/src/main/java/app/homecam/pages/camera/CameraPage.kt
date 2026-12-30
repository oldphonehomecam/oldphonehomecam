/* The Camera tab: live preview, 3-metre status band when running, setup or ready controls when off. */
package app.homecam.pages.camera

import android.content.Intent
import androidx.core.content.edit
import app.homecam.actions.CameraService
import app.homecam.actions.CameraWords
import app.homecam.models.HomeLink
import app.homecam.models.Stop
import app.homecam.pages.BEGIN
import app.homecam.pages.SCAN
import app.homecam.pages.Screen
import app.homecam.pages.keepRefusals
import app.homecam.pages.keepScreenOn
import app.homecam.pages.mayUseCamera
import app.homecam.pages.setup.Setup

class CameraPage(private val screen: Screen) {
    private val ctx = screen.activity
    private val heading = Heading(screen)
    private val stage: Stage = Stage(screen) { picture.switchLens() }
    val setup: Setup = Setup(screen, { showRecording() }, { stage.hapticConfirm() })
    private val off = CameraOff(screen, setup)
    private val on = CameraOn(screen) { stopCamera() }
    private val picture: IdlePicture = IdlePicture(screen, stage, setup.scan)
    private val layout = CameraLayout(screen.ui, stage.view, heading, off, on)
    private var surfaceAttached = false
    val view = layout.view

    /** The phone was turned or keyboard state changed: rearrange layout cleanly. */
    fun arrange() = layout.arrange(
        running = CameraService.running != null,
        qrActive = screen.scanningQr || screen.qrLocked,
        showStartFooter = off.showStartFooter(),
        overlayShown = stage.overlayShown
    )

    fun start() = picture.followTurns()

    fun stop() {
        picture.stopFollowing()
        surfaceAttached = false
        CameraService.running?.showOn(null)
    }

    /** Shows the running camera's picture here. */
    fun showRecording() {
        val svc = CameraService.running ?: return
        svc.showOn(stage.surface)
        surfaceAttached = true
    }

    /** Another tab opens. */
    fun leave() {
        setup.scan.stop()
        surfaceAttached = false
        if (CameraService.running != null) CameraService.running?.showOn(null) else picture.release()
    }

    /** The notification asked for it: starts the camera, if it's off and has a home. */
    fun startAgain() {
        if (CameraService.running == null && !screen.saved.getString("home_id", "").isNullOrEmpty()) {
            setup.starter.begin()
        }
    }

    private fun stopCamera() {
        surfaceAttached = false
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
        ctx.keepScreenOn(running)
        heading.refresh(running)
        if (service != null) {
            if (!surfaceAttached) showRecording()
            layout.arrange(running = true, qrActive = false, showStartFooter = false)
            return showOn(CameraWords(ctx, service.status))
        }
        surfaceAttached = false
        stage.hideWatching()
        off.refresh()
        picture.refresh()
        arrange()
    }

    private fun showOn(words: CameraWords) {
        val link = words.link
        if (link is HomeLink.In && link.home != screen.saved.getString("home", "")) {
            screen.saved.edit { putString("home", link.home) }
        }
        stage.showRecording(words.recording, words.live)
        on.show(words)
    }
}
