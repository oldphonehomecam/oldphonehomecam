/* The camera while it records: CameraX bound to the service, turned as the phone stands. */
package app.homecam.adapters.camera

import android.os.Handler
import androidx.camera.core.CameraState
import androidx.camera.core.ImageAnalysis
import androidx.camera.core.Preview
import androidx.camera.core.UseCase
import androidx.camera.lifecycle.ProcessCameraProvider
import androidx.core.content.ContextCompat
import androidx.lifecycle.LifecycleService
import app.homecam.Native
import app.homecam.adapters.preferences.saved
import app.homecam.models.CameraStatus
import app.homecam.models.Orientation

/** All of it runs on the main thread, except the frames. [handle] is the running core's, 0 when it's off. */
class RecordingCamera(private val service: LifecycleService, main: Handler, private val handle: () -> Long) {
    private var provider: ProcessCameraProvider? = null
    private var preview: Preview.SurfaceProvider? = null

    /** the bound use cases, turned with the screen (frames come out upright, however the phone stands) */
    private var analysis: ImageAnalysis? = null
    private var shown: Preview? = null
    private val sides = Sides(service)
    private val turns = ScreenTurns(service, main) { screenTurned() }

    @Volatile private var encode = Pair(0, 0)
    private val frames = Frames(handle) { encode.second }

    /** the camera is open (false: another app took it) */
    @Volatile var open = true
        private set
    private var wasOpen = false

    /** the side the frames should turn to, and the seconds it has held */
    private var wanted = -1
    private var wantedFor = 0

    /** Follows the phone's turns from now, and does [ready] once Android hands out the camera. */
    fun start(ready: () -> Unit) {
        turns.start()
        sides.watch()
        ProcessCameraProvider.getInstance(service).addListener({
            provider = ProcessCameraProvider.getInstance(service).get()
            ready()
        }, ContextCompat.getMainExecutor(service))
    }

    fun stopFollowing() {
        turns.stop()
        sides.stopWatching()
    }

    fun letGo() {
        provider?.unbindAll()
    }

    /** Ends the frames and the encoder, then does [last] on their thread. */
    fun end(last: () -> Unit) = frames.end(last)

    /** The screen turned: the picture on screen follows it. */
    private fun screenTurned() {
        val r = sides.ofScreen()
        shown?.let { if (it.targetRotation != r) it.targetRotation = r }
    }

    /** Every second: the frames (and so the video) follow how the phone stands ([fixed]: how the
     *  owner says it does), once it has stood so for 2 s and no video is being recorded (a video
     *  keeps one shape; the encoder restarts at the new one). */
    fun turn(fixed: Orientation?) {
        sides.fixed = fixed
        val r = sides.forFrames()
        if (r != wanted) {
            wanted = r
            wantedFor = 0
        } else {
            wantedFor++
        }
        val a = analysis ?: return
        if (a.targetRotation == r || wantedFor < 2) return
        // asked now, not from the last second's status: a video opening meanwhile keeps its shape
        if (CameraStatus.of(Native.status(handle())).recording) return
        a.targetRotation = r
        Native.turned(handle())
    }

    /** Record at this height and rate: a new pipeline when they change. */
    fun encodeAt(e: Pair<Int, Int>) {
        if (e == encode) return
        encode = e
        bind()
    }

    /** Show the camera on [p] (the screen is open), or stop showing it (null). */
    fun showOn(p: Preview.SurfaceProvider?) {
        preview = p
        if (provider != null && encode.first > 0) bind()
    }

    /** (Re)connect the camera with the current size, and the preview if the screen shows one. */
    private fun bind() {
        val prov = provider ?: return
        val size = sizeFor(encode.first)
        val turned = sides.forFrames()
        if (this.analysis.let { it != null && it.targetRotation != turned }) Native.turned(handle())
        val analysis = framesToRecord(size, turned)
        frames.from(analysis)
        this.analysis = analysis
        val lens = lens(front = service.saved.getBoolean("front", false))
        val cases = mutableListOf<UseCase>(analysis)
        shown = preview?.let { pictureOnScreen(size, sides.ofScreen(), it) }
        shown?.let { cases.add(it) }
        frames.restart()
        prov.unbindAll()
        val camera = prov.bindToLifecycle(service, lens, *cases.toTypedArray())
        camera.cameraInfo.cameraState.removeObservers(service)
        camera.cameraInfo.cameraState.observe(service) { opened(it.type == CameraState.Type.OPEN) }
    }

    private fun opened(now: Boolean) {
        // opened (first, again after another app let go, or a new pipeline): its picture
        // settling is not movement
        if (now && !wasOpen && handle() != 0L) Native.turned(handle())
        wasOpen = now
        open = now
    }
}
