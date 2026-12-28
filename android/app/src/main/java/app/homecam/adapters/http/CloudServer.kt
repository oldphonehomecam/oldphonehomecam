/* The server's answers to a phone that wants to join a home. */
package app.homecam.adapters.http

import app.homecam.R
import app.homecam.models.Home
import app.homecam.models.Login
import app.homecam.models.PairResult
import org.json.JSONArray
import org.json.JSONObject

/**
 * Joining a home through the homecam server, for a phone that cannot find the home computer (it is
 * away, or not on the home Wi-Fi). The owner logs in on the phone; the server lists their homes,
 * with the home computer's addresses on the home network, and approves this camera on the chosen home.
 * The video never goes through the server: the phone records into itself and sends to the home computer
 * once it is on the home Wi-Fi.
 */
object CloudServer {
    /** Redeem a 5-minute single-use QR pairing token and approve this phone's P-256 key. */
    fun pair(server: String, token: String, camera: String): PairResult {
        val c = open("$server/api/pair", "POST", null)
        send(c, JSONObject().put("token", token).put("camera", camera).toString())
        val (status, body, _) = read(c)
        if (status != 200) throw responseError(status, body)
        val obj = JSONObject(body)
        val lanArr = obj.optJSONArray("lan") ?: JSONArray()
        return PairResult(
            homeId = obj.getString("home_id"),
            homeName = obj.optString("home_name", obj.getString("home_id")),
            wsPath = obj.optString("ws_path", "/ws/camera?home_id=${obj.getString("homeId")}"),
            lan = (0 until lanArr.length()).map { lanArr.getString(it) }
        )
    }

    /**
     * Log in as the owner. [device] is this phone's device cookie from an earlier login: with it,
     * strangers failing on purpose never make the owner's login wait.
     */
    fun login(server: String, password: String, code: String, device: String?): Login {
        val c = open("$server/api/login", "POST", device)
        send(c, JSONObject().put("password", password).put("code", code).toString())
        val (status, body, cookies) = read(c)
        if (status != 200) throw loginError(status, body)
        val login = cookieNamed(cookies, "hc_session") ?: throw DisplayError(R.string.setup_server_login_failed)
        return Login(login, cookieNamed(cookies, "hc_device"))
    }

    // The current server signals this login challenge in the response body.
    private fun loginError(status: Int, body: String): IllegalStateException =
        if (body.trim().equals("code needed", ignoreCase = true)) CodeNeeded() else responseError(status, body)

    /** The owner's homes; null when the login is no longer valid. */
    fun homes(server: String, cookie: String): List<Home>? {
        val (status, body) = read(open("$server/api/homes", "GET", cookie))
        if (status == 401) return null
        if (status != 200) throw responseError(status, body)
        val arr = JSONArray(body)
        return (0 until arr.length()).map { i ->
            val h = arr.getJSONObject(i)
            val lan = h.optJSONArray("lan") ?: JSONArray()
            Home(h.getString("id"), h.getString("name"), (0 until lan.length()).map { lan.getString(it) })
        }
    }

    /** Approve this camera on the home. */
    fun join(server: String, cookie: String, homeId: String, camera: String) {
        val c = open("$server/api/join", "POST", cookie)
        send(c, JSONObject().put("home_id", homeId).put("camera", camera).toString())
        val (status, body) = read(c)
        if (status != 200) throw responseError(status, body)
    }
}
