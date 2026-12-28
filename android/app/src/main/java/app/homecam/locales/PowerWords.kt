/* The line about the phone's power in the details: battery, charging, heat, lower quality. */
package app.homecam.locales

import android.content.Context
import app.homecam.R

/** [battery]: percent, null when the phone doesn't tell. */
fun powerLine(ctx: Context, battery: Int?, plugged: Boolean, hot: Boolean, saver: Boolean): String {
    battery ?: return ctx.getString(withoutBattery(hot, saver))
    val label = if (plugged) charging(hot, saver) else onBattery(hot, saver)
    return ctx.getString(label, battery)
}

private fun withoutBattery(hot: Boolean, saver: Boolean): Int = when {
    hot && saver -> R.string.power_details_hot_saver
    hot -> R.string.power_details_hot
    saver -> R.string.power_details_saver
    else -> R.string.power_details_unknown
}

private fun charging(hot: Boolean, saver: Boolean): Int = when {
    hot && saver -> R.string.power_details_charging_hot_saver
    hot -> R.string.power_details_charging_hot
    saver -> R.string.power_details_charging_saver
    else -> R.string.power_details_charging
}

private fun onBattery(hot: Boolean, saver: Boolean): Int = when {
    hot && saver -> R.string.power_details_battery_hot_saver
    hot -> R.string.power_details_battery_hot
    saver -> R.string.power_details_battery_saver
    else -> R.string.power_details_battery
}
