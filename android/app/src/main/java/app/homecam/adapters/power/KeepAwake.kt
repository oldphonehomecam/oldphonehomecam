/* Keeps the processor and the Wi-Fi working with the screen off, while the camera records. */
package app.homecam.adapters.power

import android.content.Context
import android.net.wifi.WifiManager
import android.os.PowerManager

class KeepAwake {
    private var wake: PowerManager.WakeLock? = null
    private var wifi: WifiManager.WifiLock? = null

    fun start(ctx: Context) {
        wake =
            (ctx.getSystemService(Context.POWER_SERVICE) as PowerManager)
                .newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "homecam:camera")
                .apply { acquire() }
        @Suppress("DEPRECATION")
        wifi =
            (ctx.applicationContext.getSystemService(Context.WIFI_SERVICE) as WifiManager)
                .createWifiLock(WifiManager.WIFI_MODE_FULL_HIGH_PERF, "homecam:upload")
                .apply { acquire() }
    }

    fun stop() {
        wake?.release()
        wifi?.release()
    }
}
