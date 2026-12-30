/* Pairing with the QR code on another device, with viewfinder lock-on feedback. */
package app.homecam.pages.setup

import android.Manifest
import android.content.Intent
import android.provider.Settings
import androidx.camera.core.ImageAnalysis
import androidx.core.content.edit
import androidx.core.net.toUri
import app.homecam.R
import app.homecam.actions.pairWithCode
import app.homecam.adapters.qr.QrFrames
import app.homecam.models.PairQr
import app.homecam.pages.SCAN
import app.homecam.pages.Screen
import app.homecam.pages.cameraRefusedForGood
import app.homecam.pages.mayUseCamera
import java.util.concurrent.Executors
import kotlin.concurrent.thread

/** Once accepted, [paired] gets the origin, camera endpoint, home id and name. */
class QrScan(
    private val screen: Screen,
    private val cloud: CloudBox,
    private val hapticConfirm: () -> Unit,
    private val paired: (server: String, endpoint: String, homeId: String, homeName: String) -> Unit
) {
    private val ctx = screen.activity
    private val reading = Executors.newSingleThreadExecutor()

    @Volatile private var busy = false

    fun start() {
        cloud.showQrError(null)
        if (!ctx.mayUseCamera()) return askCamera()
        if (screen.saved.getBoolean("front", false)) screen.saved.edit { putBoolean("front", false) }
        busy = false
        screen.qrLocked = false
        screen.scanningQr = true
        screen.previewOn = false
        screen.refresh()
        @Suppress("DEPRECATION")
        cloud.view.announceForAccessibility(ctx.getString(R.string.setup_qr_announce_open))
        cloud.focusCancelScan()
    }

    private fun askCamera() = if (ctx.cameraRefusedForGood()) {
        val uri = "package:${ctx.packageName}".toUri()
        runCatching { ctx.startActivity(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, uri)) }
        screen.refresh()
    } else {
        ctx.requestPermissions(arrayOf(Manifest.permission.CAMERA), SCAN)
    }

    fun stop() {
        if (!screen.scanningQr && !screen.qrLocked) return
        screen.scanningQr = false
        screen.qrLocked = false
        screen.previewOn = false
        screen.refresh()
    }

    fun end() {
        screen.scanningQr = false
        screen.qrLocked = false
        reading.shutdown()
    }

    /** The camera's frames, read for a code on a thread of their own. */
    fun frames(): ImageAnalysis = ImageAnalysis.Builder()
        .setBackpressureStrategy(ImageAnalysis.STRATEGY_KEEP_ONLY_LATEST)
        .build()
        .apply { setAnalyzer(reading, QrFrames({ screen.scanningQr && !busy }) { onDecode(it) }) }

    private fun onDecode(qr: PairQr) {
        busy = true
        screen.qrLocked = true
        ctx.runOnUiThread {
            hapticConfirm()
            @Suppress("DEPRECATION")
            cloud.view.announceForAccessibility(ctx.getString(R.string.setup_qr_announce_found))
            screen.refresh()
            runRedeem(qr)
        }
    }

    fun redeem(qr: PairQr) {
        if (busy) return
        busy = true
        runRedeem(qr)
    }

    private fun runRedeem(qr: PairQr) {
        cloud.showQrError(null)
        cloud.scanWaits(R.string.setup_pairing)
        thread {
            val res = runCatching { pairWithCode(ctx, qr) }
            ctx.runOnUiThread {
                busy = false
                screen.scanningQr = false
                screen.qrLocked = false
                screen.previewOn = false
                cloud.scanWaits(null)
                res.onSuccess { h ->
                    paired(qr.server, "${qr.server.trimEnd('/')}${h.wsPath}", h.homeId, h.homeName)
                }.onFailure {
                    cloud.showQrError(formatCloudError(ctx, it, R.string.setup_pair_failed))
                    screen.refresh()
                }
            }
        }
    }
}
