/* The notification that says Android stopped the camera, and starts it again with one tap. */
package app.homecam.adapters.notifications

import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import androidx.core.app.NotificationCompat
import app.homecam.R

/** The number Android knows it by. */
private const val STOPPED_NOTIFICATION = 2

/** In the screen's intent: start the camera at once. */
const val START = "start"

private const val CHANNEL = "stopped"

/** The camera [name] is off since an [update] of the app, else since the phone restarted. */
fun notifyStopped(ctx: Context, name: String, update: Boolean) {
    val nm = notifications(ctx)
    nm.createNotificationChannel(
        NotificationChannel(
            CHANNEL,
            ctx.getString(R.string.notification_stopped_channel),
            NotificationManager.IMPORTANCE_DEFAULT
        ).apply {
            description = ctx.getString(R.string.notification_stopped_channel_description)
        }
    )
    val start = PendingIntent.getActivity(
        ctx,
        STOPPED_NOTIFICATION,
        openScreen(ctx).putExtra(START, true).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP),
        PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT
    )
    val title = if (name.isEmpty()) {
        ctx.getString(R.string.notification_camera_off)
    } else {
        ctx.getString(R.string.notification_camera_off_named, name)
    }
    nm.notify(
        STOPPED_NOTIFICATION,
        NotificationCompat.Builder(ctx, CHANNEL)
            .setContentTitle(title)
            .setContentText(
                ctx.getString(if (update) R.string.notification_app_updated else R.string.notification_phone_restarted)
            )
            .setSmallIcon(android.R.drawable.ic_menu_camera)
            .setContentIntent(start)
            .setAutoCancel(true)
            .build()
    )
}

/** The camera runs again. */
fun clearStopped(ctx: Context) = notifications(ctx).cancel(STOPPED_NOTIFICATION)
