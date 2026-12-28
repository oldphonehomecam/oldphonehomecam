/* The notification that stands while this phone is a camera. */
package app.homecam.adapters.notifications

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import androidx.core.app.NotificationCompat
import androidx.core.app.ServiceCompat
import app.homecam.R

/** The number Android knows it by. */
private const val CAMERA_NOTIFICATION = 1

/** Its own channel at default importance (silent), so the notification stays in the
 *  main section, not folded into the silent ones (SYSTEM §18). */
private const val CHANNEL = "camera-on"

/** The sign while [service] records (SYSTEM §18): "Camera on · <name>" or "Recording a video ·
 *  <name>", what it does, and "Stop camera", which sends [stop] to the service. */
class CameraNotification(private val service: Service, private val stop: Intent) {
    /** the camera's name */
    var name = ""
    private var shown = ""

    /** Puts the service in the foreground, with this as its sign. */
    fun start() = ServiceCompat.startForeground(
        service,
        CAMERA_NOTIFICATION,
        build(service.getString(R.string.camera_on), service.getString(R.string.notification_connecting)),
        if (Build.VERSION.SDK_INT >= 29) ServiceInfo.FOREGROUND_SERVICE_TYPE_CAMERA else 0
    )

    /** Says this from now, if it doesn't yet. */
    fun say(headline: String, line: String) {
        if (headline + line == shown) return
        shown = headline + line
        notifications(service).notify(CAMERA_NOTIFICATION, build(headline, line))
    }

    private fun build(headline: String, line: String): Notification {
        makeChannel(service)
        val open = PendingIntent.getActivity(service, 0, openScreen(service), PendingIntent.FLAG_IMMUTABLE)
        val end = PendingIntent.getService(service, 1, stop, PendingIntent.FLAG_IMMUTABLE)
        return NotificationCompat.Builder(service, CHANNEL)
            .setContentTitle(
                if (name.isEmpty()) headline else service.getString(R.string.notification_named_camera, headline, name)
            )
            .setContentText(line)
            .setSmallIcon(android.R.drawable.ic_menu_camera)
            .setOngoing(true)
            .setSilent(true)
            .setOnlyAlertOnce(true)
            .setCategory(NotificationCompat.CATEGORY_SERVICE)
            .setForegroundServiceBehavior(NotificationCompat.FOREGROUND_SERVICE_IMMEDIATE)
            .setContentIntent(open)
            .addAction(0, service.getString(R.string.camera_stop), end)
            .build()
    }
}

private fun makeChannel(ctx: Context) {
    val nm = notifications(ctx)
    nm.deleteNotificationChannel("camera")
    nm.createNotificationChannel(
        NotificationChannel(CHANNEL, ctx.getString(R.string.camera_on), NotificationManager.IMPORTANCE_DEFAULT).apply {
            description = ctx.getString(R.string.notification_camera_channel_description)
            setSound(null, null)
            enableVibration(false)
            setShowBadge(false)
        }
    )
}
