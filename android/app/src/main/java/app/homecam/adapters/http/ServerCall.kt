/* One HTTP call to the server: its address, the JSON sent, the answer and its cookies. */
package app.homecam.adapters.http

import app.homecam.R
import java.net.HttpURLConnection
import java.net.URL

internal fun open(url: String, method: String, cookie: String?): HttpURLConnection =
    (URL(url).openConnection() as HttpURLConnection).apply {
        requestMethod = method
        connectTimeout = 10_000
        readTimeout = 20_000
        instanceFollowRedirects = false
        if (cookie != null) setRequestProperty("Cookie", cookie)
    }

internal fun send(c: HttpURLConnection, json: String) {
    c.doOutput = true
    c.setRequestProperty("Content-Type", "application/json")
    c.outputStream.use { it.write(json.toByteArray()) }
}

internal data class Resp(val status: Int, val body: String, val cookies: List<String>)

internal fun read(c: HttpURLConnection): Resp = try {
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

/**
 * `name=value` of the cookie [name] among [cookies]: `__Host-` prefixed on HTTPS (a name only the server's own
 * address can set).
 */
fun cookieNamed(cookies: List<String>, name: String): String? = cookies.map {
    it.trim()
}.firstOrNull { it.startsWith("__Host-$name=") || it.startsWith("$name=") }?.substringBefore(';')

/** The server's address as typed, or an error: HTTPS only (plain HTTP for the emulator's host). */
fun serverAddress(typed: String): String {
    val s = typed.trim().trimEnd('/').let { if (it.contains("://")) it else "https://$it" }
    val local = s.startsWith("http://10.0.2.2") || s.startsWith("http://127.0.0.1") || s.startsWith("http://localhost")
    if (!s.startsWith("https://") && !local) throw DisplayError(R.string.setup_server_https)
    return s
}
