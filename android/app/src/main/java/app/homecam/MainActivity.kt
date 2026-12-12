package app.homecam

import android.Manifest
import android.annotation.SuppressLint
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.PowerManager
import android.provider.Settings
import android.text.InputType
import android.view.Gravity
import android.view.View
import android.view.WindowManager
import android.widget.Button
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import androidx.appcompat.app.AppCompatActivity
import androidx.camera.view.PreviewView
import androidx.core.content.ContextCompat
import org.json.JSONObject
import kotlin.concurrent.thread

/**
 * Set up and watch this phone's camera: the home's address (the agent, on the home Wi-Fi), where
 * the camera is, front or back lens; Start and Stop. Recording runs in [CamService], so it
 * goes on with the screen off.
 */
class MainActivity : AppCompatActivity() {
    private lateinit var agent: EditText
    private lateinit var name: EditText
    private lateinit var lens: Button
    private lateinit var start: Button
    private lateinit var stop: Button
    private lateinit var battery: Button
    private lateinit var state: TextView
    private lateinit var preview: PreviewView
    private val main = Handler(Looper.getMainLooper())
    private var note = ""

    private val prefs get() = getSharedPreferences("homecam", MODE_PRIVATE)

    @SuppressLint("SetTextI18n")
    override fun onCreate(saved: Bundle?) {
        super.onCreate(saved)
        val pad = (12 * resources.displayMetrics.density).toInt()
        preview = PreviewView(this).apply { scaleType = PreviewView.ScaleType.FIT_CENTER }
        agent = EditText(this).apply {
            hint = "Home address, e.g. http://192.168.1.10:8766"
            inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_URI
            isSingleLine = true
            setText(prefs.getString("agent", ""))
        }
        name = EditText(this).apply {
            hint = "Where is this camera? e.g. Front door"
            isSingleLine = true
            setText(prefs.getString("name", ""))
        }
        lens = Button(this).apply { setOnClickListener { prefs.edit().putBoolean("front", !prefs.getBoolean("front", false)).apply(); refresh() } }
        start = Button(this).apply { text = "Start camera"; setOnClickListener { begin() } }
        stop = Button(this).apply { text = "Stop"; setOnClickListener { stopService(Intent(this@MainActivity, CamService::class.java)); note = "stopped"; refresh() } }
        battery = Button(this).apply {
            text = "Let it run in the background"
            setOnClickListener {
                @SuppressLint("BatteryLife")
                val i = Intent(Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS, Uri.parse("package:$packageName"))
                startActivity(i)
            }
        }
        state = TextView(this).apply { setTextIsSelectable(true) }
        val hint = TextView(this).apply {
            text = "Place the phone sideways, plugged in. The camera keeps recording with the screen off; on battery it records at 720p, 10 fps."
            alpha = 0.7f
        }
        val form = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(pad, pad, pad, pad)
            for (v in listOf(agent, name, lens, start, stop, battery, state, hint)) addView(v)
        }
        val root = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            addView(preview, LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.MATCH_PARENT, 1.2f))
            addView(ScrollView(this@MainActivity).apply { addView(form) }, LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.MATCH_PARENT, 1f))
        }
        setContentView(root)
    }

    override fun onStart() {
        super.onStart()
        CamService.running?.showOn(preview.surfaceProvider)
        loop()
    }

    override fun onStop() {
        CamService.running?.showOn(null)
        main.removeCallbacksAndMessages(null)
        super.onStop()
    }

    private fun loop() {
        refresh()
        main.postDelayed({ loop() }, 1000)
    }

    @SuppressLint("SetTextI18n")
    private fun refresh() {
        val svc = CamService.running
        val on = svc != null
        for (v in listOf(agent, name, lens, start)) v.isEnabled = !on
        stop.visibility = if (on) View.VISIBLE else View.GONE
        val pm = getSystemService(POWER_SERVICE) as PowerManager
        battery.visibility = if (pm.isIgnoringBatteryOptimizations(packageName)) View.GONE else View.VISIBLE
        lens.text = if (prefs.getBoolean("front", false)) "Lens: front (tap for back)" else "Lens: back (tap for front)"
        // keep the screen on only while it shows the camera; off is fine too
        if (on) window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON) else window.clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        if (svc == null) {
            state.text = note
            return
        }
        val s = JSONObject(svc.status)
        val out = s.optJSONArray("outbox")
        val waiting = if (out == null || out.getInt(0) == 0) "nothing" else "${out.getInt(0)} files, ${"%.1f".format(out.getLong(1) / 1e6)} MB"
        val p = s.optJSONObject("power")
        val power = buildList {
            if (p != null && !p.isNull("battery")) add("battery ${p.getInt("battery")}%" + if (p.optBoolean("charging")) ", charging" else "")
            if (p?.optBoolean("hot") == true) add("hot")
            if (p?.optBoolean("saver") == true) add("saving power (720p, 10 fps)")
        }.joinToString(" · ")
        state.text = listOf(
            "Agent: " + s.optString("link").ifEmpty { "connecting…" },
            "Video: " + s.optString("video").ifEmpty { "starting…" },
            "Now: " + (if (s.optBoolean("recording")) "movement, recording" else "quiet") + (if (s.optBoolean("live")) ", someone is watching live" else ""),
            "Periods: " + s.optInt("periods"),
            "Waiting to send: $waiting",
            "Power: " + power.ifEmpty { "—" },
            "Camera id: " + s.optString("camera"),
        ).joinToString("\n")
    }

    private fun begin() {
        val a = agent.text.toString().trim().let { if (it.startsWith("http")) it else "http://$it" }
        val n = name.text.toString().trim()
        if (n.isEmpty()) {
            note = "Say where this camera is."
            refresh()
            return
        }
        val need = listOf(Manifest.permission.CAMERA, Manifest.permission.POST_NOTIFICATIONS)
            .filter { ContextCompat.checkSelfPermission(this, it) != PackageManager.PERMISSION_GRANTED }
        if (need.isNotEmpty()) {
            requestPermissions(need.toTypedArray(), 1)
            return
        }
        note = "Looking for the home at $a…"
        refresh()
        thread {
            val r = try {
                Result.success(JSONObject(Native.discover(a)))
            } catch (e: IllegalStateException) {
                Result.failure(e)
            }
            runOnUiThread {
                r.onSuccess { home ->
                    prefs.edit().putString("agent", a).putString("name", n).putString("site", home.getString("id")).apply()
                    note = "Home: ${home.getString("name")}"
                    ContextCompat.startForegroundService(this, Intent(this, CamService::class.java))
                    main.postDelayed({ CamService.running?.showOn(preview.surfaceProvider) }, 500)
                }.onFailure { note = "Could not reach the home: ${it.message}" }
                refresh()
            }
        }
    }

    override fun onRequestPermissionsResult(code: Int, perms: Array<out String>, results: IntArray) {
        super.onRequestPermissionsResult(code, perms, results)
        if (ContextCompat.checkSelfPermission(this, Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED) begin()
        else { note = "The camera permission is needed."; refresh() }
    }
}
