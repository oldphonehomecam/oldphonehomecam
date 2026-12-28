/* The camera, recording in the background. */
package app.homecam.actions

import android.content.Intent
import androidx.camera.core.Preview
import androidx.lifecycle.LifecycleService
import app.homecam.Native
import app.homecam.adapters.core.cameraFolder
import app.homecam.adapters.notifications.CameraNotification
import app.homecam.adapters.notifications.clearStopped
import app.homecam.adapters.power.bootCount
import app.homecam.adapters.preferences.saveOff
import app.homecam.adapters.preferences.saveOn
import app.homecam.adapters.preferences.saved
import app.homecam.adapters.preferences.text
import app.homecam.models.CameraStatus
import app.homecam.models.Stop
import app.homecam.models.Stop.Why

/**
 * The camera, recording in the background: a foreground service, so it keeps going with the
 * screen off. Frames come from CameraX image analysis; each goes to the hardware H.264 encoder
 * at the set frame rate, and twice a second to the Rust core's detector. The core decides what
 * is kept and sends it to the home computer.
 */
class CameraService : LifecycleService() {
    companion object {
        /** The running service, for the screen. */
        @Volatile var running: CameraService? = null

        /** How the last run ended: null while on (or never ran). */
        @Volatile var ended: Stop? = null

        const val STOP = "app.homecam.STOP"
    }

    private val sign by lazy { CameraNotification(this, Intent(this, CameraService::class.java).setAction(STOP)) }
    private var camera: RunningCamera? = null

    /** The core's status now. */
    val status: CameraStatus get() = camera?.status ?: CameraStatus.NONE

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        super.onStartCommand(intent, flags, startId)
        if (intent?.action == STOP) return end(Stop(Why.Person))
        if (camera != null) return START_STICKY
        ended = null
        val computers = saved.text("computer")
        val homeId = saved.text("home_id")
        sign.name = saved.text("name")
        try {
            sign.start()
        } catch (_: RuntimeException) {
            // Android restarting it in the background (or the camera no longer allowed): a camera
            // starts only from the screen
            return end(Stop(Why.NoPermission))
        }
        val handle = try {
            Native.start(cameraFolder, computers, homeId, sign.name)
        } catch (e: IllegalStateException) {
            return end(Stop(Why.NotStarted, e.message.orEmpty()))
        }
        running = this
        val started = RunningCamera(this, handle, sign, LookForHome(this, homeId, computers)) { end(it) }
        camera = started
        // kept on disk: a camera that is "on" with no service was stopped by Android (an update,
        // a restart), and the screen and Restarted say so
        saved.saveOn(bootCount(this))
        clearStopped(this)
        started.start()
        return START_STICKY
    }

    /** It stops, for this reason. */
    private fun end(why: Stop): Int {
        ended = why
        stopSelf()
        return START_NOT_STICKY
    }

    /** Show the camera on [p] (the screen is open), or stop showing it (null). */
    fun showOn(p: Preview.SurfaceProvider?) {
        camera?.showOn(p)
    }

    override fun onDestroy() {
        running = null
        if (ended == null) ended = Stop(Why.Person)
        saved.saveOff(ended)
        camera?.stop()
        super.onDestroy()
    }
}
