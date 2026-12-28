/* The owner's voice on the phone's speaker. */
package app.homecam.adapters.sound

import android.content.Context
import android.media.AudioAttributes
import android.media.AudioDeviceInfo
import android.media.AudioFormat
import android.media.AudioManager
import android.media.AudioTrack
import android.os.SystemClock
import android.util.Log
import app.homecam.Native
import app.homecam.R

/** Plays what the owner says on the phone's own speaker, at the volume they chose: the phone's
 *  media volume goes there while it plays, and back after (an old phone in a corner is often
 *  turned all the way down). */
class Speaker(private val handle: Long, private val audio: AudioManager, private val playbackError: String) {
    @Volatile private var on = true

    // whatever the phone's audio throws, the owner hears that it failed and the next one still plays
    @Suppress("TooGenericExceptionCaught")
    private val thread = Thread({
        while (on) {
            val v = Native.voice(handle) ?: continue
            try {
                play(v)
            } catch (e: RuntimeException) {
                Log.w("homecam", "voice", e)
                Native.voiced(handle, playbackError)
            }
        }
    }, "homecam-voice").apply { start() }

    /** [v]: percent, then the samples. */
    private fun play(v: ShortArray) {
        val n = v.size - 1
        val track = AudioTrack.Builder()
            .setAudioAttributes(
                AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_MEDIA).setContentType(
                    AudioAttributes.CONTENT_TYPE_SPEECH
                ).build()
            )
            .setAudioFormat(
                AudioFormat.Builder().setEncoding(AudioFormat.ENCODING_PCM_16BIT).setSampleRate(RATE).setChannelMask(
                    AudioFormat.CHANNEL_OUT_MONO
                ).build()
            )
            .setTransferMode(AudioTrack.MODE_STATIC)
            .setBufferSizeInBytes(n * 2)
            .build()
        val before = audio.getStreamVolume(AudioManager.STREAM_MUSIC)
        val wanted = (audio.getStreamMaxVolume(AudioManager.STREAM_MUSIC) * v[0] + 50) / 100
        try {
            check(track.write(v, 1, n) == n) { "not all of it fits" }
            // not a headset someone left connected
            track.preferredDevice =
                audio.getDevices(AudioManager.GET_DEVICES_OUTPUTS).firstOrNull {
                    it.type == AudioDeviceInfo.TYPE_BUILTIN_SPEAKER
                }
            audio.setStreamVolume(AudioManager.STREAM_MUSIC, wanted, 0)
            track.play()
            Native.voiced(handle, "")
            val until = SystemClock.elapsedRealtime() + n * 1000L / RATE + 1000
            while (on && track.playbackHeadPosition < n && SystemClock.elapsedRealtime() < until) Thread.sleep(50)
        } finally {
            track.release()
            // someone who changed it meanwhile keeps their choice
            if (audio.getStreamVolume(AudioManager.STREAM_MUSIC) ==
                wanted
            ) {
                audio.setStreamVolume(AudioManager.STREAM_MUSIC, before, 0)
            }
        }
    }

    /** Ends what plays; the core may stop after this. */
    fun stop() {
        on = false
        thread.join()
    }

    private companion object {
        const val RATE = 16_000
    }
}

/** The speaker of the camera that the core runs as [handle]. */
fun startSpeaker(ctx: Context, handle: Long) = Speaker(
    handle,
    ctx.getSystemService(Context.AUDIO_SERVICE) as AudioManager,
    ctx.getString(R.string.camera_voice_play_failed)
)
