/* Receives privacy-first data-only FCM alert pushes and fetches pictures over authenticated HTTPS. */
package app.homecam.actions

import app.homecam.adapters.http.AlertServer
import app.homecam.adapters.notifications.showAlertNotification
import app.homecam.adapters.preferences.saved
import app.homecam.adapters.preferences.serverOrigin
import app.homecam.adapters.web.loginCookie
import com.google.firebase.messaging.FirebaseMessagingService
import com.google.firebase.messaging.RemoteMessage

class AlertMessagingService : FirebaseMessagingService() {
    override fun onNewToken(token: String) {
        PushRegistration.registerToken(applicationContext, token)
    }

    override fun onMessageReceived(message: RemoteMessage) {
        val data = message.data
        val alertId = data["alert_id"]?.takeIf { it.isNotBlank() } ?: return
        val origin = saved.serverOrigin()
        val cookie = loginCookie(origin)
        val picture = if (data["has_picture"] == "1" && cookie != null) {
            AlertServer.fetchAlertPicture(origin, cookie, alertId)
        } else {
            null
        }
        showAlertNotification(applicationContext, data, picture)
    }
}
