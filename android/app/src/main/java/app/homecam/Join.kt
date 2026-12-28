package app.homecam

import androidx.annotation.StringRes
import java.net.HttpURLConnection
import java.net.URL
import org.json.JSONArray
import org.json.JSONObject

/**
 * Joining a home through the homecam server, for a phone that cannot find the home computer (it is
 * away, or not on the home Wi-Fi). The owner logs in on the phone; the server lists their homes,
 * with the home computer's addresses on the home network, and approves this camera on the chosen home.
 * The video never goes through the server: the phone records into itself and sends to the home computer
 * once it is on the home Wi-Fi.
 */
object Join {
    const val DEFAULT_SERVER = "https://api.oldphonehomecam.com"

    class DisplayError(@StringRes val text: Int, vararg val args: Any) : IllegalStateException()

    class CodeNeeded : IllegalStateException()

    /** A home on the server: [lan] are its home computer's addresses on the home network. */
    data class Home(val id: String, val name: String, val lan: List<String>)

    /** Parsed `homecam://pair?s=<server>&h=<homeId>&t=<token>` QR payload. */
    data class PairQr(val server: String, val homeId: String, val token: String)

    /** Result of `POST /api/pair` after scanning a QR code. */
    data class PairResult(val homeId: String, val homeName: String, val wsPath: String, val lan: List<String>)

    /** Direct cloud WebSocket endpoint accepted by `recorder::link`. */
    fun cloudEndpoint(server: String, homeId: String): String = "${server.trimEnd('/')}/ws/camera?home_id=$homeId"

    /** Parse a pairing QR payload (`homecam://pair?s=...&h=...&t=...`). */
    fun parseQr(raw: String): PairQr? {
        val uri = runCatching { android.net.Uri.parse(raw.trim()) }.getOrNull() ?: return null
        if (uri.scheme != "homecam" || uri.host != "pair") return null
        val s = uri.getQueryParameter("s")?.takeIf { it.isNotBlank() } ?: return null
        val h = uri.getQueryParameter("h")?.takeIf { it.isNotBlank() } ?: return null
        val t = uri.getQueryParameter("t")?.takeIf { it.isNotBlank() } ?: return null
        return PairQr(server(s), h, t)
    }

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

    /** The server's address as typed, or an error: HTTPS only (plain HTTP for the emulator's host). */
    fun server(typed: String): String {
        val s = typed.trim().trimEnd('/').let { if (it.contains("://")) it else "https://$it" }
        val local = s.startsWith("http://10.0.2.2") || s.startsWith("http://127.0.0.1") || s.startsWith("http://localhost")
        if (!s.startsWith("https://") && !local) throw DisplayError(R.string.setup_server_https)
        return s
    }

    /** A login: the login cookie, and the device cookie the server gives a phone that had none. */
    data class Login(val cookie: String, val device: String?)

    /**
     * Log in as the owner. [device] is this phone's device cookie from an earlier login: with it,
     * strangers failing on purpose never make the owner's login wait.
     */
    fun login(server: String, password: String, code: String, device: String?): Login {
        val c = open("$server/api/login", "POST", device)
        send(c, JSONObject().put("password", password).put("code", code).toString())
        val (status, body, cookies) = read(c)
        if (status != 200) {
            // The current server signals this login challenge in the response body.
            if (body.trim().equals("code needed", ignoreCase = true)) throw CodeNeeded()
            throw responseError(status, body)
        }
        val login = cookieNamed(cookies, "hc_session") ?: throw DisplayError(R.string.setup_server_login_failed)
        return Login(login, cookieNamed(cookies, "hc_device"))
    }

    /** `name=value` of the cookie [name] among [cookies]: `__Host-` prefixed on HTTPS (a name only the server's own address can set). */
    fun cookieNamed(cookies: List<String>, name: String): String? =
        cookies.map { it.trim() }.firstOrNull { it.startsWith("__Host-$name=") || it.startsWith("$name=") }?.substringBefore(';')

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

    /** Approve this camera on [home]. */
    fun join(server: String, cookie: String, homeId: String, camera: String) {
        val c = open("$server/api/join", "POST", cookie)
        send(c, JSONObject().put("home_id", homeId).put("camera", camera).toString())
        val (status, body) = read(c)
        if (status != 200) throw responseError(status, body)
    }

    private fun responseError(status: Int, body: String): IllegalStateException =
        if (body.isEmpty()) DisplayError(R.string.setup_server_status, status) else IllegalStateException(body)

    private fun open(url: String, method: String, cookie: String?): HttpURLConnection =
        (URL(url).openConnection() as HttpURLConnection).apply {
            requestMethod = method
            connectTimeout = 10_000
            readTimeout = 20_000
            instanceFollowRedirects = false
            if (cookie != null) setRequestProperty("Cookie", cookie)
        }

    private fun send(c: HttpURLConnection, json: String) {
        c.doOutput = true
        c.setRequestProperty("Content-Type", "application/json")
        c.outputStream.use { it.write(json.toByteArray()) }
    }

    private data class Resp(val status: Int, val body: String, val cookies: List<String>)

    private fun read(c: HttpURLConnection): Resp = try {
        val status = c.responseCode
        val stream = if (status < 400) c.inputStream else c.errorStream
        Resp(status, stream?.bufferedReader()?.use { it.readText() } ?: "", c.headerFields["Set-Cookie"].orEmpty())
    } catch (e: java.io.IOException) {
        val detail = e.message.toString().trimEnd()
        if (detail.isEmpty()) throw DisplayError(R.string.setup_server_unreachable_no_detail)
        throw DisplayError(R.string.setup_server_unreachable, detail.removeSuffix("."))
    } finally {
        c.disconnect()
    }
}
