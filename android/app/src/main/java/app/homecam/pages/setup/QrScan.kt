/* Pairing with the QR code on the owner's other device, through this phone's camera. */
package app.homecam.pages.setup

import android.Manifest
import androidx.camera.core.ImageAnalysis
import androidx.core.content.edit
import app.homecam.R
import app.homecam.actions.pairWithCode
import app.homecam.adapters.qr.QrFrames
import app.homecam.models.PairQr
import app.homecam.pages.SCAN
import app.homecam.pages.Screen
import app.homecam.pages.mayUseCamera
import java.util.concurrent.Executors
import kotlin.concurrent.thread

/** Once the server let this phone in, [paired] gets the server, the camera's endpoint, and the home's id and name. */
class QrScan(
    private val screen: Screen,
    private val cloud: CloudBox,
    private val paired: (server: String, endpoint: String, homeId: String, homeName: String) -> Unit
) {
    private val ctx = screen.activity
    private val reading = Executors.newSingleThreadExecutor()

    @Volatile private var busy = false

    fun start() {
        cloud.showError(null)
        if (!ctx.mayUseCamera()) {
            ctx.requestPermissions(arrayOf(Manifest.permission.CAMERA), SCAN)
            return
        }
        // Prefer back camera for scanning a screen QR code
        if (screen.saved.getBoolean("front", false)) screen.saved.edit { putBoolean("front", false) }
        busy = false
        screen.scanningQr = true
        screen.previewOn = false
        screen.refresh()
    }

    fun stop() {
        if (!screen.scanningQr) return
        screen.scanningQr = false
        screen.previewOn = false
        screen.refresh()
    }

    /** The screen goes: nothing is read any more. */
    fun end() {
        screen.scanningQr = false
        reading.shutdown()
    }

    /** The camera's frames, read for a code on a thread of their own. */
    fun frames(): ImageAnalysis {
        val analysis = ImageAnalysis.Builder()
            .setBackpressureStrategy(ImageAnalysis.STRATEGY_KEEP_ONLY_LATEST)
            .build()
        val wanted = { screen.scanningQr && !busy }
        analysis.setAnalyzer(
            reading,
            QrFrames(wanted) { qr ->
                busy = true
                screen.scanningQr = false
                ctx.runOnUiThread { runRedeem(qr) }
            }
        )
        return analysis
    }

    fun redeem(qr: PairQr) {
        if (busy) return
        busy = true
        runRedeem(qr)
    }

    private fun runRedeem(qr: PairQr) {
        cloud.showError(null)
        cloud.scanWaits(R.string.setup_pairing)
        thread {
            val res = runCatching { pairWithCode(ctx, qr) }
            ctx.runOnUiThread {
                busy = false
                cloud.scanWaits(null)
                res.onSuccess { home ->
                    paired(qr.server, "${qr.server.trimEnd('/')}${home.wsPath}", home.homeId, home.homeName)
                }.onFailure {
                    cloud.showError(it, R.string.setup_pair_failed)
                    screen.refresh()
                }
            }
        }
    }
}
