package app.homecam

import android.Manifest
import android.annotation.SuppressLint
import android.content.Intent
import android.content.pm.PackageManager
import android.content.res.Configuration
import android.graphics.Color
import android.graphics.drawable.GradientDrawable
import android.hardware.display.DisplayManager
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.PowerManager
import android.provider.Settings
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
import androidx.activity.OnBackPressedCallback
import androidx.appcompat.app.AppCompatActivity
import androidx.camera.core.CameraSelector
import androidx.camera.core.ImageAnalysis
import androidx.camera.core.ImageProxy
import androidx.camera.core.Preview
import androidx.camera.lifecycle.ProcessCameraProvider
import androidx.camera.view.PreviewView
import androidx.core.app.NotificationManagerCompat
import androidx.core.content.ContextCompat
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import com.google.zxing.BinaryBitmap
import com.google.zxing.PlanarYUVLuminanceSource
import com.google.zxing.common.HybridBinarizer
import com.google.zxing.qrcode.QRCodeReader
import java.util.concurrent.Executors
import kotlin.concurrent.thread
import org.json.JSONObject

/**
 * The app's one screen: this phone as a camera for either your Cloud Account (default, 1 QR scan
 * or password sign-in, no home computer needed) or Local Wi-Fi (self-hosted home computer, no
 * account needed). Recording runs in [CameraService], so it goes on with the screen off.
 */
class MainActivity : AppCompatActivity() {
    private enum class Mode { Cloud, Local }

    private enum class Tab { Watch, Camera, Account }

    private lateinit var ui: Ui
    private lateinit var shell: LinearLayout
    private lateinit var root: LinearLayout
    private lateinit var webPanel: WebPanel
    private lateinit var lanWatchBox: LinearLayout
    private lateinit var lanWatchTitle: TextView
    private lateinit var lanWatchLine: TextView
    private lateinit var lanWatchPrimary: Button
    private lateinit var lanGuide: Button
    private lateinit var navWatch: Button
    private lateinit var navCamera: Button
    private lateinit var navAccount: Button
    private var tab = Tab.Watch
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

    // Setup mode switch (shown when not yet paired, or when switching home)
    private lateinit var setupBox: LinearLayout
    private lateinit var otherMode: Button
    private lateinit var cloudBox: LinearLayout
    private lateinit var scanQrBtn: Button
    private lateinit var cancelScanBtn: Button
    private lateinit var serverToggle: Button
    private lateinit var serverBox: View
    private lateinit var server: EditText
    private lateinit var password: EditText
    private lateinit var codeBox: View
    private lateinit var code: EditText
    private lateinit var signInBtn: Button
    private lateinit var cloudErr: TextView

    // Local Wi-Fi setup
    private lateinit var localBox: LinearLayout
    private lateinit var foundLine: TextView
    private lateinit var computerToggle: Button
    private lateinit var guide: Button
    private lateinit var computerBox: View
    private lateinit var computer: EditText

    // Ready-to-record controls (camera name + Start + Switch home)
    private lateinit var readyBox: LinearLayout
    private lateinit var name: EditText
    private lateinit var nameErr: TextView
    private lateinit var start: Button
    private lateinit var switchHome: Button

    private lateinit var battery: View
    private lateinit var headline: TextView
    private lateinit var sub: TextView
    private lateinit var notices: LinearLayout
    private lateinit var foldHint: TextView
    private lateinit var foldBody: LinearLayout
    private val main = Handler(Looper.getMainLooper())
    private val qrExec = Executors.newSingleThreadExecutor()

    private var mode = Mode.Local
    private var pendingCameraHome: String? = null
    private var editHome = false
    private var showCustomServer = false
    private var showManualComputer = false
    private var needCode = false

    @Volatile private var scanningQr = false

    @Volatile private var qrBusy = false

    /** a home this Wi-Fi announced, and whether the first look (8 s) is over */
    @Volatile private var found: Found? = null
    private var looked = false
    private lateinit var discover: Discover

    private var wasOn = false
    private var previewOn = false
    private var boundForQr = false
    private var lenses = 0
    private var detailsOpen = false
    private var noticesKey = ""
    private var detailsKey = ""

    private val prefs get() = getSharedPreferences("homecam", MODE_PRIVATE)

    override fun onCreate(saved: Bundle?) {
        super.onCreate(saved)
        ui = Ui(this)
        mode = if (prefs.getString("mode", "local") == "cloud") Mode.Cloud else Mode.Local
        discover = Discover(this) { f ->
            if (found == null) {
                found = f
                runOnUiThread { refresh() }
            }
        }
        scroll = ScrollView(this).apply {
            isFillViewport = true
            addView(column())
        }
        stageView = stage()
        root = LinearLayout(this).apply {
            setBackgroundColor(ui.bg)
            addView(stageView)
            addView(scroll)
        }
        arrange()
        webPanel = WebPanel(
            this,
            ui,
            onOpenCamera = { homeId -> runOnUiThread { openCameraForHome(homeId) } },
            onRouteChanged = { path -> syncTabFromRoute(path) }
        )
        lanWatchBox = buildLanWatchBox()
        val content = FrameLayout(this).apply {
            setBackgroundColor(ui.bg)
            addView(webPanel.view, FrameLayout.LayoutParams(-1, -1))
            addView(lanWatchBox, FrameLayout.LayoutParams(-1, -1))
            addView(root, FrameLayout.LayoutParams(-1, -1))
        }
        shell = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setBackgroundColor(ui.bg)
            addView(content, LinearLayout.LayoutParams(-1, 0, 1f))
            addView(bottomBar(), LinearLayout.LayoutParams(-1, ViewGroup.LayoutParams.WRAP_CONTENT))
        }
        ViewCompat.setOnApplyWindowInsetsListener(shell) { v, insets ->
            val b =
                insets.getInsets(
                    WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout() or WindowInsetsCompat.Type.ime()
                )
            v.setPadding(b.left, b.top, b.right, b.bottom)
            insets
        }
        setContentView(shell)
        onBackPressedDispatcher.addCallback(
            this,
            object : OnBackPressedCallback(true) {
                override fun handleOnBackPressed() {
                    if (webPanel.leaveFull()) return
                    if (tab != Tab.Camera && webPanel.canGoBack()) {
                        webPanel.goBack()
                    } else {
                        isEnabled = false
                        onBackPressedDispatcher.onBackPressed()
                    }
                }
            }
        )
        val savedTab = saved?.getString("tab")
        val initialTab = when {
            savedTab != null -> when (savedTab) {
                "watch" -> Tab.Watch
                "account" -> if (mode == Mode.Cloud) Tab.Account else Tab.Watch
                else -> Tab.Camera
            }

            CameraService.running != null || intent?.getBooleanExtra(Restarted.START, false) == true -> Tab.Camera

            // a new phone is here to become a camera
            else -> when (prefs.getString("tab", "camera")) {
                "watch" -> Tab.Watch
                "account" -> if (mode == Mode.Cloud) Tab.Account else Tab.Watch
                else -> Tab.Camera
            }
        }
        selectTab(initialTab, save = false)
        startAsked(intent)
        WindowCompat.getInsetsController(window, shell).apply {
            isAppearanceLightStatusBars = !ui.dark
            isAppearanceLightNavigationBars = !ui.dark
        }
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putString("tab", tab.name.lowercase())
    }

    private fun bottomBar(): View {
        navWatch = navButton(getString(R.string.tab_watch)) { selectTab(Tab.Watch) }
        navCamera = navButton(getString(R.string.tab_camera)) { selectTab(Tab.Camera) }
        navAccount = navButton(getString(R.string.tab_settings)) { selectTab(Tab.Account) }
        val row = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            setBackgroundColor(ui.surface)
            minimumHeight = ui.dp(56)
            addView(navWatch, LinearLayout.LayoutParams(0, ui.dp(56), 1f))
            addView(navCamera, LinearLayout.LayoutParams(0, ui.dp(56), 1f))
            addView(navAccount, LinearLayout.LayoutParams(0, ui.dp(56), 1f))
        }
        val divider = View(this).apply { setBackgroundColor(ui.border) }
        return LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            addView(divider, LinearLayout.LayoutParams(-1, ui.dp(1)))
            addView(row, LinearLayout.LayoutParams(-1, ViewGroup.LayoutParams.WRAP_CONTENT))
        }
    }

    private fun navButton(label: String, click: () -> Unit): Button = Button(this).apply {
        text = label
        isAllCaps = false
        stateListAnimator = null
        background = null
        gravity = Gravity.CENTER
        textSize = 15f
        setPadding(0, 0, 0, 0)
        setOnClickListener { click() }
    }

    private fun serverOrigin(): String =
        prefs.getString("server", Join.DEFAULT_SERVER)?.trim()?.ifBlank { Join.DEFAULT_SERVER }?.trimEnd('/') ?: Join.DEFAULT_SERVER

    private fun buildLanWatchBox(): LinearLayout {
        lanWatchTitle = ui.h2(getString(R.string.watch_searching)).apply { gravity = Gravity.CENTER }
        lanWatchLine = ui.muted(getString(R.string.watch_check_wifi), 14f).apply { gravity = Gravity.CENTER }
        lanWatchPrimary = ui.button(getString(R.string.try_again), Ui.Kind.Primary) {
            looked = false
            found = null
            discover.stop()
            discover.start()
            refreshLanWatch()
            main.postDelayed({
                looked = true
                refresh()
            }, 8_000)
        }
        lanGuide = guideButton()
        val switchCloud = ui.button(getString(R.string.setup_cloud_account), Ui.Kind.Quiet) {
            selectMode(Mode.Cloud)
            selectTab(Tab.Watch, save = false)
        }
        val card = ui.column().apply {
            background = ui.round(ui.surface, 14)
            setPadding(ui.dp(20), ui.dp(20), ui.dp(20), ui.dp(20))
            addView(lanWatchTitle)
            addView(lanWatchLine, ui.gap(top = 8))
            addView(lanWatchPrimary, ui.gap(top = 16))
            addView(lanGuide, ui.gap(top = 12, w = ViewGroup.LayoutParams.WRAP_CONTENT))
            addView(switchCloud, ui.gap(top = 4, w = ViewGroup.LayoutParams.WRAP_CONTENT))
        }
        return ui.column().apply {
            setBackgroundColor(ui.bg)
            gravity = Gravity.CENTER
            setPadding(ui.dp(20), ui.dp(20), ui.dp(20), ui.dp(20))
            visibility = View.GONE
            addView(card)
        }
    }

    private fun refreshLanWatch() {
        val f = found
        if (f != null && f.url.startsWith("https://")) {
            lanWatchBox.visibility = View.GONE
            webPanel.view.visibility = View.VISIBLE
            webPanel.open("${f.url.trimEnd('/')}/watch")
            return
        }
        webPanel.view.visibility = View.GONE
        lanWatchBox.visibility = View.VISIBLE
        lanGuide.visibility = if (f == null) View.VISIBLE else View.GONE
        if (f != null) {
            lanWatchTitle.text = getString(R.string.watch_home_title, f.name)
            lanWatchLine.text = getString(R.string.watch_local_address, f.url)
            lanWatchPrimary.text = getString(R.string.watch_open_in_browser)
            lanWatchPrimary.setOnClickListener {
                runCatching { startActivity(Intent(Intent.ACTION_VIEW, Uri.parse("${f.url.trimEnd('/')}/watch"))) }
            }
        } else if (looked) {
            lanWatchTitle.text = getString(R.string.watch_home_missing)
            lanWatchLine.text = getString(R.string.watch_check_wifi)
            lanWatchPrimary.text = getString(R.string.try_again)
            lanWatchPrimary.setOnClickListener {
                looked = false
                discover.stop()
                discover.start()
                refreshLanWatch()
                main.postDelayed({
                    looked = true
                    refresh()
                }, 8_000)
            }
        } else {
            lanWatchTitle.text = getString(R.string.watch_searching)
            lanWatchLine.text = getString(R.string.watch_check_wifi)
            lanWatchPrimary.text = getString(R.string.try_again)
            lanWatchPrimary.setOnClickListener {
                discover.stop()
                discover.start()
                refreshLanWatch()
            }
        }
    }

    private fun openCameraForHome(homeId: String?) {
        if (!homeId.isNullOrBlank()) {
            pendingCameraHome = homeId
            mode = Mode.Cloud
            val currentHome = prefs.getString("home_id", "") ?: ""
            if (currentHome != homeId) {
                editHome = true
            }
        }
        selectTab(Tab.Camera)
    }

    private fun syncTabFromRoute(path: String) {
        if (tab == Tab.Camera) return
        val next = when {
            path == "/watch" -> Tab.Watch
            path == "/account" || path == "/settings" -> if (mode == Mode.Cloud) Tab.Account else return
            else -> return
        }
        if (tab != next) {
            tab = next
            prefs.edit().putString("tab", next.name.lowercase()).apply()
            styleNav()
        }
    }

    private fun selectTab(next: Tab, save: Boolean = true) {
        webPanel.leaveFull()
        val leavingCamera = tab == Tab.Camera && next != Tab.Camera
        tab = next
        if (save) {
            prefs.edit().putString("tab", next.name.lowercase()).apply()
        }
        if (leavingCamera) {
            stopQrScan()
            if (CameraService.running != null) {
                CameraService.running?.showOn(null)
            } else {
                releasePreview()
            }
        }
        root.visibility = if (next == Tab.Camera) View.VISIBLE else View.GONE
        when (next) {
            Tab.Watch -> {
                if (mode == Mode.Local) {
                    refreshLanWatch()
                } else {
                    lanWatchBox.visibility = View.GONE
                    webPanel.view.visibility = View.VISIBLE
                    webPanel.open("${serverOrigin()}/watch")
                }
            }

            Tab.Account -> {
                lanWatchBox.visibility = View.GONE
                webPanel.view.visibility = View.VISIBLE
                webPanel.open("${serverOrigin()}/account")
            }

            Tab.Camera -> {
                lanWatchBox.visibility = View.GONE
                webPanel.view.visibility = View.GONE
                if (CameraService.running != null) {
                    CameraService.running?.showOn(preview.surfaceProvider)
                }
                refresh()
            }
        }
        styleNav()
    }

    private fun styleNav() {
        val recording = CameraService.running != null
        navCamera.text = if (recording) getString(R.string.tab_camera_active) else getString(R.string.tab_camera)
        // a home on the Wi-Fi needs no account
        navAccount.visibility = if (mode == Mode.Cloud) View.VISIBLE else View.GONE
        for ((b, active) in listOf(navWatch to (tab == Tab.Watch), navCamera to (tab == Tab.Camera), navAccount to (tab == Tab.Account))) {
            b.isSelected = active
            b.setTextColor(if (active) ui.accent else ui.muted)
            b.setTypeface(null, if (active) android.graphics.Typeface.BOLD else android.graphics.Typeface.NORMAL)
        }
    }

    private fun releasePreview() {
        if (!previewOn) return
        previewOn = false
        val future = ProcessCameraProvider.getInstance(this)
        future.addListener({
            if (tab != Tab.Camera && CameraService.running == null) {
                runCatching { future.get().unbindAll() }
            }
        }, ContextCompat.getMainExecutor(this))
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        startAsked(intent)
    }

    private fun startAsked(i: Intent?) {
        if (i?.getBooleanExtra(Restarted.START, false) != true) return
        i.removeExtra(Restarted.START)
        main.post {
            selectTab(Tab.Camera)
            if (CameraService.running == null && !prefs.getString("home_id", "").isNullOrEmpty()) begin()
        }
    }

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

    private val turns = object : DisplayManager.DisplayListener {
        private var last = -1

        override fun onDisplayAdded(id: Int) {}

        override fun onDisplayRemoved(id: Int) {}

        override fun onDisplayChanged(id: Int) {
            val r = (getSystemService(DISPLAY_SERVICE) as DisplayManager).getDisplay(id)?.rotation ?: return
            if (id != Display.DEFAULT_DISPLAY || r == last) return
            last = r
            if (CameraService.running == null) {
                previewOn = false
                refresh()
            }
        }
    }

    private fun stage(): View {
        preview =
            PreviewView(this).apply {
                scaleType = PreviewView.ScaleType.FIT_CENTER
                contentDescription = getString(R.string.camera_preview_description)
            }
        badge = ui.badge()
        watching = ui.badge().apply {
            text = getString(R.string.camera_viewer_badge)
            visibility = View.GONE
        }
        lens =
            ui.button(getString(R.string.camera_switch_front), Ui.Kind.OnPicture) {
                switchLens()
            }.apply { background = ui.round(ui.scrim, 6, 1, Color.argb(178, 255, 255, 255)) }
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
        title = ui.h1(getString(R.string.camera_setup_title))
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

        // the home's own computer on this Wi-Fi first; a cloud account is for who already has one
        otherMode = ui.button("", Ui.Kind.Quiet) { selectMode(if (mode == Mode.Cloud) Mode.Local else Mode.Cloud) }

        // Cloud setup: Scan QR (primary, 0 typing) OR password sign-in (default server built-in)
        scanQrBtn = ui.button(getString(R.string.setup_scan_qr), Ui.Kind.Primary) { startQrScan() }
        cancelScanBtn = ui.button(getString(R.string.setup_cancel_qr), Ui.Kind.Secondary) { stopQrScan() }.apply { visibility = View.GONE }
        val (srvBox, srv) = ui.field(
            getString(R.string.setup_server_address),
            getString(R.string.setup_default_server, Join.DEFAULT_SERVER),
            uri = true
        )
        serverBox = srvBox.apply { visibility = View.GONE }
        server = srv.apply { setText(prefs.getString("server", Join.DEFAULT_SERVER)?.ifBlank { Join.DEFAULT_SERVER }) }
        val (passBox, pw) = ui.field(getString(R.string.setup_owner_password), getString(R.string.setup_password_help), password = true)
        password = pw
        val (cdBox, cd) = ui.field(getString(R.string.setup_code), getString(R.string.setup_code_help), number = true)
        codeBox = cdBox.apply { visibility = View.GONE }
        code = cd
        signInBtn = ui.button(getString(R.string.setup_sign_in), Ui.Kind.Secondary) { signInCloud() }
        serverToggle = ui.button(getString(R.string.setup_custom_server), Ui.Kind.Quiet) {
            showCustomServer = !showCustomServer
            refresh()
        }
        cloudErr = ui.error()
        cloudBox = ui.column().apply {
            background = ui.round(ui.surface, 14)
            setPadding(ui.dp(16), ui.dp(16), ui.dp(16), ui.dp(16))
            addView(ui.text(getString(R.string.setup_qr_help), 14f, ui.muted))
            addView(scanQrBtn, ui.gap(top = 12))
            addView(cancelScanBtn, ui.gap(top = 8))
            addView(passBox, ui.gap(top = 16))
            addView(codeBox, ui.gap(top = 12))
            addView(serverBox, ui.gap(top = 12))
            addView(signInBtn, ui.gap(top = 12))
            addView(cloudErr, ui.gap(top = 8))
            addView(serverToggle, ui.gap(top = 4, w = ViewGroup.LayoutParams.WRAP_CONTENT))
        }

        // Local Wi-Fi setup (self-hosted, no account needed)
        foundLine = ui.text("")
        val (box, a) = ui.field(getString(R.string.setup_home_address), getString(R.string.setup_home_address_help), uri = true)
        computerBox = box.apply { visibility = View.GONE }
        computer = a.apply {
            val saved = prefs.getString("computer", "") ?: ""
            setText(saved.split(' ').firstOrNull { !it.contains("/ws/camera") && !it.startsWith("https://") } ?: "")
        }
        computerToggle = ui.button(getString(R.string.setup_manual_address), Ui.Kind.Quiet) {
            showManualComputer = !showManualComputer
            refresh()
            if (showManualComputer) computer.requestFocus()
        }
        localBox = ui.column().apply {
            background = ui.round(ui.surface, 14)
            setPadding(ui.dp(16), ui.dp(16), ui.dp(16), ui.dp(16))
            visibility = View.GONE
            addView(foundLine)
            addView(computerBox, ui.gap(top = 8))
            addView(computerToggle, ui.gap(top = 6, w = ViewGroup.LayoutParams.WRAP_CONTENT))
            guide = guideButton()
            addView(guide, ui.gap(top = 4, w = ViewGroup.LayoutParams.WRAP_CONTENT))
        }

        setupBox = ui.column().apply {
            addView(cloudBox)
            addView(localBox)
            addView(otherMode, ui.gap(top = 4, w = ViewGroup.LayoutParams.WRAP_CONTENT))
        }

        // Ready-to-record controls (name + Start camera + Switch home)
        val (nameBox, n) = ui.field(getString(R.string.camera_name), getString(R.string.camera_name_help))
        name = n.apply { setText(prefs.getString("name", "")) }
        nameErr = ui.error()
        start = ui.button(getString(R.string.camera_start), Ui.Kind.Primary) { begin() }
        switchHome = ui.button(getString(R.string.camera_switch_home), Ui.Kind.Quiet) {
            stopQrScan()
            editHome = true
            needCode = false
            showError(cloudErr, null)
            refresh()
        }
        readyBox = ui.column().apply {
            addView(nameBox)
            addView(nameErr, ui.gap(top = 4))
            addView(start, ui.gap(top = 12))
            addView(switchHome, ui.gap(top = 4, w = ViewGroup.LayoutParams.WRAP_CONTENT))
        }

        battery =
            ui.notice(
                Ui.Tone.Info,
                getString(R.string.camera_battery_optimization),
                getString(R.string.camera_battery_optimization_help),
                ui.button(getString(R.string.camera_open_battery_settings)) {
                    startActivity(Intent(Settings.ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS))
                }
            )

        return ui.column().apply {
            addView(offNotice, ui.gap(bottom = 4))
            addView(setupBox, ui.gap(top = 4))
            addView(readyBox, ui.gap(top = 12))
            addView(battery, ui.gap(top = 16))
            for (t in listOf(
                getString(R.string.camera_tip_place),
                getString(R.string.camera_tip_point),
                getString(R.string.camera_screen_off_help)
            )) {
                addView(ui.muted(getString(R.string.camera_tip_bullet, t), 14f), ui.gap(top = 8))
            }
        }
    }

    private fun onView(): LinearLayout {
        headline = ui.text("", 18f, bold = true)
        sub = ui.muted("", 14f)
        val status = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
            addView(
                ui.dot(ui.live),
                LinearLayout.LayoutParams(ui.dp(10), ui.dp(10)).apply {
                    topMargin = ui.dp(9)
                    marginEnd = ui.dp(12)
                }
            )
            addView(
                ui.column().apply {
                    addView(headline)
                    addView(sub, ui.gap(top = 2))
                },
                LinearLayout.LayoutParams(0, -2, 1f)
            )
        }
        notices = ui.column()
        foldHint = ui.text(getString(R.string.camera_details_show), 14f, ui.accent, bold = true)
        foldBody = ui.column().apply {
            visibility = View.GONE
            setPadding(ui.dp(16), 0, ui.dp(16), ui.dp(12))
        }
        val head = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            minimumHeight = ui.dp(48)
            setPadding(ui.dp(16), 0, ui.dp(16), 0)
            isClickable = true
            isFocusable = true
            addView(ui.text(getString(R.string.camera_details), bold = true), LinearLayout.LayoutParams(0, -2, 1f))
            addView(foldHint)
            setOnClickListener {
                detailsOpen = !detailsOpen
                detailsKey = ""
                refresh()
            }
        }
        return ui.column().apply {
            addView(status)
            addView(ui.button(getString(R.string.camera_stop), Ui.Kind.Danger) { stopCamera() }, ui.gap(top = 12))
            addView(ui.muted(getString(R.string.camera_screen_off_help), 14f), ui.gap(top = 8))
            addView(notices, ui.gap(top = 4))
            addView(
                ui.column().apply {
                    background = ui.round(ui.surface, 14)
                    addView(head)
                    addView(foldBody)
                },
                ui.gap(top = 16)
            )
        }
    }

    override fun onStart() {
        super.onStart()
        previewOn = false
        webPanel.onResume()
        if (CameraService.running != null) {
            selectTab(Tab.Camera, save = false)
            CameraService.running?.showOn(preview.surfaceProvider)
        }
        (getSystemService(DISPLAY_SERVICE) as DisplayManager).registerDisplayListener(turns, main)
        discover.start()
        main.postDelayed({
            looked = true
            refresh()
        }, 8_000)
        loop()
    }

    override fun onStop() {
        discover.stop()
        (getSystemService(DISPLAY_SERVICE) as DisplayManager).unregisterDisplayListener(turns)
        CameraService.running?.showOn(null)
        webPanel.onPause()
        main.removeCallbacksAndMessages(null)
        super.onStop()
    }

    override fun onDestroy() {
        scanningQr = false
        qrExec.shutdown()
        webPanel.destroy()
        super.onDestroy()
    }

    private fun loop() {
        refresh()
        main.postDelayed({ loop() }, 1000)
    }

    private fun selectMode(next: Mode) {
        if (mode != next) stopQrScan()
        mode = next
        // a paired camera keeps the way it was paired until it's paired again
        if (!isPaired()) prefs.edit().putString("mode", if (next == Mode.Cloud) "cloud" else "local").apply()
        showError(cloudErr, null)
        refresh()
    }

    /** How to set up the free home computer, in the browser. */
    private fun guideButton() = ui.button(getString(R.string.setup_home_computer), Ui.Kind.Quiet) {
        runCatching { startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(GUIDE))) }
    }

    private fun isPaired(): Boolean = !prefs.getString("home_id", "").isNullOrEmpty() && !prefs.getString("computer", "").isNullOrEmpty()

    private fun refresh() {
        val svc = CameraService.running
        val on = svc != null
        styleNav()
        if (tab != Tab.Camera) {
            if (tab == Tab.Watch && mode == Mode.Local) {
                refreshLanWatch()
            }
            if (!on) window.clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
            return
        }
        if (on != wasOn) {
            wasOn = on
            @Suppress("DEPRECATION")
            root.announceForAccessibility(if (on) getString(R.string.camera_announce_on) else getString(R.string.camera_announce_off))
            if (on) {
                title.post {
                    title.requestFocus()
                    title.sendAccessibilityEvent(AccessibilityEvent.TYPE_VIEW_FOCUSED)
                }
            } else {
                previewOn = false
            }
        }
        offGroup.visibility = if (on) View.GONE else View.VISIBLE
        onGroup.visibility = if (on) View.VISIBLE else View.GONE
        if (on) {
            window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        } else {
            window.clearFlags(
                WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON
            )
        }
        val home = prefs.getString("home", "") ?: ""
        title.text = if (on) prefs.getString("name", "") else getString(R.string.camera_setup_title)
        lead.text = if (home.isNotEmpty() && isPaired()) {
            val label = if (prefs.getString("mode", "local") == "cloud") R.string.camera_for_cloud_home else R.string.camera_for_wifi_home
            getString(label, home)
        } else {
            ""
        }
        lead.visibility = if (lead.text.isEmpty()) View.GONE else View.VISIBLE
        if (svc != null) showOn(JSONObject(svc.status)) else showOff()
    }

    private fun showOn(s: JSONObject) {
        val shown = Words.Shown(this, s, prefs.getString("name", "") ?: "")
        (shown.conn as? Words.Conn.In)?.let { if (it.home != prefs.getString("home", "")) prefs.edit().putString("home", it.home).apply() }
        msg.visibility = View.GONE
        lens.visibility = View.GONE
        badge.visibility = View.VISIBLE
        badge.text = if (shown.recording) getString(R.string.camera_recording_badge) else getString(R.string.camera_on_badge)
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
                notices.addView(
                    ui.notice(
                        Ui.Tone.Warn,
                        getString(R.string.camera_notifications_off),
                        getString(R.string.camera_notifications_help),
                        ui.button(getString(R.string.camera_allow_notifications)) { allowNotifications() }
                    ),
                    ui.gap(top = 12)
                )
            }
        }
        foldHint.text = if (detailsOpen) getString(R.string.camera_details_hide) else getString(R.string.camera_details_show)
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
        val ended = CameraService.ended ?: prefs.getString("ended", null) ?: if (prefs.getBoolean("on", false)) "killed" else null
        if (offNotice.tag != ended) {
            offNotice.tag = ended
            offNotice.removeAllViews()
            when {
                ended == null -> {}

                ended.isEmpty() -> offNotice.addView(
                    ui.notice(Ui.Tone.Info, getString(R.string.camera_off_notice), getString(R.string.camera_off_help))
                )

                else -> offNotice.addView(ui.notice(Ui.Tone.Danger, getString(R.string.camera_stopped_notice), Words.stopped(this, ended)))
            }
        }
        val pm = getSystemService(POWER_SERVICE) as PowerManager
        battery.visibility = if (pm.isIgnoringBatteryOptimizations(packageName)) View.GONE else View.VISIBLE

        val paired = isPaired() && !editHome
        setupBox.visibility = if (paired) View.GONE else View.VISIBLE
        // In Cloud setup, hide Start until paired (pairing completes via QR or Sign in).
        // In Local setup (or once paired), show camera name + Start immediately!
        readyBox.visibility = if (paired || mode == Mode.Local) View.VISIBLE else View.GONE
        switchHome.visibility = if (paired) View.VISIBLE else View.GONE

        otherMode.text = if (mode == Mode.Cloud) getString(R.string.setup_use_wifi) else getString(R.string.setup_cloud_account)
        cloudBox.visibility = if (mode == Mode.Cloud) View.VISIBLE else View.GONE
        localBox.visibility = if (mode == Mode.Local) View.VISIBLE else View.GONE
        scanQrBtn.visibility = if (scanningQr) View.GONE else View.VISIBLE
        cancelScanBtn.visibility = if (scanningQr) View.VISIBLE else View.GONE
        serverBox.visibility = if (showCustomServer) View.VISIBLE else View.GONE
        serverToggle.text = if (showCustomServer) getString(R.string.setup_hide_custom_server) else getString(R.string.setup_custom_server)
        codeBox.visibility = if (needCode) View.VISIBLE else View.GONE

        val f = found
        foundLine.text = when {
            f != null -> getString(R.string.setup_home_found, f.name, f.url.removePrefix("http://").substringBefore(':'))
            looked -> getString(R.string.setup_computer_missing)
            else -> getString(R.string.setup_searching_computer)
        }
        computerBox.visibility = if (showManualComputer || (f == null && looked)) View.VISIBLE else View.GONE
        guide.visibility = if (f == null && looked) View.VISIBLE else View.GONE
        computerToggle.visibility = if (computerBox.visibility == View.VISIBLE && !showManualComputer) View.GONE else View.VISIBLE

        if (!previewOn || boundForQr != scanningQr) showPreview()
        badge.visibility = if (previewOn && msg.visibility == View.GONE) View.VISIBLE else View.GONE
        badge.text = if (scanningQr) getString(R.string.setup_qr_aim) else getString(R.string.camera_not_recording)
        badge.setCompoundDrawablesRelative(null, null, null, null)
        lens.visibility = if (previewOn && lenses > 1 && msg.visibility == View.GONE) View.VISIBLE else View.GONE
        lens.text =
            if (prefs.getBoolean("front", false)) getString(R.string.camera_switch_back) else getString(R.string.camera_switch_front)
    }

    private fun liveDot() = GradientDrawable().apply {
        shape = GradientDrawable.OVAL
        setColor(ui.live)
        setSize(ui.dp(8), ui.dp(8))
    }

    private fun showPreview() {
        val allowed = ContextCompat.checkSelfPermission(this, Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED
        if (allowed && prefs.contains("denied_camera")) prefs.edit().remove("denied_camera").apply()
        if (!allowed) {
            if (prefs.getBoolean("denied_camera", false) && !shouldShowRequestPermissionRationale(Manifest.permission.CAMERA)) {
                stageMessage(
                    getString(R.string.camera_permission_blocked),
                    getString(R.string.camera_permission_settings_help),
                    getString(R.string.camera_open_settings)
                ) {
                    startActivity(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.parse("package:$packageName")))
                }
            } else {
                stageMessage(
                    getString(R.string.camera_permission_needed),
                    getString(R.string.camera_permission_help),
                    getString(R.string.camera_allow)
                ) { askCamera() }
            }
            return
        }
        previewOn = true
        boundForQr = scanningQr
        val wantQr = scanningQr
        val future = ProcessCameraProvider.getInstance(this)
        future.addListener({
            if (CameraService.running != null) return@addListener
            try {
                val prov = future.get()
                val back = prov.hasCamera(CameraSelector.DEFAULT_BACK_CAMERA)
                val front = prov.hasCamera(CameraSelector.DEFAULT_FRONT_CAMERA)
                lenses = listOf(back, front).count { it }
                if (lenses == 0) {
                    stageMessage(getString(R.string.camera_missing), getString(R.string.camera_missing_help), null) {}
                    return@addListener
                }
                val useFront = (prefs.getBoolean("front", false) && front) || !back
                val selector = if (useFront) CameraSelector.DEFAULT_FRONT_CAMERA else CameraSelector.DEFAULT_BACK_CAMERA
                val prev = Preview.Builder().build().also { it.surfaceProvider = preview.surfaceProvider }
                prov.unbindAll()
                if (wantQr) {
                    val analysis = ImageAnalysis.Builder()
                        .setBackpressureStrategy(ImageAnalysis.STRATEGY_KEEP_ONLY_LATEST)
                        .build()
                    val reader = QRCodeReader()
                    analysis.setAnalyzer(qrExec) { img -> decodeQrFrame(img, reader) }
                    prov.bindToLifecycle(this, selector, prev, analysis)
                } else {
                    prov.bindToLifecycle(this, selector, prev)
                }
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

    private fun decodeQrFrame(image: ImageProxy, reader: QRCodeReader) {
        try {
            if (!scanningQr || qrBusy) return
            val yPlane = image.planes[0]
            val buf = yPlane.buffer
            val data = ByteArray(buf.remaining())
            buf.get(data)
            val stride = yPlane.rowStride
            val w = image.width
            val h = image.height
            val rowData = if (stride == w) {
                data
            } else {
                ByteArray(w * h).also { out ->
                    for (r in 0 until h) System.arraycopy(data, r * stride, out, r * w, w)
                }
            }
            val source = PlanarYUVLuminanceSource(rowData, w, h, 0, 0, w, h, false)
            val result = runCatching { reader.decode(BinaryBitmap(HybridBinarizer(source))) }.getOrNull() ?: return
            val qr = Join.parseQr(result.text) ?: return
            qrBusy = true
            scanningQr = false
            runOnUiThread { redeemQr(qr) }
        } finally {
            reader.reset()
            image.close()
        }
    }

    private fun startQrScan() {
        showError(cloudErr, null)
        if (ContextCompat.checkSelfPermission(this, Manifest.permission.CAMERA) != PackageManager.PERMISSION_GRANTED) {
            requestPermissions(arrayOf(Manifest.permission.CAMERA), 4)
            return
        }
        // Prefer back camera for scanning a screen QR code
        if (prefs.getBoolean("front", false)) prefs.edit().putBoolean("front", false).apply()
        qrBusy = false
        scanningQr = true
        previewOn = false
        refresh()
    }

    private fun stopQrScan() {
        if (!scanningQr) return
        scanningQr = false
        previewOn = false
        refresh()
    }

    private fun redeemQr(qr: Join.PairQr) {
        showError(cloudErr, null)
        scanQrBtn.isEnabled = false
        scanQrBtn.text = getString(R.string.setup_pairing)
        thread {
            val res = runCatching {
                val cameraId = Native.cameraId(filesDir.resolve("camera").path)
                Join.pair(qr.server, qr.token, cameraId)
            }
            runOnUiThread {
                qrBusy = false
                scanQrBtn.isEnabled = true
                scanQrBtn.text = getString(R.string.setup_scan_qr)
                res.onSuccess { paired ->
                    val endpoint = "${qr.server.trimEnd('/')}${paired.wsPath}"
                    finishCloudPair(qr.server, endpoint, paired.homeId, paired.homeName)
                }.onFailure {
                    showCloudError(it, R.string.setup_pair_failed)
                    refresh()
                }
            }
        }
    }

    private fun signInCloud() {
        val srvText = server.text.toString().ifBlank { Join.DEFAULT_SERVER }
        val pass = password.text.toString()
        val c = code.text.toString().trim()
        showError(cloudErr, null)
        if (pass.isEmpty()) {
            showError(cloudErr, getString(R.string.setup_password_required))
            password.requestFocus()
            return
        }
        signInBtn.isEnabled = false
        signInBtn.text = getString(R.string.setup_signing_in)
        thread {
            val r = runCatching {
                val srv = Join.server(srvText)
                val login = Join.login(srv, pass, c, webPanel.deviceCookie(srv))
                val cookie = login.cookie
                webPanel.syncCookie(srv, cookie)
                // the server keeps its device cookie 400 days
                login.device?.let { webPanel.syncCookie(srv, it, 400L * 86_400) }
                val homes = Join.homes(srv, cookie) ?: throw Join.DisplayError(R.string.setup_login_again)
                if (homes.isEmpty()) throw Join.DisplayError(R.string.setup_no_homes)
                Triple(srv, cookie, homes)
            }
            runOnUiThread {
                r.onSuccess { (srv, cookie, homes) ->
                    password.setText("")
                    code.setText("")
                    needCode = false
                    val preferred = pendingCameraHome?.let { want -> homes.firstOrNull { it.id == want } }
                    if (preferred != null) {
                        pendingCameraHome = null
                        pairCloudHome(srv, cookie, preferred)
                    } else if (homes.size == 1) {
                        pairCloudHome(srv, cookie, homes[0])
                    } else {
                        signInDone()
                        android.app.AlertDialog.Builder(this).setTitle(getString(R.string.setup_choose_home))
                            .setItems(homes.map { it.name }.toTypedArray()) { _, i -> pairCloudHome(srv, cookie, homes[i]) }
                            .show()
                    }
                }.onFailure { err ->
                    signInDone()
                    if (err is Join.CodeNeeded) {
                        needCode = true
                        refresh()
                        code.requestFocus()
                        showError(cloudErr, getString(R.string.setup_code_required))
                    } else {
                        showCloudError(err, R.string.setup_sign_in_failed)
                    }
                }
            }
        }
    }

    private fun showCloudError(error: Throwable, @androidx.annotation.StringRes fallback: Int) {
        val message = when (error) {
            is Join.DisplayError -> getString(error.text, *error.args)
            else -> error.message?.let(Words::sentence) ?: getString(fallback)
        }
        showError(cloudErr, getString(R.string.setup_error_warning, message))
    }

    private fun signInDone() {
        signInBtn.isEnabled = true
        signInBtn.text = getString(R.string.setup_sign_in)
    }

    private fun pairCloudHome(srv: String, cookie: String, home: Join.Home) {
        signInBtn.isEnabled = false
        signInBtn.text = getString(R.string.setup_pairing)
        thread {
            val r = runCatching { Join.join(srv, cookie, home.id, Native.cameraId(filesDir.resolve("camera").path)) }
            runOnUiThread {
                signInDone()
                r.onSuccess {
                    finishCloudPair(srv, Join.cloudEndpoint(srv, home.id), home.id, home.name)
                }.onFailure { showCloudError(it, R.string.setup_pair_failed) }
            }
        }
    }

    private fun finishCloudPair(srv: String, cloudUrl: String, homeId: String, homeName: String) {
        prefs.edit()
            .putString("server", srv)
            .putString("computer", cloudUrl)
            .putString("home_id", homeId)
            .putString("home", homeName)
            .putString("mode", "cloud")
            .remove("ended")
            .apply()
        editHome = false
        showError(cloudErr, null)
        refresh()
        if (name.text.toString().trim().isNotEmpty()) {
            begin()
        } else {
            name.requestFocus()
        }
    }

    private fun busy() =
        stageMessage(getString(R.string.camera_busy), getString(R.string.camera_busy_help), getString(R.string.try_again)) {
            previewOn = false
            refresh()
        }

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
        CameraService.ended = ""
        stopService(Intent(this, CameraService::class.java))
        refresh()
        start.post { start.requestFocus() }
    }

    private fun typedComputer(): String =
        computer.text.toString().trim().let { if (it.isEmpty() || it.startsWith("http")) it else "http://$it" }

    private fun showError(v: TextView, text: String?) {
        v.text = text ?: ""
        v.visibility = if (text == null) View.GONE else View.VISIBLE
    }

    private fun begin() {
        val n = name.text.toString().trim()
        showError(nameErr, null)
        if (n.isEmpty() || n.length > 60) {
            showError(nameErr, if (n.isEmpty()) getString(R.string.camera_name_required) else getString(R.string.camera_name_too_long))
            name.requestFocus()
            return
        }
        val need = buildList {
            add(Manifest.permission.CAMERA)
            if (Build.VERSION.SDK_INT >= 33 && !prefs.getBoolean("denied_notify", false)) add(Manifest.permission.POST_NOTIFICATIONS)
        }.filter { ContextCompat.checkSelfPermission(this, it) != PackageManager.PERMISSION_GRANTED }
        if (need.isNotEmpty()) {
            requestPermissions(need.toTypedArray(), 1)
            return
        }

        // Fast path: already paired to Cloud -> start recording immediately (no 10s LAN scan!)
        val savedComputer = prefs.getString("computer", "") ?: ""
        val savedHomeId = prefs.getString("home_id", "") ?: ""
        val savedHome = prefs.getString("home", "") ?: ""
        if (!editHome && savedHomeId.isNotEmpty() && savedComputer.contains("/ws/camera")) {
            go(savedComputer, savedHomeId, savedHome, "cloud")
            return
        }

        // Local Wi-Fi path: discover LAN home computer (10 s) or start with saved LAN home
        val a = (if (computerBox.visibility == View.VISIBLE) typedComputer() else "").ifEmpty { found?.url ?: typedComputer() }
        start.isEnabled = false
        start.text = getString(R.string.setup_searching_home)
        thread {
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
                start.text = getString(R.string.camera_start)
                when {
                    home != null -> go(secureFirst(home, addr), home.getString("id"), home.getString("name"), "local")

                    savedHomeId.isNotEmpty() && !editHome -> go(addresses(listOf(addr, savedComputer)), savedHomeId, savedHome, "local")

                    else -> {
                        showManualComputer = true
                        showError(nameErr, getString(R.string.setup_home_unreachable))
                        refresh()
                    }
                }
            }
        }
    }

    private fun addresses(list: List<String>): String =
        list.flatMap { it.split(' ') }.filter { it.isNotBlank() }.distinct().joinToString(" ")

    private fun named(a: String): Boolean =
        a.startsWith("https://") && a.removePrefix("https://").substringBefore(':').any { it.isLetter() }

    private fun secureFirst(home: JSONObject, a: String): String =
        addresses(listOfNotNull(home.optString("secure").takeIf { named(it) }, a))

    private fun find(a: String): JSONObject? {
        if (a.isEmpty()) return null
        return try {
            JSONObject(Native.discover(a))
        } catch (e: IllegalStateException) {
            null
        }
    }

    private fun go(computers: String, homeId: String, home: String, connMode: String) {
        stopQrScan()
        editHome = false
        prefs.edit()
            .putString("computer", computers)
            .putString("name", name.text.toString().trim())
            .putString("home_id", homeId)
            .putString("home", home)
            .putString("mode", connMode)
            .remove("ended")
            .apply()
        CameraService.ended = null
        ContextCompat.startForegroundService(this, Intent(this, CameraService::class.java))
        main.postDelayed({ CameraService.running?.showOn(preview.surfaceProvider) }, 500)
        refresh()
    }

    override fun onRequestPermissionsResult(code: Int, perms: Array<out String>, results: IntArray) {
        super.onRequestPermissionsResult(code, perms, results)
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
        when {
            code == 1 && camera -> begin()
            code == 4 && camera -> startQrScan()
            else -> refresh()
        }
    }

    private companion object {
        const val GUIDE = "https://github.com/oldphonehomecam/oldphonehomecam#readme"
    }
}
