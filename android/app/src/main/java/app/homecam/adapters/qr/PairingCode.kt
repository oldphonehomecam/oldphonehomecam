/* The pairing QR code's text (`homecam://pair?s=...&h=...&t=...`), read. */
package app.homecam.adapters.qr

import androidx.core.net.toUri
import app.homecam.adapters.http.serverAddress
import app.homecam.models.PairQr

/** What the code says; null when it's some other code, or its server isn't reached over HTTPS. */
fun pairingCode(raw: String): PairQr? {
    val uri = runCatching { raw.trim().toUri() }.getOrNull() ?: return null
    if (uri.scheme != "homecam" || uri.host != "pair") return null
    val s = uri.getQueryParameter("s")?.takeIf { it.isNotBlank() } ?: return null
    val h = uri.getQueryParameter("h")?.takeIf { it.isNotBlank() } ?: return null
    val t = uri.getQueryParameter("t")?.takeIf { it.isNotBlank() } ?: return null
    val server = runCatching { serverAddress(s) }.getOrNull() ?: return null
    return PairQr(server, h, t)
}
