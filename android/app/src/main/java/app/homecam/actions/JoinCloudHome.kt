/* Joining a home on the server: sign in and list the homes, or pair with a QR code. Not on the main thread. */
package app.homecam.actions

import android.content.Context
import app.homecam.R
import app.homecam.adapters.core.cameraId
import app.homecam.adapters.http.CloudServer
import app.homecam.adapters.http.DisplayError
import app.homecam.adapters.http.serverAddress
import app.homecam.adapters.web.deviceCookie
import app.homecam.adapters.web.syncCookie
import app.homecam.models.Home
import app.homecam.models.PairQr
import app.homecam.models.PairResult
import app.homecam.models.SignedIn

/** Signs in on [typed] (the server's address as typed), for the app and its web pages. */
fun signIn(typed: String, password: String, code: String): SignedIn {
    val server = serverAddress(typed)
    val login = CloudServer.login(server, password, code, deviceCookie(server))
    val cookie = login.cookie
    syncCookie(server, cookie)
    // the server keeps its device cookie 400 days
    login.device?.let { syncCookie(server, it, 400L * 86_400) }
    val homes = CloudServer.homes(server, cookie) ?: throw DisplayError(R.string.setup_login_again)
    if (homes.isEmpty()) throw DisplayError(R.string.setup_no_homes)
    return SignedIn(server, cookie, homes)
}

/** This phone becomes a camera of the chosen home. */
fun joinHome(ctx: Context, server: String, cookie: String, home: Home) =
    CloudServer.join(server, cookie, home.id, ctx.cameraId())

/** This phone becomes a camera of the home whose code it scanned. */
fun pairWithCode(ctx: Context, qr: PairQr): PairResult {
    val cameraId = ctx.cameraId()
    return CloudServer.pair(qr.server, qr.token, cameraId)
}
