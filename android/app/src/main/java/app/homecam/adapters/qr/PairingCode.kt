/* The pairing QR code's text (`https://…/camera?home_id=…#pair=…` or older `homecam://pair`), read. */
package app.homecam.adapters.qr

import app.homecam.adapters.http.serverAddress
import app.homecam.models.PairQr
import java.net.URI
import java.net.URLDecoder

private fun params(raw: String?): Map<String, String> = raw.orEmpty()
    .split('&')
    .mapNotNull { part ->
        val eq = part.indexOf('=')
        if (eq <= 0) return@mapNotNull null
        val k = URLDecoder.decode(part.substring(0, eq), "UTF-8")
        val v = URLDecoder.decode(part.substring(eq + 1), "UTF-8")
        k to v
    }
    .toMap()

private fun parseLegacy(uri: URI, query: Map<String, String>): PairQr? {
    if (uri.host != "pair") return null
    val s = query["s"]?.takeIf { it.isNotBlank() } ?: return null
    val h = query["h"]?.takeIf { it.isNotBlank() } ?: return null
    val t = query["t"]?.takeIf { it.isNotBlank() } ?: return null
    val server = runCatching { serverAddress(s) }.getOrNull() ?: return null
    return PairQr(server, h, t)
}

private fun parseWeb(uri: URI, query: Map<String, String>): PairQr? {
    val path = uri.path?.trimEnd('/') ?: return null
    if (path != "/camera") return null
    val authority = uri.rawAuthority?.takeIf { it.isNotBlank() } ?: return null
    val server = runCatching { serverAddress("${uri.scheme.lowercase()}://$authority") }.getOrNull() ?: return null
    val h = (query["home_id"] ?: query["h"])?.takeIf { it.isNotBlank() } ?: return null
    val frag = params(uri.rawFragment)
    val t = (frag["pair"] ?: frag["t"] ?: query["pair"])?.takeIf { it.isNotBlank() } ?: return null
    return PairQr(server, h, t)
}

/** What the code says; null when it's some other code, or its server isn't reached over HTTPS. */
fun pairingCode(raw: String): PairQr? {
    val uri = runCatching { URI(raw.trim()) }.getOrNull() ?: return null
    val query = params(uri.rawQuery)
    return when (uri.scheme?.lowercase()) {
        "homecam" -> parseLegacy(uri, query)
        "https", "http" -> parseWeb(uri, query)
        else -> null
    }
}
