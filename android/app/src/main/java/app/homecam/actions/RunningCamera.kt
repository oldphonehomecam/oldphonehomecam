/* The camera while it runs: the core, the phone's camera, its power, its voice, and the way home. */
package app.homecam.actions

import android.os.Handler
import android.os.Looper
import androidx.camera.core.Preview
import androidx.lifecycle.LifecycleService
import app.homecam.Native
import app.homecam.adapters.camera.RecordingCamera
import app.homecam.adapters.notifications.CameraNotification
import app.homecam.adapters.power.KeepAwake
import app.homecam.adapters.power.tellPower
import app.homecam.adapters.sound.startSpeaker
import org.json.JSONObject

/** The core runs already, as [handle]; when it fails, [failed] gets its reason. Main thread only. */
internal class RunningCamera(
    private val service: LifecycleService,
    private var handle: Long,
    private val sign: CameraNotification,
    private val search: LookForHome,
    private val failed: (why: String) -> Unit
) {
    private val main = Handler(Looper.getMainLooper())
    private val camera = RecordingCamera(service, main) { handle }
    private val speaker = startSpeaker(service, handle)
    private val awake = KeepAwake()

    @Volatile var status: String = "{}"
        private set
    private var ticks = 0

    /** seconds the camera hasn't been open (another app took it) */
    private var closedTicks = 0

    fun start() {
        awake.start(service)
        camera.start { tick() }
    }

    /** Once a second: status, power every 10 s, and a new pipeline when the size or rate changes. */
    private fun tick() {
        if (handle == 0L) return
        val s = JSONObject(Native.status(handle))
        if (s.optString("failed").isNotEmpty()) return failed(s.optString("failed"))
        // another app holds the camera: say so (a pipeline being rebuilt closes it for a moment)
        closedTicks = if (camera.open) 0 else closedTicks + 1
        if (closedTicks >= 3) s.put("blind", true)
        status = s.toString()
        search.tick(handle, away = s.optString("link").startsWith("not connected"))
        if (ticks % 10 == 0) tellPower(service, handle)
        camera.turn(fixed = if (s.isNull("orientation")) "" else s.optString("orientation"))
        camera.encodeAt(s.getJSONArray("encode").let { Pair(it.getInt(0), it.getInt(1)) })
        val words = CameraWords(service, s, sign.name)
        sign.say(words.headline, words.sub)
        ticks++
        main.postDelayed({ tick() }, 1000)
    }

    /** Show the camera on [p] (the screen is open), or stop showing it (null). */
    fun showOn(p: Preview.SurfaceProvider?) = camera.showOn(p)

    fun stop() {
        search.stop()
        camera.stopFollowing()
        main.removeCallbacksAndMessages(null)
        camera.letGo()
        val h = handle
        handle = 0
        camera.end {
            speaker.stop()
            if (h != 0L) Native.stop(h)
        }
        awake.stop()
    }
}
