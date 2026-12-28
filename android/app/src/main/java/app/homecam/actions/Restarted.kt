/* After an update of the app or a restart of the phone: says that the camera is off. */
package app.homecam.actions

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import app.homecam.adapters.notifications.notifyStopped
import app.homecam.adapters.power.bootCount
import app.homecam.adapters.preferences.saveOff
import app.homecam.adapters.preferences.saved
import app.homecam.adapters.preferences.text
import app.homecam.models.Stop
import app.homecam.models.Stop.Why

/**
 * homecam was updated, or the phone restarted, while the camera was on. Android doesn't let a
 * camera start from the background, so it says so: a notification that starts it with one tap.
 * Android also sends "booted" to an app opened after a Force stop: the same boot count means the
 * person stopped it, which is a plain stop.
 */
class Restarted : BroadcastReceiver() {
    override fun onReceive(ctx: Context, intent: Intent) {
        val saved = ctx.saved
        if (!saved.getBoolean("on", false) || CameraService.running != null) return
        val update = intent.action == Intent.ACTION_MY_PACKAGE_REPLACED
        if (!update && saved.getInt("boot", -1) == bootCount(ctx)) {
            saved.saveOff(Stop(Why.Person))
            return
        }
        saved.saveOff(Stop(if (update) Why.Updated else Why.Restarted))
        notifyStopped(ctx, saved.text("name"), update)
    }
}
