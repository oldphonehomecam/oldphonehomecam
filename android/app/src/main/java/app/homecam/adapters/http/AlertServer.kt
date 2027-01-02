/* Authenticated HTTP calls to the cloud server for push alerts, snooze, and private alert pictures. */
package app.homecam.adapters.http

import android.graphics.Bitmap
import android.graphics.BitmapFactory
import java.net.HttpURLConnection
import java.net.URL
import org.json.JSONArray
import org.json.JSONObject

private const val PICTURE_TIMEOUT_MS = 3_000

data class SnoozeRequest(val homeId: String, val scope: String, val ruleId: String?, val secs: Int)

object AlertServer {
    /** True when this account has a paid plan or is invited family on another paid home. */
    fun canReceiveAlerts(server: String, cookie: String): Boolean {
        val (status, body) = read(open("$server/api/me", "GET", cookie))
        if (status != 200) return false
        val me = JSONObject(body)
        val ok = me.optString("who") == "account" && !me.optBoolean("must_change_password", false)
        return when {
            !ok -> false
            me.optString("plan", "free") != "free" -> true
            else -> hasFamilyHome(server, cookie)
        }
    }

    private fun hasFamilyHome(server: String, cookie: String): Boolean {
        val (status, body) = read(open("$server/api/homes", "GET", cookie))
        if (status != 200) return false
        val arr = JSONArray(body)
        return (0 until arr.length()).any { arr.getJSONObject(it).optBoolean("family", false) }
    }

    /** Bind this phone's FCM token to the current cloud login. */
    fun registerPushDevice(server: String, cookie: String, token: String, deviceName: String): Boolean {
        val c = open("$server/api/me/push-devices", "POST", cookie)
        send(c, JSONObject().put("fcm_token", token).put("device_name", deviceName).toString())
        val (status, _) = read(c)
        return status in 200..299
    }

    /** Snooze alerts for [req] on the server (whole home/rule for owners, personal mute for family). */
    fun snoozeAlert(server: String, cookie: String, req: SnoozeRequest): Boolean {
        val c = open("$server/api/homes/${req.homeId}/alerts/snooze", "POST", cookie)
        val payload = JSONObject().put("scope", req.scope).put("duration_secs", req.secs)
        if (!req.ruleId.isNullOrBlank()) payload.put("rule_id", req.ruleId)
        send(c, payload.toString())
        val (status, _) = read(c)
        return status in 200..299
    }

    /** Fetch the alert's JPEG over authenticated HTTPS within 3 s, or null to fall back to text-only. */
    fun fetchAlertPicture(server: String, cookie: String, alertId: String): Bitmap? {
        val c = (URL("$server/api/alerts/$alertId/picture").openConnection() as HttpURLConnection).apply {
            requestMethod = "GET"
            connectTimeout = PICTURE_TIMEOUT_MS
            readTimeout = PICTURE_TIMEOUT_MS
            instanceFollowRedirects = false
            setRequestProperty("Cookie", cookie)
        }
        return try {
            if (c.responseCode == 200) BitmapFactory.decodeStream(c.inputStream) else null
        } catch (_: Exception) {
            null
        } finally {
            c.disconnect()
        }
    }
}
