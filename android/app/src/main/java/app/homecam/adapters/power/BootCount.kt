/* How many times the phone has started. */
package app.homecam.adapters.power

import android.content.Context
import android.provider.Settings

/** -1 where Android doesn't say. */
fun bootCount(ctx: Context): Int = Settings.Global.getInt(ctx.contentResolver, Settings.Global.BOOT_COUNT, -1)
