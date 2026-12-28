package app.homecam

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.ServiceInfo
import android.graphics.ImageFormat
import android.graphics.Rect
import android.graphics.YuvImage
import android.hardware.display.DisplayManager
import android.media.AudioAttributes
import android.media.AudioDeviceInfo
import android.media.AudioFormat
import android.media.AudioManager
import android.media.AudioTrack
import android.media.Image
import android.media.MediaCodec
import android.media.MediaCodecInfo
import android.media.MediaFormat
import android.net.wifi.WifiManager
import android.os.BatteryManager
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.PowerManager
import android.os.SystemClock
import android.util.Log
import android.util.Size
import android.view.Display
import android.view.OrientationEventListener
import android.view.Surface
import androidx.camera.core.CameraSelector
import androidx.camera.core.CameraState
import androidx.camera.core.ImageAnalysis
import androidx.camera.core.ImageProxy
import androidx.camera.core.Preview
import androidx.camera.core.resolutionselector.ResolutionSelector
import androidx.camera.core.resolutionselector.ResolutionStrategy
import androidx.camera.lifecycle.ProcessCameraProvider
import androidx.core.app.NotificationCompat
import androidx.core.app.ServiceCompat
import androidx.core.content.ContextCompat
import androidx.lifecycle.LifecycleService
import java.io.ByteArrayOutputStream
import java.util.concurrent.Executors
import kotlin.math.abs
import org.json.JSONObject

/**
 * The camera, recording in the background: a foreground service, so it keeps going with the
 * screen off. Frames come from CameraX image analysis; each goes to the hardware H.264 encoder
 * at the set frame rate, and twice a second to the Rust core's detector. The core decides what
 * is kept and sends it to the home computer.
 */
class CameraService : LifecycleService() {
    companion object {
        /** 45 °C */
        private const val HOT_BATTERY = 450

        /** The running service, for the screen. */
        @Volatile var running: CameraService? = null

        /** How the last run ended: null while on (or never ran), "" stopped by a person, else
         *  why it stopped by itself (the core's words). */
        @Volatile var ended: String? = null

        /** Its own channel at default importance (silent), so the notification stays in the
         *  main section, not folded into the silent ones (SYSTEM §18). */
        const val CHANNEL = "camera-on"
        const val STOP = "app.homecam.STOP"
    }

    private var handle = 0L
    private val main = Handler(Looper.getMainLooper())
    private val frames = Executors.newSingleThreadExecutor()
    private var provider: ProcessCameraProvider? = null
    private var preview: Preview.SurfaceProvider? = null

    /** the bound use cases, turned with the screen (frames come out upright, however the phone stands) */
    private var analysis: ImageAnalysis? = null
    private var shown: Preview? = null
    private val turns = object : DisplayManager.DisplayListener {
        override fun onDisplayAdded(id: Int) {}

        override fun onDisplayRemoved(id: Int) {}

        override fun onDisplayChanged(id: Int) {
            if (id == Display.DEFAULT_DISPLAY) screenTurned()
        }
    }

    @Volatile private var encode = Pair(0, 0)
    private var encoder: Encoder? = null
    private var speaker: Speaker? = null
    private var nextFrameUs = 0L
    private var wake: PowerManager.WakeLock? = null
    private var wifi: WifiManager.WifiLock? = null

    @Volatile var status: String = "{}"
        private set
    private var ticks = 0
    private var name = ""
    private var shownText = ""

    /** the camera is open; seconds it hasn't been (another app took it) */
    @Volatile private var cameraOpen = true
    private var wasOpen = false
    private var closedTicks = 0

    /** seconds the home can't be reached, and the look for it on this Wi-Fi meanwhile */
    private var awayTicks = 0
    private var looking: Discover? = null
    private var homeId = ""
    private var computers = ""

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        super.onStartCommand(intent, flags, startId)
        if (intent?.action == STOP) {
            ended = ""
            stopSelf()
            return START_NOT_STICKY
        }
        if (handle != 0L) return START_STICKY
        ended = null
        val prefs = getSharedPreferences("homecam", MODE_PRIVATE)
        computers = prefs.getString("computer", "") ?: ""
        homeId = prefs.getString("home_id", "") ?: ""
        name = prefs.getString("name", "") ?: ""
        try {
            ServiceCompat.startForeground(
                this,
                1,
                notification(getString(R.string.camera_on), getString(R.string.notification_connecting)),
                if (Build.VERSION.SDK_INT >= 29) ServiceInfo.FOREGROUND_SERVICE_TYPE_CAMERA else 0
            )
        } catch (e: RuntimeException) {
            // Android restarting it in the background (or the camera no longer allowed): a camera
            // starts only from the screen
            ended = "camera_permission_lost"
            stopSelf()
            return START_NOT_STICKY
        }
        try {
            handle = Native.start(filesDir.resolve("camera").path, computers, homeId, name)
        } catch (e: IllegalStateException) {
            ended = "start_failed: ${e.message}"
            stopSelf()
            return START_NOT_STICKY
        }
        running = this
        speaker = Speaker(handle, getSystemService(AUDIO_SERVICE) as AudioManager, getString(R.string.camera_voice_play_failed))
        // kept on disk: a camera that is "on" with no service was stopped by Android (an update,
        // a restart), and the screen and Restarted say so
        prefs.edit().putBoolean("on", true).putInt("boot", Restarted().bootCount(this)).remove("ended").apply()
        (getSystemService(NOTIFICATION_SERVICE) as NotificationManager).cancel(Restarted.ID)
        wake =
            (getSystemService(POWER_SERVICE) as PowerManager).newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "homecam:camera").apply {
                acquire()
            }
        @Suppress("DEPRECATION")
        wifi =
            (applicationContext.getSystemService(WIFI_SERVICE) as WifiManager).createWifiLock(
                WifiManager.WIFI_MODE_FULL_HIGH_PERF,
                "homecam:upload"
            ).apply { acquire() }
        (getSystemService(DISPLAY_SERVICE) as DisplayManager).registerDisplayListener(turns, main)
        if (standing.canDetectOrientation()) standing.enable()
        ProcessCameraProvider.getInstance(this).addListener({
            provider = ProcessCameraProvider.getInstance(this).get()
            tick()
        }, ContextCompat.getMainExecutor(this))
        return START_STICKY
    }

    /** Once a second: status, power every 10 s, and a new pipeline when the size or rate changes. */
    private fun tick() {
        if (handle == 0L) return
        val s = JSONObject(Native.status(handle))
        if (s.optString("failed").isNotEmpty()) {
            ended = s.optString("failed")
            stopSelf()
            return
        }
        // another app holds the camera: say so (a pipeline being rebuilt closes it for a moment)
        closedTicks = if (cameraOpen) 0 else closedTicks + 1
        if (closedTicks >= 3) s.put("blind", true)
        status = s.toString()
        fixed = if (s.isNull("orientation")) "" else s.optString("orientation")
        lookForTheHome(s.optString("link").startsWith("not connected"))
        if (ticks % 10 == 0) power()
        turn()
        val e = s.getJSONArray("encode").let { Pair(it.getInt(0), it.getInt(1)) }
        if (e != encode) {
            encode = e
            bind()
        }
        val shown = Words.Shown(this, s, name)
        if (shown.headline + shown.sub != shownText) {
            shownText = shown.headline + shown.sub
            (getSystemService(NOTIFICATION_SERVICE) as NotificationManager).notify(1, notification(shown.headline, shown.sub))
        }
        ticks++
        main.postDelayed({ tick() }, 1000)
    }

    private fun power() {
        val b = registerReceiver(null, IntentFilter(Intent.ACTION_BATTERY_CHANGED))
        val level = b?.getIntExtra(BatteryManager.EXTRA_LEVEL, -1) ?: -1
        val scale = b?.getIntExtra(BatteryManager.EXTRA_SCALE, 100) ?: 100
        val plugged = b?.getIntExtra(BatteryManager.EXTRA_PLUGGED, -1) ?: -1
        val pct = if (level >= 0 && scale > 0) level * 100 / scale else -1
        val charging = if (plugged < 0) {
            -1
        } else if (plugged > 0) {
            1
        } else {
            0
        }
        val hot = if (Build.VERSION.SDK_INT >= 29) {
            (getSystemService(POWER_SERVICE) as PowerManager).currentThermalStatus >= PowerManager.THERMAL_STATUS_SEVERE
        } else {
            // before Android 10 a phone doesn't say it's hot: its battery does, in tenths of a degree
            (b?.getIntExtra(BatteryManager.EXTRA_TEMPERATURE, 0) ?: 0) >= HOT_BATTERY
        }
        Native.power(handle, pct, charging, hot)
    }

    /** The home can't be reached for 20 s: look for it on this Wi-Fi (its address may have
     *  changed), and add where it is now to the addresses the camera tries. */
    private fun lookForTheHome(away: Boolean) {
        awayTicks = if (away) awayTicks + 1 else 0
        if (awayTicks == 0) {
            looking?.stop()
            looking = null
        } else if (awayTicks >= 20 && looking == null && homeId.isNotEmpty()) {
            looking = Discover(this) { f ->
                if (f.homeId == homeId && handle != 0L && f.url !in computers.split(' ')) {
                    computers = (listOf(f.url) + computers.split(' ')).filter { it.isNotBlank() }.distinct().joinToString(" ")
                    getSharedPreferences("homecam", MODE_PRIVATE).edit().putString("computer", computers).apply()
                    Native.computers(handle, computers)
                }
            }.also { it.start() }
        }
    }

    /** How the screen is turned now (a phone's natural side is ROTATION_0). */
    private fun rotation(): Int =
        (getSystemService(DISPLAY_SERVICE) as DisplayManager).getDisplay(Display.DEFAULT_DISPLAY)?.rotation ?: Surface.ROTATION_0

    /** How the phone stands, from its motion sensor, as a screen rotation: what is recorded
     *  follows the phone, not the screen (off, or showing the home screen or the lock screen,
     *  which stay upright). -1 while it lies flat (no side is up): the screen's side then. */
    @Volatile private var orientation = -1
    private val standing by lazy {
        object : OrientationEventListener(this) {
            override fun onOrientationChanged(deg: Int) {
                if (deg == ORIENTATION_UNKNOWN) {
                    orientation = -1
                    return
                }
                // degrees the phone is turned clockwise: 90 is lying on its right side, the
                // screen turned the other way (ROTATION_270)
                val side = ((deg + 45) / 90) % 4
                val off = abs(deg - side * 90).let { minOf(it, 360 - it) }
                // within 30° of a side, so a phone near the edge between two doesn't flap
                if (orientation == -1 ||
                    off <= 30
                ) {
                    orientation = intArrayOf(Surface.ROTATION_0, Surface.ROTATION_270, Surface.ROTATION_180, Surface.ROTATION_90)[side]
                }
            }
        }
    }

    /** the side the frames should turn to, and the seconds it has held */
    private var wanted = -1
    private var wantedFor = 0

    /** How the owner says it stands ("up", "left", "right", "down"), from the status; else "". */
    @Volatile private var fixed = ""

    /** The side the frames follow: the owner's, else the phone's, else the screen's. Lying on
     *  its right side (seen from behind it, its top to the right) is the screen turned to 270. */
    private fun side(): Int = when (fixed) {
        "up" -> Surface.ROTATION_0
        "right" -> Surface.ROTATION_270
        "down" -> Surface.ROTATION_180
        "left" -> Surface.ROTATION_90
        else -> orientation.takeIf { it >= 0 } ?: rotation()
    }

    /** The screen turned: the picture on screen follows it. */
    private fun screenTurned() {
        val r = rotation()
        shown?.let { if (it.targetRotation != r) it.targetRotation = r }
    }

    /** Every second: the frames (and so the video) follow how the phone stands, once it has
     *  stood so for 2 s and no video is being recorded (a video keeps one shape; the encoder
     *  restarts at the new one). */
    private fun turn() {
        val r = side()
        if (r != wanted) {
            wanted = r
            wantedFor = 0
        } else {
            wantedFor++
        }
        val a = analysis ?: return
        if (a.targetRotation == r || wantedFor < 2) return
        // asked now, not from the last second's status: a video opening meanwhile keeps its shape
        if (JSONObject(Native.status(handle)).optBoolean("recording")) return
        a.targetRotation = r
        Native.turned(handle)
    }

    /** Show the camera on [p] (the screen is open), or stop showing it (null). */
    fun showOn(p: Preview.SurfaceProvider?) {
        preview = p
        if (provider != null && encode.first > 0) bind()
    }

    /** (Re)connect the camera with the current size, and the preview if the screen shows one. */
    private fun bind() {
        val prov = provider ?: return
        val (height, _) = encode
        val size = when {
            height >= 1080 -> Size(1920, 1080)
            height >= 720 -> Size(1280, 720)
            else -> Size(854, 480)
        }
        val res = ResolutionSelector.Builder()
            .setResolutionStrategy(ResolutionStrategy(size, ResolutionStrategy.FALLBACK_RULE_CLOSEST_LOWER_THEN_HIGHER))
            .build()
        val turned = side()
        if (this.analysis.let { it != null && it.targetRotation != turned }) Native.turned(handle)
        val analysis = ImageAnalysis.Builder()
            .setResolutionSelector(res)
            .setBackpressureStrategy(ImageAnalysis.STRATEGY_KEEP_ONLY_LATEST)
            .setOutputImageFormat(ImageAnalysis.OUTPUT_IMAGE_FORMAT_YUV_420_888)
            // CameraX turns the frames to the screen's side, so what is recorded is upright
            .setOutputImageRotationEnabled(true)
            .setTargetRotation(turned)
            .build()
        analysis.setAnalyzer(frames) { onFrame(it) }
        this.analysis = analysis
        val front = getSharedPreferences("homecam", MODE_PRIVATE).getBoolean("front", false)
        val lens = if (front) CameraSelector.DEFAULT_FRONT_CAMERA else CameraSelector.DEFAULT_BACK_CAMERA
        val cases = mutableListOf<androidx.camera.core.UseCase>(analysis)
        shown =
            preview?.let { p ->
                Preview.Builder().setResolutionSelector(res).setTargetRotation(rotation()).build().also { it.surfaceProvider = p }
            }
        shown?.let { cases.add(it) }
        frames.execute {
            encoder?.stop()
            encoder = null
        }
        prov.unbindAll()
        val camera = prov.bindToLifecycle(this, lens, *cases.toTypedArray())
        camera.cameraInfo.cameraState.removeObservers(this)
        camera.cameraInfo.cameraState.observe(this) {
            val open = it.type == CameraState.Type.OPEN
            // opened (first, again after another app let go, or a new pipeline): its picture
            // settling is not movement
            if (open && !wasOpen && handle != 0L) Native.turned(handle)
            wasOpen = open
            cameraOpen = open
        }
    }

    private fun onFrame(img: ImageProxy) {
        img.use {
            val h = handle
            if (h == 0L) return
            val tUs = img.imageInfo.timestamp / 1000
            val fps = encode.second.coerceIn(1, 30)
            val step = 1_000_000L / fps
            var enc = encoder
            if (enc == null || enc.w != img.width || enc.h != img.height || enc.fps != fps) {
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

    override fun onDestroy() {
        running = null
        if (ended == null) ended = ""
        looking?.stop()
        getSharedPreferences("homecam", MODE_PRIVATE).edit().putBoolean("on", false).putString("ended", ended).apply()
        (getSystemService(DISPLAY_SERVICE) as DisplayManager).unregisterDisplayListener(turns)
        standing.disable()
        main.removeCallbacksAndMessages(null)
        provider?.unbindAll()
        val h = handle
        handle = 0
        frames.execute {
            encoder?.stop()
            encoder = null
            speaker?.stop()
            if (h != 0L) Native.stop(h)
        }
        frames.shutdown()
        wake?.release()
        wifi?.release()
        super.onDestroy()
    }

    /** The sign while it records (SYSTEM §18): "Camera on · <name>" or "Recording a video ·
     *  <name>", what it does, and "Stop camera". */
    private fun notification(headline: String, line: String): Notification {
        val nm = getSystemService(NOTIFICATION_SERVICE) as NotificationManager
        nm.deleteNotificationChannel("camera")
        nm.createNotificationChannel(
            NotificationChannel(CHANNEL, getString(R.string.camera_on), NotificationManager.IMPORTANCE_DEFAULT).apply {
                description = getString(R.string.notification_camera_channel_description)
                setSound(null, null)
                enableVibration(false)
                setShowBadge(false)
            }
        )
        val open = PendingIntent.getActivity(this, 0, Intent(this, MainActivity::class.java), PendingIntent.FLAG_IMMUTABLE)
        val stop = PendingIntent.getService(this, 1, Intent(this, CameraService::class.java).setAction(STOP), PendingIntent.FLAG_IMMUTABLE)
        return NotificationCompat.Builder(this, CHANNEL)
            .setContentTitle(if (name.isEmpty()) headline else getString(R.string.notification_named_camera, headline, name))
            .setContentText(line)
            .setSmallIcon(android.R.drawable.ic_menu_camera)
            .setOngoing(true)
            .setSilent(true)
            .setOnlyAlertOnce(true)
            .setCategory(NotificationCompat.CATEGORY_SERVICE)
            .setForegroundServiceBehavior(NotificationCompat.FOREGROUND_SERVICE_IMMEDIATE)
            .setContentIntent(open)
            .addAction(0, getString(R.string.camera_stop), stop)
            .build()
    }
}

/** Plays what the owner says on the phone's own speaker, at the volume they chose: the phone's
 *  media volume goes there while it plays, and back after (an old phone in a corner is often
 *  turned all the way down). */
private class Speaker(private val handle: Long, private val audio: AudioManager, private val playbackError: String) {
    @Volatile private var on = true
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
                AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_MEDIA).setContentType(AudioAttributes.CONTENT_TYPE_SPEECH).build()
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
                audio.getDevices(AudioManager.GET_DEVICES_OUTPUTS).firstOrNull { it.type == AudioDeviceInfo.TYPE_BUILTIN_SPEAKER }
            audio.setStreamVolume(AudioManager.STREAM_MUSIC, wanted, 0)
            track.play()
            Native.voiced(handle, "")
            val until = SystemClock.elapsedRealtime() + n * 1000L / RATE + 1000
            while (on && track.playbackHeadPosition < n && SystemClock.elapsedRealtime() < until) Thread.sleep(50)
        } finally {
            track.release()
            // someone who changed it meanwhile keeps their choice
            if (audio.getStreamVolume(AudioManager.STREAM_MUSIC) == wanted) audio.setStreamVolume(AudioManager.STREAM_MUSIC, before, 0)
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

/** The hardware H.264 encoder: frames in, Annex B out to the core (a thread drains it). */
private class Encoder(val handle: Long, val w: Int, val h: Int, val fps: Int) {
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
        codec.configure(f, null, null, MediaCodec.CONFIGURE_FLAG_ENCODE)
        codec.start()
        drain = Thread({ drainLoop() }, "homecam-encoder").apply { start() }
    }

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
        copy(img, dst)
        codec.queueInputBuffer(i, 0, w * h * 3 / 2, tUs, 0)
    }

    private fun drainLoop() {
        val info = MediaCodec.BufferInfo()
        while (on) {
            val i = try {
                codec.dequeueOutputBuffer(info, 20_000)
            } catch (e: IllegalStateException) {
                break
            }
            if (i < 0) continue
            val buf = codec.getOutputBuffer(i)
            if (buf != null && info.size > 0) {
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
            codec.releaseOutputBuffer(i, false)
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

/** Copy a YUV 4:2:0 frame plane by plane, whatever the strides. */
private fun copy(src: ImageProxy, dst: Image) {
    for (p in 0..2) {
        val s = src.planes[p]
        val d = dst.planes[p]
        val pw = if (p == 0) src.width else src.width / 2
        val ph = if (p == 0) src.height else src.height / 2
        val sb = s.buffer.duplicate()
        val db = d.buffer.duplicate()
        if (s.pixelStride == d.pixelStride && s.rowStride == d.rowStride) {
            sb.limit(minOf(sb.capacity(), db.capacity()))
            sb.position(0)
            db.position(0)
            db.put(sb)
        } else if (s.pixelStride == d.pixelStride) {
            val row = (pw - 1) * s.pixelStride + 1
            for (y in 0 until ph) {
                sb.limit(y * s.rowStride + row).position(y * s.rowStride)
                db.position(y * d.rowStride)
                db.put(sb)
                sb.limit(sb.capacity())
            }
        } else {
            for (y in 0 until ph) {
                for (x in 0 until pw) {
                    db.put(y * d.rowStride + x * d.pixelStride, sb.get(y * s.rowStride + x * s.pixelStride))
                }
            }
        }
    }
}

/** A JPEG of the frame (NV21 through YuvImage). */
private fun jpeg(img: ImageProxy): ByteArray {
    val w = img.width
    val h = img.height
    val nv21 = ByteArray(w * h * 3 / 2)
    val y = img.planes[0]
    val yb = y.buffer
    for (r in 0 until h) {
        yb.position(r * y.rowStride)
        yb.get(nv21, r * w, w)
    }
    val u = img.planes[1]
    val v = img.planes[2]
    var o = w * h
    for (r in 0 until h / 2) {
        for (c in 0 until w / 2) {
            nv21[o++] = v.buffer.get(r * v.rowStride + c * v.pixelStride)
            nv21[o++] = u.buffer.get(r * u.rowStride + c * u.pixelStride)
        }
    }
    val out = ByteArrayOutputStream()
    YuvImage(nv21, ImageFormat.NV21, w, h, null).compressToJpeg(Rect(0, 0, w, h), 80, out)
    return out.toByteArray()
}
