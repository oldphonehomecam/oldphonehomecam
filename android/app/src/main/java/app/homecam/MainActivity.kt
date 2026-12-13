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
 *
 * Start looks for the home's agent for 10 s. A phone that joined before starts anyway (it records
 * into itself and sends once it finds the home). A new one is offered the homecam server, which
 * helps it join ([Join]); meanwhile it keeps looking for the home.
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
    private lateinit var serverBox: LinearLayout
    private lateinit var server: EditText
    private lateinit var password: EditText
    private lateinit var code: EditText
    private val main = Handler(Looper.getMainLooper())
    private var note = ""

    /** looking for the home's agent in the background, while the server is offered */
    @Volatile private var searching = false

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
        server = EditText(this).apply {
            hint = "Server, e.g. https://homecam.example.com"
            inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_URI
            isSingleLine = true
            setText(prefs.getString("server", ""))
        }
        password = EditText(this).apply {
            hint = "Owner password"
            inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_PASSWORD
            isSingleLine = true
        }
        code = EditText(this).apply {
            hint = "6-digit code (only if you set one)"
            inputType = InputType.TYPE_CLASS_NUMBER
            isSingleLine = true
        }
        serverBox = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            visibility = View.GONE
            addView(TextView(this@MainActivity).apply {
                text = "Can't find your home's agent on this Wi-Fi. Connect through the homecam server? It helps this phone join your home; the video still goes only to your home, once the phone is on its Wi-Fi."
            })
            for (v in listOf(server, password, code)) addView(v)
            addView(Button(this@MainActivity).apply { text = "Connect through the server"; setOnClickListener { viaServer() } })
        }
        state = TextView(this).apply { setTextIsSelectable(true) }
        val hint = TextView(this).apply {
            text = "Place the phone sideways, plugged in. The camera keeps recording with the screen off; on battery it records at 720p, 10 fps."
            alpha = 0.7f
        }
        val form = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(pad, pad, pad, pad)
            for (v in listOf(agent, name, lens, start, stop, serverBox, battery, state, hint)) addView(v)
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

    override fun onDestroy() {
        searching = false
        super.onDestroy()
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
        if (on) serverBox.visibility = View.GONE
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

    /** The typed home address, as a URL (empty if none). */
    private fun typedAgent(): String = agent.text.toString().trim().let { if (it.isEmpty() || it.startsWith("http")) it else "http://$it" }

    private fun begin() {
        val a = typedAgent()
        if (name.text.toString().trim().isEmpty()) {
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
        note = if (a.isEmpty()) "" else "Looking for the home at $a…"
        refresh()
        thread {
            // 10 s for the home's agent
            val until = System.currentTimeMillis() + 10_000
            var home = find(a)
            while (home == null && a.isNotEmpty() && System.currentTimeMillis() < until) {
                Thread.sleep(2_000)
                home = find(a)
            }
            runOnUiThread {
                val saved = prefs.getString("site", "") ?: ""
                when {
                    home != null -> go(a, home.getString("id"), "Home: ${home.getString("name")}")
                    // joined before: record now, send once the home is found
                    saved.isNotEmpty() -> go(addresses(listOf(a, prefs.getString("agent", "") ?: "")), saved, "Can't reach the home now: recording into this phone; it sends once it finds the home.")
                    else -> offerServer(a)
                }
            }
        }
    }

    /** Agent addresses as the camera takes them: space-separated, each once. */
    private fun addresses(list: List<String>): String = list.flatMap { it.split(' ') }.filter { it.isNotBlank() }.distinct().joinToString(" ")

    /** The home the agent at [a] serves, or null. */
    private fun find(a: String): JSONObject? {
        if (a.isEmpty()) return null
        return try {
            JSONObject(Native.discover(a))
        } catch (e: IllegalStateException) {
            null
        }
    }

    /** Start recording for home [site], sending to [agents] (space-separated addresses). */
    private fun go(agents: String, site: String, msg: String) {
        searching = false
        prefs.edit().putString("agent", agents).putString("name", name.text.toString().trim()).putString("site", site).apply()
        note = msg
        ContextCompat.startForegroundService(this, Intent(this, CamService::class.java))
        main.postDelayed({ CamService.running?.showOn(preview.surfaceProvider) }, 500)
        refresh()
    }

    /** The home is not found: offer the server (and use it right away if logged in), and keep
     *  looking for the home meanwhile. */
    private fun offerServer(a: String) {
        serverBox.visibility = View.VISIBLE
        note = ""
        refresh()
        if (!prefs.getString("cookie", "").isNullOrEmpty() && server.text.isNotBlank()) viaServer()
        if (a.isEmpty() || searching) return
        searching = true
        thread {
            while (searching && CamService.running == null) {
                Thread.sleep(5_000)
                val home = find(a) ?: continue
                runOnUiThread { if (searching && CamService.running == null) go(a, home.getString("id"), "Home: ${home.getString("name")}") }
                break
            }
        }
    }

    private fun viaServer() {
        val typed = server.text.toString()
        val pass = password.text.toString()
        val c = code.text.toString().trim()
        note = "Connecting to the server…"
        refresh()
        thread {
            val r = runCatching {
                val srv = Join.server(typed)
                var cookie = prefs.getString("cookie", "") ?: ""
                if (pass.isNotEmpty() || cookie.isEmpty()) {
                    if (pass.isEmpty()) throw IllegalStateException("type the owner's password")
                    cookie = Join.login(srv, pass, c)
                }
                prefs.edit().putString("server", srv).putString("cookie", cookie).apply()
                val homes = Join.homes(srv, cookie)
                if (homes == null) {
                    prefs.edit().remove("cookie").apply()
                    throw IllegalStateException("log in again with the owner's password")
                }
                if (homes.isEmpty()) throw IllegalStateException("no homes on this server yet")
                Triple(srv, cookie, homes)
            }
            runOnUiThread {
                r.onSuccess { (srv, cookie, homes) ->
                    password.setText("")
                    code.setText("")
                    if (homes.size == 1) {
                        joinHome(srv, cookie, homes[0])
                    } else {
                        android.app.AlertDialog.Builder(this).setTitle("Which home?")
                            .setItems(homes.map { it.name }.toTypedArray()) { _, i -> joinHome(srv, cookie, homes[i]) }
                            .show()
                    }
                }.onFailure { note = "Server: ${it.message}"; refresh() }
            }
        }
    }

    private fun joinHome(srv: String, cookie: String, home: Join.Home) {
        note = "Joining ${home.name}…"
        refresh()
        thread {
            val r = runCatching { Join.join(srv, cookie, home.id, Native.cameraId(filesDir.resolve("cam").path)) }
            runOnUiThread {
                r.onSuccess {
                    // the agent's plain addresses on the home network (the camera does not speak HTTPS)
                    val agents = addresses(home.lan.filter { it.startsWith("http://") } + typedAgent())
                    go(agents, home.id, "Joined ${home.name} through the server. This phone records now and sends to the home once it is on the home Wi-Fi.")
                }.onFailure { note = "Server: ${it.message}"; refresh() }
            }
        }
    }

    override fun onRequestPermissionsResult(code: Int, perms: Array<out String>, results: IntArray) {
        super.onRequestPermissionsResult(code, perms, results)
        if (ContextCompat.checkSelfPermission(this, Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED) begin()
        else { note = "The camera permission is needed."; refresh() }
    }
}
