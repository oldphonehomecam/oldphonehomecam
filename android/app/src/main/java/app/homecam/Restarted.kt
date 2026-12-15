package app.homecam

import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import androidx.core.app.NotificationCompat

/**
 * homecam was updated, or the phone restarted, while the camera was on. Android doesn't let a
 * camera start from the background, so it says so: a notification that starts it with one tap.
 * Android also sends "booted" to an app opened after a Force stop: the same boot count means the
 * person stopped it, which is a plain stop.
 */
class Restarted : BroadcastReceiver() {
    companion object {
        const val ID = 2
        const val START = "start"
    }

    /** How many times the phone has started; -1 where Android doesn't say. */
    fun bootCount(ctx: Context): Int = android.provider.Settings.Global.getInt(ctx.contentResolver, android.provider.Settings.Global.BOOT_COUNT, -1)

    override fun onReceive(ctx: Context, intent: Intent) {
        val prefs = ctx.getSharedPreferences("homecam", Context.MODE_PRIVATE)
        if (!prefs.getBoolean("on", false) || CamService.running != null) return
        val update = intent.action == Intent.ACTION_MY_PACKAGE_REPLACED
        if (!update && prefs.getInt("boot", -1) == bootCount(ctx)) {
            prefs.edit().putBoolean("on", false).putString("ended", "").apply()
            return
        }
        prefs.edit().putBoolean("on", false).putString("ended", if (update) "update" else "restart").apply()
        val nm = ctx.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
        nm.createNotificationChannel(NotificationChannel("stopped", "Camera stopped", NotificationManager.IMPORTANCE_DEFAULT).apply {
            description = "When Android stopped the camera and it needs a tap to start again."
        })
        val start = PendingIntent.getActivity(
            ctx, ID,
            Intent(ctx, MainActivity::class.java).putExtra(START, true).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )
        val name = prefs.getString("name", "") ?: ""
        nm.notify(ID, NotificationCompat.Builder(ctx, "stopped")
            .setContentTitle(if (name.isEmpty()) "Camera off" else "Camera off · $name")
            .setContentText((if (update) "homecam was updated." else "The phone restarted.") + " Tap to start the camera again.")
            .setSmallIcon(android.R.drawable.ic_menu_camera)
            .setContentIntent(start)
            .setAutoCancel(true)
            .build())
    }
}
