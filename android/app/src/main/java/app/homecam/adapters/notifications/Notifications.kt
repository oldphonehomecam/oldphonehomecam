/* What the app's notifications share: Android's list of them, and the screen that a tap opens. */
package app.homecam.adapters.notifications

import android.app.NotificationManager
import android.content.Context
import android.content.Intent

internal fun notifications(ctx: Context) = ctx.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager

/** The app's one screen, by its class as the manifest names it. */
internal fun openScreen(ctx: Context): Intent =
    Intent().setComponent(ctx.packageManager.getLaunchIntentForPackage(ctx.packageName)?.component)
