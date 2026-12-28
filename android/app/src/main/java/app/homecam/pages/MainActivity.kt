/* The app's one screen, as Android knows it: it puts the parts together and passes on what Android says. */
package app.homecam.pages

import android.content.Intent
import android.content.res.Configuration
import android.os.Bundle
import androidx.activity.OnBackPressedCallback
import androidx.appcompat.app.AppCompatActivity
import app.homecam.actions.CameraService
import app.homecam.adapters.notifications.START
import app.homecam.components.Ui
import app.homecam.components.WebPanel
import app.homecam.components.matchBars
import app.homecam.models.Tab
import app.homecam.pages.camera.CameraPage

/**
 * The app's one screen: this phone as a camera for either your Cloud Account (default, 1 QR scan
 * or password sign-in, no home computer needed) or Local Wi-Fi (self-hosted home computer, no
 * account needed). Recording runs in [CameraService], so it goes on with the screen off.
 */
class MainActivity : AppCompatActivity() {
    private lateinit var screen: Screen
    private lateinit var camera: CameraPage
    private lateinit var web: WebPanel
    private lateinit var tabs: Tabs

    override fun onCreate(saved: Bundle?) {
        super.onCreate(saved)
        val ui = Ui(this)
        screen = Screen(this, ui)
        camera = CameraPage(screen)
        web = WebPanel(
            this,
            ui,
            onOpenCamera = { homeId -> runOnUiThread { tabs.openCameraFor(homeId) } },
            onRouteChanged = { path -> tabs.follow(path) }
        )
        tabs = Tabs(screen, web, camera)
        screen.refresh = { tabs.refresh() }
        setContentView(tabs.view)
        onBackPressedDispatcher.addCallback(this, back)
        tabs.select(
            tabs.first(saved?.getString("tab"), starts = intent?.getBooleanExtra(START, false) == true),
            save = false
        )
        startAsked(intent)
        ui.matchBars(window, tabs.view)
    }

    private val back = object : OnBackPressedCallback(true) {
        override fun handleOnBackPressed() {
            if (tabs.back()) return
            isEnabled = false
            onBackPressedDispatcher.onBackPressed()
        }
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putString("tab", screen.tab.name.lowercase())
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        startAsked(intent)
    }

    /** The notification asked to start the camera at once. */
    private fun startAsked(i: Intent?) {
        if (i?.getBooleanExtra(START, false) != true) return
        i.removeExtra(START)
        screen.main.post {
            tabs.select(Tab.Camera)
            camera.startAgain()
        }
    }

    override fun onConfigurationChanged(c: Configuration) {
        super.onConfigurationChanged(c)
        camera.arrange()
    }

    override fun onStart() {
        super.onStart()
        screen.previewOn = false
        web.onResume()
        if (CameraService.running != null) {
            tabs.select(Tab.Camera, save = false)
            camera.showRecording()
        }
        camera.start()
        screen.look.start()
        loop()
    }

    override fun onStop() {
        screen.look.stop()
        camera.stop()
        web.onPause()
        screen.main.removeCallbacksAndMessages(null)
        super.onStop()
    }

    override fun onDestroy() {
        camera.setup.scan.end()
        web.destroy()
        super.onDestroy()
    }

    /** Once a second, while the screen is open. */
    private fun loop() {
        screen.refresh()
        screen.main.postDelayed({ loop() }, 1000)
    }

    override fun onRequestPermissionsResult(code: Int, perms: Array<out String>, results: IntArray) {
        super.onRequestPermissionsResult(code, perms, results)
        camera.answered(code, perms, results)
    }
}
