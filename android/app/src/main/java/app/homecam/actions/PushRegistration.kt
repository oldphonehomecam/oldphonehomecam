/* Registers this phone's FCM token with the cloud server for paid/family accounts, skipping de-Googled phones. */
package app.homecam.actions

import android.content.Context
import android.os.Build
import app.homecam.adapters.http.AlertServer
import app.homecam.adapters.notifications.ensureAlertChannels
import app.homecam.adapters.preferences.saved
import app.homecam.adapters.preferences.serverOrigin
import app.homecam.adapters.web.loginCookie
import com.google.android.gms.common.ConnectionResult
import com.google.android.gms.common.GoogleApiAvailability
import com.google.firebase.FirebaseApp
import com.google.firebase.messaging.FirebaseMessaging
import java.util.concurrent.Executors

object PushRegistration {
    private val io = Executors.newSingleThreadExecutor()

    @Volatile
    private var lastSyncedKey: String? = null

    private fun isPushAvailable(ctx: Context): Boolean = try {
        GoogleApiAvailability.getInstance().isGooglePlayServicesAvailable(ctx) == ConnectionResult.SUCCESS &&
            FirebaseApp.getApps(ctx).isNotEmpty()
    } catch (_: Throwable) {
        false
    }

    /** Ensure notification channels exist and sync the current FCM token when logged into a paid/family account. */
    fun sync(ctx: Context, onRegistered: (() -> Unit)? = null) {
        val app = ctx.applicationContext
        if (!isPushAvailable(app)) return
        val origin = app.saved.serverOrigin()
        if (loginCookie(origin) == null) return
        try {
            FirebaseMessaging.getInstance().token.addOnSuccessListener { token ->
                if (!token.isNullOrBlank()) registerToken(app, token, onRegistered)
            }
        } catch (_: Throwable) {
            // Missing Firebase config or Play Services: fall back cleanly to email-only alerts.
        }
    }

    /** Upload [token] on a background thread when the active login has paid or family alert access. */
    fun registerToken(ctx: Context, token: String, onRegistered: (() -> Unit)? = null) {
        val app = ctx.applicationContext
        io.execute {
            try {
                val origin = app.saved.serverOrigin()
                val cookie = loginCookie(origin) ?: return@execute
                val key = "$origin|${cookie.hashCode()}|$token"
                if (lastSyncedKey == key) return@execute
                if (!AlertServer.canReceiveAlerts(origin, cookie)) return@execute
                ensureAlertChannels(app)
                val device = "${Build.MANUFACTURER} ${Build.MODEL}".trim().take(80)
                if (AlertServer.registerPushDevice(origin, cookie, token, device)) {
                    lastSyncedKey = key
                    onRegistered?.invoke()
                }
            } catch (_: Exception) {
                // Transient network error: next onStart retries automatically.
            }
        }
    }
}
