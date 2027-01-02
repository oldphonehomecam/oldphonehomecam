/* Handles the "Snooze 1h" notification button in the background without opening the app. */
package app.homecam.actions

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import app.homecam.adapters.http.AlertServer
import app.homecam.adapters.http.SnoozeRequest
import app.homecam.adapters.notifications.EXTRA_HOME_ID
import app.homecam.adapters.notifications.EXTRA_NOTIFY_ID
import app.homecam.adapters.notifications.EXTRA_RULE_ID
import app.homecam.adapters.notifications.EXTRA_SCOPE
import app.homecam.adapters.notifications.cancelAlertNotification
import app.homecam.adapters.preferences.saved
import app.homecam.adapters.preferences.serverOrigin
import app.homecam.adapters.web.loginCookie
import java.util.concurrent.Executors

private const val SNOOZE_ONE_HOUR_SECS = 3600

class AlertSnoozeReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val homeId = intent.getStringExtra(EXTRA_HOME_ID).orEmpty()
        if (homeId.isBlank()) return
        val ruleId = intent.getStringExtra(EXTRA_RULE_ID)?.ifBlank { null }
        val scope = intent.getStringExtra(EXTRA_SCOPE).orEmpty().ifBlank { "personal" }
        val notifyId = intent.getIntExtra(EXTRA_NOTIFY_ID, 0)
        val app = context.applicationContext
        val pending = goAsync()
        io.execute {
            try {
                val origin = app.saved.serverOrigin()
                val cookie = loginCookie(origin)
                if (cookie != null) {
                    val req = SnoozeRequest(homeId, scope, ruleId, SNOOZE_ONE_HOUR_SECS)
                    AlertServer.snoozeAlert(origin, cookie, req)
                }
                if (notifyId != 0) cancelAlertNotification(app, notifyId)
            } catch (_: Exception) {
                if (notifyId != 0) cancelAlertNotification(app, notifyId)
            } finally {
                pending.finish()
            }
        }
    }

    companion object {
        private val io = Executors.newSingleThreadExecutor()
    }
}
