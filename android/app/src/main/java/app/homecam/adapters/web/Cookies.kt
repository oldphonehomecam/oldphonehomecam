/* The logins that the app and its web pages share, in the web view's cookies. */
package app.homecam.adapters.web

import android.webkit.CookieManager
import app.homecam.adapters.http.cookieNamed

/** Share a cookie obtained by the app's own login with the WebView; kept [maxAgeS] when given. */
fun syncCookie(serverOrigin: String, cookiePair: String, maxAgeS: Long? = null) {
    val cm = CookieManager.getInstance()
    val secure = if (serverOrigin.startsWith("https://")) "; Secure" else ""
    val age = maxAgeS?.let { "; Max-Age=$it" } ?: ""
    cm.setCookie(serverOrigin, "$cookiePair; Path=/; SameSite=Strict$secure$age")
    cm.flush()
}

/** This phone's device cookie for the server, from an earlier login here or in the WebView. */
fun deviceCookie(serverOrigin: String): String? =
    CookieManager.getInstance().getCookie(serverOrigin)?.let { cookieNamed(it.split(';'), "hc_device") }

/** This phone's cloud login cookie for the server, from a login in the WebView or the app. */
fun loginCookie(serverOrigin: String): String? =
    CookieManager.getInstance().getCookie(serverOrigin)?.let { cookieNamed(it.split(';'), "hc_session") }
