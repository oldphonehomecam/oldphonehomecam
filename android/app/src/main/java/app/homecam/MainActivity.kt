package app.homecam

import android.Manifest
import android.annotation.SuppressLint
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Color
import android.graphics.drawable.GradientDrawable
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.PowerManager
import android.provider.Settings
import android.content.res.Configuration
import android.hardware.display.DisplayManager
import android.view.Display
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.view.WindowManager
import android.view.accessibility.AccessibilityEvent
import android.widget.Button
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import androidx.appcompat.app.AppCompatActivity
import androidx.camera.core.CameraSelector
import androidx.camera.core.Preview
import androidx.camera.lifecycle.ProcessCameraProvider
import androidx.camera.view.PreviewView
import androidx.core.app.NotificationManagerCompat
import androidx.core.content.ContextCompat
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import org.json.JSONObject
import kotlin.concurrent.thread

/**
 * The app's one screen (docs/design/06-android.md): this phone as one of the home's cameras. Off:
 * the picture, the home's address, the camera's name and "Start camera". On: what it does, in the
 * words of the browser's camera page, and "Stop camera". Recording runs in [CamService], so it
 * goes on with the screen off; its notification says so and can stop it too.
 *
 * Start looks for the home computer for 10 s. A phone that joined before starts anyway (it records
 * into itself and sends once it finds the home). A new one is offered the homecam server, which
 * helps it join ([Join]); meanwhile it keeps looking for the home.
 */
@SuppressLint("SetTextI18n") // the words live in code, in one language, like the web app
class MainActivity : AppCompatActivity() {
    private lateinit var ui: Ui
    private lateinit var root: LinearLayout
    private lateinit var scroll: ScrollView
    private lateinit var stageView: View
    private lateinit var preview: PreviewView
    private lateinit var badge: TextView
    private lateinit var watching: TextView
    private lateinit var lens: Button
    private lateinit var msg: LinearLayout
    private lateinit var msgTitle: TextView
    private lateinit var msgLine: TextView
    private lateinit var msgButton: Button
    private lateinit var title: TextView
    private lateinit var lead: TextView
    private lateinit var offGroup: LinearLayout
    private lateinit var onGroup: LinearLayout
    private lateinit var offNotice: FrameLayout
    private lateinit var agentBox: View
    private lateinit var changeHome: Button
    private var editHome = false
    /** a home this Wi-Fi announced, and whether the first look (8 s) is over */
    @Volatile private var found: Found? = null
    private var looked = false
    private lateinit var discover: Discover
    private lateinit var foundLine: TextView
    private lateinit var agent: EditText
    private lateinit var name: EditText
    private lateinit var nameErr: TextView
    private lateinit var start: Button
    private lateinit var serverPanel: LinearLayout
    private lateinit var server: EditText
    private lateinit var password: EditText
    private lateinit var code: EditText
    private lateinit var join: Button
    private lateinit var serverErr: TextView
    private lateinit var stillLooking: TextView
    private lateinit var battery: View
    private lateinit var headline: TextView
    private lateinit var sub: TextView
    private lateinit var notices: LinearLayout
    private lateinit var foldHint: TextView
    private lateinit var foldBody: LinearLayout
    private val main = Handler(Looper.getMainLooper())

    /** looking for the home computer in the background, while the server is offered */
    @Volatile private var searching = false
    private var wasOn = false
    private var previewOn = false
    private var lenses = 0
    private var detailsOpen = false
    private var noticesKey = ""
    private var detailsKey = ""

    private val prefs get() = getSharedPreferences("homecam", MODE_PRIVATE)

    override fun onCreate(saved: Bundle?) {
        super.onCreate(saved)
        ui = Ui(this)
        discover = Discover(this) { f -> if (found == null) { found = f; refresh() } }
        scroll = ScrollView(this).apply { isFillViewport = true; addView(column()) }
        stageView = stage()
        root = LinearLayout(this).apply {
            setBackgroundColor(ui.bg)
            addView(stageView)
            addView(scroll)
        }
        arrange()
        // edge to edge: keep clear of the status and navigation bars and the camera cutout
        ViewCompat.setOnApplyWindowInsetsListener(root) { v, insets ->
            val b = insets.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout())
            v.setPadding(b.left, b.top, b.right, b.bottom)
            insets
        }
        setContentView(root)
        startAsked(intent)
        WindowCompat.getInsetsController(window, root).apply {
            isAppearanceLightStatusBars = !ui.dark
            isAppearanceLightNavigationBars = !ui.dark
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        startAsked(intent)
    }

    /** The "tap to start" notification (Restarted): start the camera as if Start was tapped. */
    private fun startAsked(i: Intent?) {
        if (i?.getBooleanExtra(Restarted.START, false) != true) return
        i.removeExtra(Restarted.START)
        main.post { if (CamService.running == null && !prefs.getString("site", "").isNullOrEmpty()) begin() }
    }

    /** Side by side when the phone lies on its side, the picture over the column when it stands. */
    private fun arrange() {
        val standing = resources.configuration.orientation == Configuration.ORIENTATION_PORTRAIT
        val fill = ViewGroup.LayoutParams.MATCH_PARENT
        root.orientation = if (standing) LinearLayout.VERTICAL else LinearLayout.HORIZONTAL
        stageView.layoutParams = if (standing) {
            LinearLayout.LayoutParams(fill, 0, 1f).apply { setMargins(ui.dp(16), ui.dp(12), ui.dp(16), ui.dp(8)) }
        } else {
            LinearLayout.LayoutParams(0, fill, 1.2f).apply { setMargins(ui.dp(16), ui.dp(12), ui.dp(8), ui.dp(12)) }
        }
        scroll.layoutParams = if (standing) LinearLayout.LayoutParams(fill, 0, 1.3f) else LinearLayout.LayoutParams(0, fill, 1f)
        scroll.setPadding(if (standing) ui.dp(8) else 0, 0, 0, 0)
    }

    override fun onConfigurationChanged(c: Configuration) {
        super.onConfigurationChanged(c)
        arrange()
    }

    /** The screen turned (also upside down, which changes no layout): the picture and what is
     *  recorded follow it. */
    private val turns = object : DisplayManager.DisplayListener {
        private var last = -1
        override fun onDisplayAdded(id: Int) {}
        override fun onDisplayRemoved(id: Int) {}
        override fun onDisplayChanged(id: Int) {
            val r = (getSystemService(DISPLAY_SERVICE) as DisplayManager).getDisplay(id)?.rotation ?: return
            if (id != Display.DEFAULT_DISPLAY || r == last) return
            last = r
            // the service turns its own frames; before Start, the preview binds again
            if (CamService.running == null) { previewOn = false; refresh() }
        }
    }

    /** The picture, with its badges, its messages and the lens switch (SYSTEM §12). */
    private fun stage(): View {
        preview = PreviewView(this).apply { scaleType = PreviewView.ScaleType.FIT_CENTER; contentDescription = "What the camera sees" }
        badge = ui.badge()
        watching = ui.badge().apply { text = "Someone is watching"; visibility = View.GONE }
        lens = ui.button("Switch to front camera", Ui.Kind.OnPicture) { switchLens() }.apply { background = ui.round(ui.scrim, 6, 1, Color.argb(178, 255, 255, 255)) }
        msgTitle = ui.text("", 18f, Color.WHITE, bold = true).apply { gravity = Gravity.CENTER }
        msgLine = ui.text("", 16f, Color.WHITE).apply { gravity = Gravity.CENTER }
        msgButton = ui.button("", Ui.Kind.OnPicture) {}
        msg = ui.column().apply {
            gravity = Gravity.CENTER
            setPadding(ui.dp(24), 0, ui.dp(24), 0)
            visibility = View.GONE
            addView(msgTitle)
            addView(msgLine, ui.gap(top = 4))
            addView(msgButton, ui.gap(top = 12, w = ViewGroup.LayoutParams.WRAP_CONTENT))
        }
        val pad = ui.dp(8)
        return FrameLayout(this).apply {
            background = ui.round(Color.BLACK, 14)
            clipToOutline = true
            addView(preview, FrameLayout.LayoutParams(-1, -1))
            addView(msg, FrameLayout.LayoutParams(-1, -1))
            addView(badge, FrameLayout.LayoutParams(-2, -2, Gravity.TOP or Gravity.START).apply { setMargins(pad, pad, pad, pad) })
            addView(watching, FrameLayout.LayoutParams(-2, -2, Gravity.TOP or Gravity.END).apply { setMargins(pad, pad, pad, pad) })
            addView(lens, FrameLayout.LayoutParams(-2, -2, Gravity.BOTTOM or Gravity.END).apply { setMargins(pad, pad, pad, pad) })
        }
    }

    private fun column(): View {
        title = ui.h1("Use this phone as a camera")
        lead = ui.muted()
        offGroup = offView()
        onGroup = onView()
        return ui.column().apply {
            setPadding(ui.dp(8), ui.dp(4), ui.dp(16), ui.dp(24))
            addView(title)
            addView(lead, ui.gap(top = 2))
            addView(offGroup, ui.gap(top = 8))
            addView(onGroup, ui.gap(top = 8))
        }
    }

    @SuppressLint("BatteryLife")
    private fun offView(): LinearLayout {
        offNotice = FrameLayout(this)
        val (box, a) = ui.field("Home address", "Like 192.168.1.10:8766. The owner finds it under Open at home.", uri = true)
        agentBox = box
        agent = a.apply { setText(prefs.getString("agent", "")?.split(' ')?.firstOrNull { !it.startsWith("https://") } ?: "") }
        changeHome = ui.button("Change the home address", Ui.Kind.Quiet) { editHome = true; refresh(); agent.requestFocus() }
        foundLine = ui.text("")
        val (nameBox, n) = ui.field("Camera name", "Where it is, like Front door. The family sees this name.")
        name = n.apply { setText(prefs.getString("name", "")) }
        nameErr = ui.error()
        start = ui.button("Start camera", Ui.Kind.Primary) { begin() }
        val (serverBox, srv) = ui.field("Server address", "", uri = true)
        server = srv.apply { setText(prefs.getString("server", "")) }
        val (passBox, pw) = ui.field("Owner password", "", password = true)
        password = pw
        val (codeBox, cd) = ui.field("6-digit code", "Only if two-step login is on.", number = true)
        code = cd
        join = ui.button("Join through the server") { viaServer() }
        serverErr = ui.error()
        stillLooking = ui.muted("Still looking for the home on this Wi-Fi…", 14f)
        serverPanel = ui.column().apply {
            background = ui.round(ui.surface, 14)
            setPadding(ui.dp(16), ui.dp(16), ui.dp(16), ui.dp(16))
            visibility = View.GONE
            addView(ui.h2("Can't find your home on this Wi-Fi"))
            addView(ui.text("Check the address. Or join through our server: the owner logs in there, and the video still goes only to the home."), ui.gap(top = 4))
            addView(serverBox, ui.gap(top = 12))
            addView(passBox, ui.gap(top = 12))
            addView(codeBox, ui.gap(top = 12))
            addView(join, ui.gap(top = 16))
            addView(serverErr, ui.gap(top = 8))
            addView(stillLooking, ui.gap(top = 8))
        }
        battery = ui.notice(Ui.Tone.Info, "Android may stop the camera to save battery.", "In the list, choose Old Phone Home Cam, then Don't optimize (or Unrestricted), so it keeps recording.", ui.button("Open the battery list") {
            startActivity(Intent(Settings.ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS))
        })
        return ui.column().apply {
            addView(offNotice, ui.gap(bottom = 4))
            addView(foundLine, ui.gap(top = 4))
            addView(agentBox, ui.gap(top = 4))
            addView(nameBox, ui.gap(top = 12))
            addView(nameErr, ui.gap(top = 4))
            addView(start, ui.gap(top = 12))
            addView(changeHome, ui.gap(top = 4, w = ViewGroup.LayoutParams.WRAP_CONTENT))
            addView(serverPanel, ui.gap(top = 16))
            addView(battery, ui.gap(top = 16))
            for (t in listOf("Place it sideways and plug it in.", "Point it at what you want to watch.", "It keeps recording with the screen off. Stop it here or from the notification.")) {
                addView(ui.muted("•  $t", 14f), ui.gap(top = 8))
            }
        }
    }

    private fun onView(): LinearLayout {
        headline = ui.text("", 18f, bold = true)
        sub = ui.muted("", 14f)
        val status = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
            addView(ui.dot(ui.live), LinearLayout.LayoutParams(ui.dp(10), ui.dp(10)).apply { topMargin = ui.dp(9); marginEnd = ui.dp(12) })
            addView(ui.column().apply { addView(headline); addView(sub, ui.gap(top = 2)) }, LinearLayout.LayoutParams(0, -2, 1f))
        }
        notices = ui.column()
        foldHint = ui.text("Show ▾", 14f, ui.accent, bold = true)
        foldBody = ui.column().apply { visibility = View.GONE; setPadding(ui.dp(16), 0, ui.dp(16), ui.dp(12)) }
        val head = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            minimumHeight = ui.dp(48)
            setPadding(ui.dp(16), 0, ui.dp(16), 0)
            isClickable = true
            isFocusable = true
            addView(ui.text("Details", bold = true), LinearLayout.LayoutParams(0, -2, 1f))
            addView(foldHint)
            setOnClickListener { detailsOpen = !detailsOpen; detailsKey = ""; refresh() }
        }
        return ui.column().apply {
            // Stop right under the status, before any notice, so it never leaves the screen (SYSTEM §18)
            addView(status)
            addView(ui.button("Stop camera", Ui.Kind.Danger) { stopCamera() }, ui.gap(top = 12))
            addView(ui.muted("It keeps recording with the screen off. Stop it here or from the notification.", 14f), ui.gap(top = 8))
            addView(notices, ui.gap(top = 4))
            addView(ui.column().apply { background = ui.round(ui.surface, 14); addView(head); addView(foldBody) }, ui.gap(top = 16))
        }
    }

    override fun onStart() {
        super.onStart()
        previewOn = false
        CamService.running?.showOn(preview.surfaceProvider)
        (getSystemService(DISPLAY_SERVICE) as DisplayManager).registerDisplayListener(turns, main)
        // not joined yet: look for the home on this Wi-Fi rather than ask its address
        if (prefs.getString("site", "").isNullOrEmpty()) {
            discover.start()
            main.postDelayed({ looked = true; refresh() }, 8_000)
        }
        loop()
    }

    override fun onStop() {
        discover.stop()
        (getSystemService(DISPLAY_SERVICE) as DisplayManager).unregisterDisplayListener(turns)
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

    private fun refresh() {
        val svc = CamService.running
        val on = svc != null
        if (on != wasOn) {
            wasOn = on
            @Suppress("DEPRECATION")
            root.announceForAccessibility(if (on) "Camera on." else "Camera off.")
            if (on) title.post { title.requestFocus(); title.sendAccessibilityEvent(AccessibilityEvent.TYPE_VIEW_FOCUSED) } else previewOn = false
        }
        offGroup.visibility = if (on) View.GONE else View.VISIBLE
        onGroup.visibility = if (on) View.VISIBLE else View.GONE
        if (on) window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON) else window.clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        val home = prefs.getString("home", "") ?: ""
        title.text = if (on) prefs.getString("name", "") else "Use this phone as a camera"
        lead.text = if (home.isNotEmpty()) "For $home" else ""
        lead.visibility = if (home.isEmpty()) View.GONE else View.VISIBLE
        if (svc != null) showOn(JSONObject(svc.status)) else showOff()
    }

    private fun showOn(s: JSONObject) {
        val shown = Words.Shown(s, prefs.getString("name", "") ?: "")
        (shown.conn as? Words.Conn.In)?.let { if (it.home != prefs.getString("home", "")) prefs.edit().putString("home", it.home).apply() }
        msg.visibility = View.GONE
        lens.visibility = View.GONE
        badge.visibility = View.VISIBLE
        badge.text = if (shown.recording) "Recording" else "On"
        badge.setCompoundDrawablesRelativeWithIntrinsicBounds(liveDot(), null, null, null)
        badge.compoundDrawablePadding = ui.dp(6)
        watching.visibility = if (shown.live) View.VISIBLE else View.GONE
        headline.text = shown.headline
        sub.text = shown.sub
        val noNotify = !NotificationManagerCompat.from(this).areNotificationsEnabled()
        val key = shown.notices.joinToString("|") + noNotify
        if (key != noticesKey) {
            noticesKey = key
            notices.removeAllViews()
            for (n in shown.notices) notices.addView(ui.notice(n.tone, n.title, n.line), ui.gap(top = 12))
            if (noNotify) {
                notices.addView(ui.notice(Ui.Tone.Warn, "Notifications are off for Old Phone Home Cam.", "With the screen off, the notification is the only sign that it records.", ui.button("Allow notifications") { allowNotifications() }), ui.gap(top = 12))
            }
        }
        foldHint.text = if (detailsOpen) "Hide ▴" else "Show ▾"
        foldBody.visibility = if (detailsOpen) View.VISIBLE else View.GONE
        val dkey = shown.details.toString()
        if (detailsOpen && dkey != detailsKey) {
            detailsKey = dkey
            foldBody.removeAllViews()
            for ((k, v) in shown.details) {
                foldBody.addView(ui.muted(k, 14f), ui.gap(top = 8))
                foldBody.addView(ui.text(v).apply { setTextIsSelectable(true) })
            }
        }
    }

    private fun showOff() {
        watching.visibility = View.GONE
        // why it's off: this run's reason, else the one kept on disk; "on" with no camera running
        // is Android having stopped it
        val ended = CamService.ended ?: prefs.getString("ended", null) ?: if (prefs.getBoolean("on", false)) "killed" else null
        if (offNotice.tag != ended) {
            offNotice.tag = ended
            offNotice.removeAllViews()
            when {
                ended == null -> {}
                ended.isEmpty() -> offNotice.addView(ui.notice(Ui.Tone.Info, "The camera is off.", "This phone isn't recording."))
                else -> offNotice.addView(ui.notice(Ui.Tone.Danger, "The camera stopped by itself.", Words.stopped(ended) + " Start it again below."))
            }
        }
        val pm = getSystemService(POWER_SERVICE) as PowerManager
        battery.visibility = if (pm.isIgnoringBatteryOptimizations(packageName)) View.GONE else View.VISIBLE
        stillLooking.visibility = if (searching) View.VISIBLE else View.GONE
        // a phone that joined a home keeps its address: the field is one tap away
        val joined = !prefs.getString("site", "").isNullOrEmpty() && !editHome && serverPanel.visibility != View.VISIBLE
        // a new phone: the home this Wi-Fi announced; the address field only when none did
        val f = found
        val typing = !joined && (editHome || serverPanel.visibility == View.VISIBLE || (f == null && looked))
        foundLine.text = when {
            f != null -> "Found ${f.name} on this Wi-Fi (${f.url.removePrefix("http://").substringBefore(':')})."
            looked -> "Couldn't find a home on this Wi-Fi. Type the home computer's address."
            else -> "Looking for your home on this Wi-Fi…"
        }
        foundLine.visibility = if (joined || editHome) View.GONE else View.VISIBLE
        agentBox.visibility = if (typing) View.VISIBLE else View.GONE
        changeHome.text = if (joined) "Change the home address" else "Enter the address yourself"
        changeHome.visibility = if (typing) View.GONE else View.VISIBLE
        if (!previewOn) showPreview()
        badge.visibility = if (previewOn && msg.visibility == View.GONE) View.VISIBLE else View.GONE
        badge.text = "Not recording"
        badge.setCompoundDrawablesRelative(null, null, null, null)
        lens.visibility = if (previewOn && lenses > 1 && msg.visibility == View.GONE) View.VISIBLE else View.GONE
        lens.text = if (prefs.getBoolean("front", false)) "Switch to back camera" else "Switch to front camera"
    }

    private fun liveDot() = GradientDrawable().apply {
        shape = GradientDrawable.OVAL
        setColor(ui.live)
        setSize(ui.dp(8), ui.dp(8))
    }

    /** Off: the picture for aiming, bound to this screen. The service takes the camera on Start. */
    private fun showPreview() {
        val allowed = ContextCompat.checkSelfPermission(this, Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED
        // allowed since (here or in Android's settings): a refusal before no longer counts, so
        // "Only this time" running out later asks again instead of sending to the settings
        if (allowed && prefs.contains("denied_camera")) prefs.edit().remove("denied_camera").apply()
        if (!allowed) {
            // refused, and Android no longer asks: only its settings can allow it
            if (prefs.getBoolean("denied_camera", false) && !shouldShowRequestPermissionRationale(Manifest.permission.CAMERA)) {
                stageMessage("Old Phone Home Cam can't use the camera", "In Android's settings, open Permissions, then Camera, and choose Allow only while using the app.", "Open settings") {
                    startActivity(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.parse("package:$packageName")))
                }
            } else {
                stageMessage("Old Phone Home Cam needs the camera", "When Android asks, choose While using the app. Only this time makes it ask again every time.", "Allow the camera") { askCamera() }
            }
            return
        }
        previewOn = true
        val future = ProcessCameraProvider.getInstance(this)
        future.addListener({
            if (CamService.running != null) return@addListener
            try {
                val prov = future.get()
                val back = prov.hasCamera(CameraSelector.DEFAULT_BACK_CAMERA)
                val front = prov.hasCamera(CameraSelector.DEFAULT_FRONT_CAMERA)
                lenses = listOf(back, front).count { it }
                if (lenses == 0) {
                    stageMessage("No camera found", "This phone has no camera the app can use.", null) {}
                    return@addListener
                }
                val useFront = prefs.getBoolean("front", false) && front || !back
                prov.unbindAll()
                prov.bindToLifecycle(this, if (useFront) CameraSelector.DEFAULT_FRONT_CAMERA else CameraSelector.DEFAULT_BACK_CAMERA, Preview.Builder().build().also { it.surfaceProvider = preview.surfaceProvider })
                msg.visibility = View.GONE
            } catch (e: IllegalStateException) {
                busy()
            } catch (e: IllegalArgumentException) {
                busy()
            } catch (e: java.util.concurrent.ExecutionException) {
                busy()
            }
            refresh()
        }, ContextCompat.getMainExecutor(this))
    }

    private fun busy() = stageMessage("The camera is busy", "Another app may be using it. Close that app, then try again.", "Try again") { previewOn = false; refresh() }

    private fun stageMessage(t: String, line: String, button: String?, action: () -> Unit) {
        msg.visibility = View.VISIBLE
        msgTitle.text = t
        msgLine.text = line
        msgButton.visibility = if (button == null) View.GONE else View.VISIBLE
        msgButton.text = button ?: ""
        msgButton.setOnClickListener { action() }
        badge.visibility = View.GONE
        lens.visibility = View.GONE
    }

    private fun switchLens() {
        prefs.edit().putBoolean("front", !prefs.getBoolean("front", false)).apply()
        previewOn = false
        refresh()
    }

    private fun askCamera() {
        requestPermissions(arrayOf(Manifest.permission.CAMERA), 2)
    }

    private fun allowNotifications() {
        if (Build.VERSION.SDK_INT >= 33 && !prefs.getBoolean("denied_notify", false)) {
            requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), 3)
        } else {
            startActivity(Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE, packageName))
        }
    }

    private fun stopCamera() {
        CamService.ended = ""
        stopService(Intent(this, CamService::class.java))
        refresh()
        start.post { start.requestFocus() }
    }

    /** The typed home address, as a URL (empty if none). */
    private fun typedAgent(): String = agent.text.toString().trim().let { if (it.isEmpty() || it.startsWith("http")) it else "http://$it" }

    private fun showError(v: TextView, text: String?) {
        v.text = text ?: ""
        v.visibility = if (text == null) View.GONE else View.VISIBLE
    }

    private fun begin() {
        val n = name.text.toString().trim()
        showError(nameErr, null)
        if (n.isEmpty() || n.length > 60) {
            showError(nameErr, if (n.isEmpty()) "⚠ Give this camera a name." else "⚠ Use 60 characters or fewer.")
            name.requestFocus()
            return
        }
        val need = buildList {
            add(Manifest.permission.CAMERA)
            // asked once: refused, it records without them (the notice says so)
            if (Build.VERSION.SDK_INT >= 33 && !prefs.getBoolean("denied_notify", false)) add(Manifest.permission.POST_NOTIFICATIONS)
        }.filter { ContextCompat.checkSelfPermission(this, it) != PackageManager.PERMISSION_GRANTED }
        if (need.isNotEmpty()) {
            requestPermissions(need.toTypedArray(), 1)
            return
        }
        // the typed address when the field shows, else the home this Wi-Fi announced
        val a = (if (agentBox.visibility == View.VISIBLE) typedAgent() else "").ifEmpty { found?.url ?: typedAgent() }
        start.isEnabled = false
        start.text = "Looking for your home…"
        thread {
            // 10 s for the home computer (or for this Wi-Fi to announce one, when none is typed)
            val until = System.currentTimeMillis() + 10_000
            var addr = a
            var home = find(addr)
            while (home == null && System.currentTimeMillis() < until) {
                Thread.sleep(if (addr.isEmpty()) 500 else 2_000)
                if (addr.isEmpty()) addr = found?.url ?: ""
                home = find(addr)
            }
            runOnUiThread {
                start.isEnabled = true
                start.text = "Start camera"
                val saved = prefs.getString("site", "") ?: ""
                when {
                    home != null -> go(secureFirst(home, addr), home.getString("id"), home.getString("name"))
                    // joined before: record now, send once the home is found
                    saved.isNotEmpty() -> go(addresses(listOf(addr, prefs.getString("agent", "") ?: "")), saved, prefs.getString("home", "") ?: "")
                    else -> offerServer(addr)
                }
            }
        }
    }

    /** Agent addresses as the camera takes them: space-separated, each once. */
    private fun addresses(list: List<String>): String = list.flatMap { it.split(' ') }.filter { it.isNotBlank() }.distinct().joinToString(" ")

    /** An HTTPS address by name (a real certificate), not by IP address (self-signed). */
    private fun named(a: String): Boolean = a.startsWith("https://") && a.removePrefix("https://").substringBefore(':').any { it.isLetter() }

    /** The camera tries the home's secure name first (sent encrypted), then [a] (plain, the
     *  home's Wi-Fi), e.g. when the router refuses names that point inside the home. */
    private fun secureFirst(home: JSONObject, a: String): String = addresses(listOfNotNull(home.optString("secure").takeIf { named(it) }, a))

    /** The home the home computer at [a] serves, or null. */
    private fun find(a: String): JSONObject? {
        if (a.isEmpty()) return null
        return try {
            JSONObject(Native.discover(a))
        } catch (e: IllegalStateException) {
            null
        }
    }

    /** Start recording for home [site], sending to [agents] (space-separated addresses). */
    private fun go(agents: String, site: String, home: String) {
        searching = false
        serverPanel.visibility = View.GONE
        prefs.edit().putString("agent", agents).putString("name", name.text.toString().trim()).putString("site", site).putString("home", home).remove("ended").apply()
        CamService.ended = null
        ContextCompat.startForegroundService(this, Intent(this, CamService::class.java))
        main.postDelayed({ CamService.running?.showOn(preview.surfaceProvider) }, 500)
        refresh()
    }

    /** The home is not found: offer the server (and use it right away if logged in), and keep
     *  looking for the home meanwhile. */
    private fun offerServer(a: String) {
        serverPanel.visibility = View.VISIBLE
        serverPanel.post { scroll.smoothScrollTo(0, offGroup.top + serverPanel.top - ui.dp(12)) }
        if (!prefs.getString("cookie", "").isNullOrEmpty() && server.text.isNotBlank()) viaServer()
        if (a.isEmpty() || searching) return
        searching = true
        refresh()
        thread {
            while (searching && CamService.running == null) {
                Thread.sleep(5_000)
                val home = find(a) ?: continue
                runOnUiThread { if (searching && CamService.running == null) go(secureFirst(home, a), home.getString("id"), home.getString("name")) }
                break
            }
        }
    }

    private fun viaServer() {
        val typed = server.text.toString()
        val pass = password.text.toString()
        val c = code.text.toString().trim()
        showError(serverErr, null)
        join.isEnabled = false
        join.text = "Joining…"
        thread {
            val r = runCatching {
                val srv = Join.server(typed)
                var cookie = prefs.getString("cookie", "") ?: ""
                if (pass.isNotEmpty() || cookie.isEmpty()) {
                    if (pass.isEmpty()) throw IllegalStateException("type the owner password")
                    cookie = Join.login(srv, pass, c)
                }
                prefs.edit().putString("server", srv).putString("cookie", cookie).apply()
                val homes = Join.homes(srv, cookie)
                if (homes == null) {
                    prefs.edit().remove("cookie").apply()
                    throw IllegalStateException("log in again with the owner password")
                }
                if (homes.isEmpty()) throw IllegalStateException("there are no homes on this server yet")
                Triple(srv, cookie, homes)
            }
            runOnUiThread {
                r.onSuccess { (srv, cookie, homes) ->
                    password.setText("")
                    code.setText("")
                    if (homes.size == 1) {
                        joinHome(srv, cookie, homes[0])
                    } else {
                        joinDone()
                        android.app.AlertDialog.Builder(this).setTitle("Which home?")
                            .setItems(homes.map { it.name }.toTypedArray()) { _, i -> joinHome(srv, cookie, homes[i]) }
                            .show()
                    }
                }.onFailure { joinDone(); showError(serverErr, "⚠ " + Words.sentence(it.message ?: "it didn't work")) }
            }
        }
    }

    private fun joinDone() {
        join.isEnabled = true
        join.text = "Join through the server"
    }

    private fun joinHome(srv: String, cookie: String, home: Join.Home) {
        thread {
            val r = runCatching { Join.join(srv, cookie, home.id, Native.cameraId(filesDir.resolve("cam").path)) }
            runOnUiThread {
                joinDone()
                r.onSuccess {
                    // the home computer's addresses on the home Wi-Fi: its secure name first, then plain
                    // (by address over HTTPS it is self-signed, which the camera refuses)
                    val agents = addresses(home.lan.filter { it.startsWith("http://") || named(it) } + typedAgent())
                    go(agents, home.id, home.name)
                }.onFailure { showError(serverErr, "⚠ " + Words.sentence(it.message ?: "it didn't work")) }
            }
        }
    }

    override fun onRequestPermissionsResult(code: Int, perms: Array<out String>, results: IntArray) {
        super.onRequestPermissionsResult(code, perms, results)
        // a refusal counts once answered, not when asked (a dismissed question asks again)
        perms.forEachIndexed { i, p ->
            if (results.getOrNull(i) == PackageManager.PERMISSION_DENIED) {
                when (p) {
                    Manifest.permission.CAMERA -> prefs.edit().putBoolean("denied_camera", true).apply()
                    "android.permission.POST_NOTIFICATIONS" -> prefs.edit().putBoolean("denied_notify", true).apply()
                }
            }
        }
        previewOn = false
        val camera = ContextCompat.checkSelfPermission(this, Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED
        if (code == 1 && camera) begin() else refresh()
    }
}
