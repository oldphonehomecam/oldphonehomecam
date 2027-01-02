/* Alert push notifications: normal & urgent channels, private BigPicture, Watch & Snooze 1h actions. */
package app.homecam.adapters.notifications

import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import androidx.core.app.NotificationCompat
import app.homecam.R

const val WATCH_URL = "watch_url"
const val ACTION_ALERT_SNOOZE = "app.homecam.ACTION_ALERT_SNOOZE"
const val EXTRA_HOME_ID = "home_id"
const val EXTRA_RULE_ID = "rule_id"
const val EXTRA_SCOPE = "scope"
const val EXTRA_NOTIFY_ID = "notify_id"

private const val CHANNEL_NORMAL = "alerts-normal"
private const val CHANNEL_URGENT = "alerts-urgent"
private const val SNOOZE_RECEIVER = "app.homecam.actions.AlertSnoozeReceiver"

fun ensureAlertChannels(ctx: Context) {
    val nm = notifications(ctx)
    nm.createNotificationChannel(
        NotificationChannel(
            CHANNEL_NORMAL,
            ctx.getString(R.string.notification_alerts_normal_channel),
            NotificationManager.IMPORTANCE_DEFAULT
        ).apply { description = ctx.getString(R.string.notification_alerts_normal_description) }
    )
    nm.createNotificationChannel(
        NotificationChannel(
            CHANNEL_URGENT,
            ctx.getString(R.string.notification_alerts_urgent_channel),
            NotificationManager.IMPORTANCE_HIGH
        ).apply {
            description = ctx.getString(R.string.notification_alerts_urgent_description)
            enableVibration(true)
        }
    )
}

fun showAlertNotification(ctx: Context, data: Map<String, String>, picture: Bitmap?) {
    ensureAlertChannels(ctx)
    val alertId = data["alert_id"].orEmpty().ifBlank { System.currentTimeMillis().toString() }
    val homeId = data["home_id"].orEmpty()
    val ruleId = data["rule_id"].orEmpty()
    val urgent = data["urgency"] == "urgent"
    val title = data["title"].orEmpty().ifBlank { ctx.getString(R.string.notification_alerts_normal_channel) }
    val body = data["body"].orEmpty()
    val deepLink = data["deep_link"].orEmpty().ifBlank { "/watch" }
    val notifyId = 1000 + (alertId.hashCode() and 0x7fff)
    val flags = PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT
    val watchPending = PendingIntent.getActivity(
        ctx,
        notifyId,
        openScreen(ctx).putExtra(WATCH_URL, deepLink)
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP),
        flags
    )
    val builder = NotificationCompat.Builder(ctx, if (urgent) CHANNEL_URGENT else CHANNEL_NORMAL)
        .setSmallIcon(android.R.drawable.ic_menu_camera)
        .setContentTitle(title)
        .setContentText(body)
        .setContentIntent(watchPending)
        .setAutoCancel(true)
        .setPriority(if (urgent) NotificationCompat.PRIORITY_HIGH else NotificationCompat.PRIORITY_DEFAULT)
        .setCategory(if (urgent) NotificationCompat.CATEGORY_ALARM else NotificationCompat.CATEGORY_EVENT)
        .addAction(0, ctx.getString(R.string.notification_alert_watch), watchPending)
    if (homeId.isNotEmpty()) {
        val snooze = Intent(ACTION_ALERT_SNOOZE).setClassName(ctx, SNOOZE_RECEIVER)
            .putExtra(EXTRA_HOME_ID, homeId)
            .putExtra(EXTRA_RULE_ID, ruleId)
            .putExtra(EXTRA_SCOPE, if (data["can_snooze_home"] == "1") "home" else "personal")
            .putExtra(EXTRA_NOTIFY_ID, notifyId)
        val snoozePending = PendingIntent.getBroadcast(ctx, notifyId + 40_000, snooze, flags)
        builder.addAction(0, ctx.getString(R.string.notification_alert_snooze_1h), snoozePending)
    }
    if (picture != null) {
        builder.setLargeIcon(picture)
            .setStyle(NotificationCompat.BigPictureStyle().bigPicture(picture).bigLargeIcon(null as Bitmap?))
    } else {
        builder.setStyle(NotificationCompat.BigTextStyle().bigText(body))
    }
    notifications(ctx).notify(notifyId, builder.build())
}

fun cancelAlertNotification(ctx: Context, notifyId: Int) = notifications(ctx).cancel(notifyId)
