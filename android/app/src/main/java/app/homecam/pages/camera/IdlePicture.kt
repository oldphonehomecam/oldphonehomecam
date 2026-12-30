/* The camera's picture before it records: to point the phone, or to scan a QR code. */
package app.homecam.pages.camera

import androidx.camera.lifecycle.ProcessCameraProvider
import androidx.core.content.ContextCompat
import androidx.core.content.edit
import app.homecam.actions.CameraService
import app.homecam.adapters.camera.Lenses
import app.homecam.adapters.camera.ScreenTurns
import app.homecam.adapters.camera.screenRotation
import app.homecam.adapters.camera.show
import app.homecam.models.Tab
import app.homecam.pages.Screen
import app.homecam.pages.mayUseCamera
import app.homecam.pages.setup.QrScan
import com.google.common.util.concurrent.ListenableFuture
import java.util.concurrent.ExecutionException

class IdlePicture(private val screen: Screen, private val stage: Stage, private val scan: QrScan) {
    private val ctx = screen.activity
    private var boundForQr = false
    private var lenses = 0

    /** The screen's side when it last turned: the picture is shown anew only when that changes. */
    private var side = -1
    private val turns = ScreenTurns(ctx, screen.main) { turned() }

    private fun turned() {
        val r = ctx.screenRotation() ?: return
        if (r == side) return
        side = r
        if (CameraService.running == null) again()
    }

    fun refresh() {
        if (!screen.previewOn || boundForQr != screen.scanningQr) show()
        stage.showIdle(
            screen.previewOn,
            screen.scanningQr,
            screen.qrLocked,
            lenses,
            front = screen.saved.getBoolean("front", false)
        )
    }

    private fun show() {
        val allowed = ctx.mayUseCamera()
        if (allowed && screen.saved.contains("denied_camera")) screen.saved.edit { remove("denied_camera") }
        if (!allowed) return stage.askForCamera(ctx)
        screen.previewOn = true
        boundForQr = screen.scanningQr
        val wantQr = screen.scanningQr
        val future = ProcessCameraProvider.getInstance(ctx)
        future.addListener(
            { if (CameraService.running == null) show(future, wantQr) },
            ContextCompat.getMainExecutor(ctx)
        )
    }

    private fun show(future: ListenableFuture<ProcessCameraProvider>, wantQr: Boolean) {
        try {
            val prov = future.get()
            val there = Lenses(prov)
            lenses = there.count
            if (lenses == 0) {
                stage.sayMissing(ctx)
                return
            }
            val frames = if (wantQr) scan::frames else null
            prov.show(ctx, there, screen.saved.getBoolean("front", false), stage.surface, frames)
            stage.sayNothing()
        } catch (_: IllegalStateException) {
            stage.sayBusy(ctx) { again() }
        } catch (_: IllegalArgumentException) {
            stage.sayBusy(ctx) { again() }
        } catch (_: ExecutionException) {
            stage.sayBusy(ctx) { again() }
        }
        screen.refresh()
    }

    /** Shows it anew: the lens, the side or the use changed. */
    fun again() {
        screen.previewOn = false
        screen.refresh()
    }

    fun switchLens() {
        screen.saved.edit { putBoolean("front", !screen.saved.getBoolean("front", false)) }
        again()
    }

    /** Lets go of the camera: another tab is open. */
    fun release() {
        if (!screen.previewOn) return
        screen.previewOn = false
        val future = ProcessCameraProvider.getInstance(ctx)
        future.addListener({
            if (screen.tab != Tab.Camera && CameraService.running == null) runCatching { future.get().unbindAll() }
        }, ContextCompat.getMainExecutor(ctx))
    }

    fun followTurns() = turns.start()

    fun stopFollowing() = turns.stop()
}
