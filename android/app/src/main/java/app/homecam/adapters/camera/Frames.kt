/* The recording camera's frames, on their own thread. */
package app.homecam.adapters.camera

import androidx.camera.core.ImageAnalysis
import androidx.camera.core.ImageProxy
import app.homecam.Native
import app.homecam.adapters.codec.Encoder
import java.util.concurrent.Executors

/** Each frame goes to the encoder at the set rate ([fps]), and to the core's detector, which may
 *  ask for a JPEG of it. [handle] is the running core's, 0 when it's off. */
internal class Frames(private val handle: () -> Long, private val fps: () -> Int) {
    private val thread = Executors.newSingleThreadExecutor()
    private var encoder: Encoder? = null
    private var nextFrameUs = 0L

    fun from(analysis: ImageAnalysis) = analysis.setAnalyzer(thread) { onFrame(it) }

    /** Ends the encoder: the next frame starts a new one. */
    fun restart() = thread.execute { stopEncoder() }

    /** Ends the encoder, then does [last] on the same thread, and takes no more frames. */
    fun end(last: () -> Unit) {
        thread.execute {
            stopEncoder()
            last()
        }
        thread.shutdown()
    }

    private fun stopEncoder() {
        encoder?.stop()
        encoder = null
    }

    private fun onFrame(img: ImageProxy) {
        img.use {
            val h = handle()
            if (h == 0L) return
            val tUs = img.imageInfo.timestamp / 1000
            val fps = fps().coerceIn(1, 30)
            val step = 1_000_000L / fps
            var enc = encoder
            if (enc == null || !enc.takes(img.width, img.height, fps)) {
                enc?.stop()
                enc = Encoder(h, img.width, img.height, fps)
                encoder = enc
                nextFrameUs = 0
            }
            if (tUs >= nextFrameUs - step / 10) {
                nextFrameUs = if (nextFrameUs + step < tUs) tUs + step else nextFrameUs + step
                enc.put(img, tUs)
            }
            val y = img.planes[0]
            for (ask in Native.gray(h, tUs, y.buffer, img.width, img.height, y.rowStride)) {
                Native.jpeg(h, ask, jpeg(img))
            }
        }
    }
}
