/* The phone's hardware H.264 encoder. */
package app.homecam.adapters.codec

import android.media.MediaCodec
import android.media.MediaCodecInfo
import android.media.MediaFormat
import android.os.Bundle
import androidx.camera.core.ImageProxy
import app.homecam.Native
import java.nio.ByteBuffer

/** The hardware H.264 encoder: frames in, Annex B out to the core (a thread drains it). */
class Encoder(private val handle: Long, private val w: Int, private val h: Int, private val fps: Int) {
    private val codec = MediaCodec.createEncoderByType(MediaFormat.MIMETYPE_VIDEO_AVC)

    @Volatile private var on = true

    /** when the last key frame was, or was asked for */
    @Volatile private var keyUs = 0L
    private val drain: Thread

    private companion object {
        /** one is due every 2 s */
        const val KEY_LATE_US = 2_200_000L
    }

    init {
        codec.configure(videoFormat(w, h, fps), null, null, MediaCodec.CONFIGURE_FLAG_ENCODE)
        codec.start()
        drain = Thread({ drainLoop() }, "homecam-encoder").apply { start() }
    }

    /** It takes frames of this size at this rate; for others a new one is needed. */
    fun takes(width: Int, height: Int, rate: Int): Boolean = w == width && h == height && fps == rate

    fun put(img: ImageProxy, tUs: Long) {
        if (!on) return
        // a video can only be cut at a key frame. Some older encoders make the first one and no
        // more, whatever the interval says: ask for each that is late
        if (keyUs != 0L && tUs - keyUs > KEY_LATE_US) {
            keyUs = tUs
            codec.setParameters(Bundle().apply { putInt(MediaCodec.PARAMETER_KEY_REQUEST_SYNC_FRAME, 0) })
        }
        val i = codec.dequeueInputBuffer(10_000)
        if (i < 0) return // the encoder is behind: skip this frame
        val dst = codec.getInputImage(i) ?: return codec.queueInputBuffer(i, 0, 0, tUs, 0)
        copyFrame(img, dst)
        codec.queueInputBuffer(i, 0, w * h * 3 / 2, tUs, 0)
    }

    private fun drainLoop() {
        val info = MediaCodec.BufferInfo()
        while (on) {
            val i = try {
                codec.dequeueOutputBuffer(info, 20_000)
            } catch (_: IllegalStateException) {
                break
            }
            if (i >= 0) {
                val buf = codec.getOutputBuffer(i)
                if (buf != null && info.size > 0) deliver(buf, info)
                codec.releaseOutputBuffer(i, false)
            }
        }
    }

    private fun deliver(buf: ByteBuffer, info: MediaCodec.BufferInfo) {
        if (info.flags and MediaCodec.BUFFER_FLAG_CODEC_CONFIG != 0) {
            val b = ByteArray(info.size)
            buf.position(info.offset)
            buf.get(b)
            Native.config(handle, b, w, h)
        } else {
            val key = info.flags and MediaCodec.BUFFER_FLAG_KEY_FRAME != 0
            if (key) keyUs = info.presentationTimeUs
            Native.sample(handle, info.presentationTimeUs, buf, info.offset, info.size, key)
        }
    }

    fun stop() {
        on = false
        drain.join(500)
        try {
            codec.stop()
        } catch (_: IllegalStateException) {}
        codec.release()
    }
}

private fun videoFormat(w: Int, h: Int, fps: Int): MediaFormat {
    val f = MediaFormat.createVideoFormat(MediaFormat.MIMETYPE_VIDEO_AVC, w, h)
    f.setInteger(MediaFormat.KEY_COLOR_FORMAT, MediaCodecInfo.CodecCapabilities.COLOR_FormatYUV420Flexible)
    f.setInteger(
        MediaFormat.KEY_BIT_RATE,
        if (h > 720) {
            4_000_000
        } else if (h > 480) {
            2_500_000
        } else {
            1_200_000
        }
    )
    f.setInteger(MediaFormat.KEY_FRAME_RATE, fps)
    f.setInteger(MediaFormat.KEY_I_FRAME_INTERVAL, 2)
    return f
}
