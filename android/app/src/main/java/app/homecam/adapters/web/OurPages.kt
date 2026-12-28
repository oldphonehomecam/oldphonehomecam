/* Android's web view, set up for the web app's pages. */
package app.homecam.adapters.web

import android.annotation.SuppressLint
import android.app.Activity
import android.content.Intent
import android.view.View
import android.webkit.CookieManager
import android.webkit.WebChromeClient
import android.webkit.WebResourceError
import android.webkit.WebResourceRequest
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.core.net.toUri

@SuppressLint("SetJavaScriptEnabled")
fun WebView.showOurPages(ctx: Activity, events: PageEvents, bridge: WebBridge) {
    settings.apply {
        javaScriptEnabled = true
        domStorageEnabled = true
        databaseEnabled = true
        mediaPlaybackRequiresUserGesture = false
        cacheMode = WebSettings.LOAD_DEFAULT
        mixedContentMode = WebSettings.MIXED_CONTENT_NEVER_ALLOW
        useWideViewPort = true
        loadWithOverviewMode = true
    }
    val cm = CookieManager.getInstance()
    cm.setAcceptCookie(true)
    cm.setAcceptThirdPartyCookies(this, false)
    addJavascriptInterface(bridge, "AndroidHomecam")
    webChromeClient = PageChrome(events)
    webViewClient = PageClient(ctx, events)
}

private class PageChrome(private val events: PageEvents) : WebChromeClient() {
    override fun onProgressChanged(view: WebView?, newProgress: Int) = events.loading(newProgress)

    // without these two, a web view turns its videos' full screen button off
    override fun onShowCustomView(video: View, closed: CustomViewCallback) = events.showFull(video, closed)

    override fun onHideCustomView() {
        events.leaveFull()
    }
}

private class PageClient(private val ctx: Activity, private val events: PageEvents) : WebViewClient() {
    override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
        val uri = request.url ?: return false
        val host = uri.host?.lowercase() ?: ""
        if (host == events.allowedHost && uri.path == "/camera") {
            events.openCamera(uri.getQueryParameter("home_id"))
            return true
        }
        if (host == events.allowedHost || host.endsWith(".oldphonehomecam.com")) {
            return false
        }
        // External link (e.g. Stripe billing or docs): open in system browser
        runCatching { ctx.startActivity(Intent(Intent.ACTION_VIEW, uri)) }
        return true
    }

    override fun onPageFinished(view: WebView?, url: String?) {
        CookieManager.getInstance().flush()
        events.loaded(url?.let { runCatching { it.toUri().path }.getOrNull() })
    }

    override fun onReceivedError(view: WebView?, request: WebResourceRequest?, error: WebResourceError?) {
        if (request?.isForMainFrame == true) events.notLoaded(error?.description)
    }
}
