/* The phone's power: battery, charging and heat, told to the core; and Android's battery saving. */
package app.homecam.adapters.power

import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.os.BatteryManager
import android.os.Build
import android.os.PowerManager
import app.homecam.Native

/** 45 °C */
private const val HOT_BATTERY = 450

/** Tells the running core ([handle]) how the phone's power is now. */
fun tellPower(ctx: Context, handle: Long) {
    val b = ctx.registerReceiver(null, IntentFilter(Intent.ACTION_BATTERY_CHANGED))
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
    Native.power(handle, pct, charging, isHot(ctx, b))
}

private fun isHot(ctx: Context, b: Intent?): Boolean = if (Build.VERSION.SDK_INT >= 29) {
    (ctx.getSystemService(Context.POWER_SERVICE) as PowerManager).currentThermalStatus >=
        PowerManager.THERMAL_STATUS_SEVERE
} else {
    // before Android 10 a phone doesn't say it's hot: its battery does, in tenths of a degree
    (b?.getIntExtra(BatteryManager.EXTRA_TEMPERATURE, 0) ?: 0) >= HOT_BATTERY
}

/** Android may stop this app to save battery. */
fun Context.mayBeStoppedForBattery(): Boolean =
    !(getSystemService(Context.POWER_SERVICE) as PowerManager).isIgnoringBatteryOptimizations(packageName)
