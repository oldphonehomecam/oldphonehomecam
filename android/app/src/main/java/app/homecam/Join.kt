package app.homecam

import org.json.JSONArray
import org.json.JSONObject
import java.net.HttpURLConnection
import java.net.URL

/**
 * Joining a home through the homecam server, for a phone that cannot find the home's agent (it is
 * away, or not on the home Wi-Fi). The owner logs in on the phone; the server lists their homes,
 * with the agent's addresses on the home network, and approves this camera on the chosen home.
 * The video never goes through the server: the phone records into itself and sends to the agent
 * once it is on the home Wi-Fi.
 */
object Join {
    /** A home on the server: [lan] are its agent's addresses on the home network. */
    data class Home(val id: String, val name: String, val lan: List<String>)

    /** The server's address as typed, or an error: HTTPS only (plain HTTP for the emulator's host). */
    fun server(typed: String): String {
        val s = typed.trim().trimEnd('/').let { if (it.contains("://")) it else "https://$it" }
        val local = s.startsWith("http://10.0.2.2") || s.startsWith("http://127.0.0.1") || s.startsWith("http://localhost")
        if (!s.startsWith("https://") && !local) throw IllegalStateException("the server's address starts with https://")
        return s
    }

    /** Log in as the owner: the session cookie. */
    fun login(server: String, password: String, code: String): String {
        val c = open("$server/api/login", "POST", null)
        send(c, JSONObject().put("password", password).put("code", code).toString())
        val (status, body, cookies) = read(c)
        if (status != 200) throw IllegalStateException(body.ifEmpty { "the server answered $status" })
        val cookie = cookies.firstOrNull { it.startsWith("hc_session=") }
            ?: throw IllegalStateException("the server did not log in")
        return cookie.substringBefore(';')
    }

    /** The owner's homes; null when the session is no longer valid. */
    fun homes(server: String, cookie: String): List<Home>? {
        val (status, body) = read(open("$server/api/homes", "GET", cookie))
        if (status == 401) return null
        if (status != 200) throw IllegalStateException(body.ifEmpty { "the server answered $status" })
        val arr = JSONArray(body)
        return (0 until arr.length()).map { i ->
            val h = arr.getJSONObject(i)
            val lan = h.optJSONArray("lan") ?: JSONArray()
            Home(h.getString("id"), h.getString("name"), (0 until lan.length()).map { lan.getString(it) })
        }
    }

    /** Approve this camera on [site]. */
    fun join(server: String, cookie: String, site: String, camera: String) {
        val c = open("$server/api/join", "POST", cookie)
        send(c, JSONObject().put("site", site).put("camera", camera).toString())
        val (status, body) = read(c)
        if (status != 200) throw IllegalStateException(body.ifEmpty { "the server answered $status" })
    }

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

    private fun read(c: HttpURLConnection): Resp {
        return try {
            val status = c.responseCode
            val stream = if (status < 400) c.inputStream else c.errorStream
            Resp(status, stream?.bufferedReader()?.use { it.readText() } ?: "", c.headerFields["Set-Cookie"].orEmpty())
        } catch (e: java.io.IOException) {
            throw IllegalStateException("cannot reach the server: ${e.message}")
        } finally {
            c.disconnect()
        }
    }
}
