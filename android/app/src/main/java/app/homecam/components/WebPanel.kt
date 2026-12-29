/* The web app's pages inside the app. */
package app.homecam.components

import android.app.Activity
import android.os.Handler
import android.os.Looper
import android.view.Gravity
import android.view.View
import android.webkit.WebChromeClient
import android.webkit.WebView
import android.widget.FrameLayout
import android.widget.ProgressBar
import androidx.core.net.toUri
import androidx.core.view.isVisible
import app.homecam.adapters.web.PageEvents
import app.homecam.adapters.web.WebBridge
import app.homecam.adapters.web.showOurPages

/**
 * Authenticated embedded WebView for the Watch and Account tabs: shares `hc_session` cookies
 * via Android's CookieManager, intercepts `/camera` links to jump to the native screen-off
 * Camera tab, and bridges `blob:` / JSON downloads directly into the phone's Downloads.
 */
class WebPanel(
    ctx: Activity,
    ui: Ui,
    private val onOpenCamera: (homeId: String?) -> Unit,
    private val onRouteChanged: (path: String) -> Unit
) {
    private val main = Handler(Looper.getMainLooper())
    private var allowedHost: String = ""
    private var currentUrl: String = ""
    private var clearNextHistory: Boolean = false

    private val progressBar = ProgressBar(ctx, null, android.R.attr.progressBarStyleHorizontal).apply {
        isIndeterminate = true
        visibility = View.GONE
    }
    private val problem = WebProblem(ctx, ui) { reload() }
    private val events = object : PageEvents {
        override val allowedHost get() = this@WebPanel.allowedHost

        override fun loading(percent: Int) {
            progressBar.isVisible = percent in 1..99
        }

        override fun loaded(path: String?) {
            progressBar.isVisible = false
            if (clearNextHistory) {
                clearNextHistory = false
                webView.clearHistory()
            }
            if (!path.isNullOrEmpty()) main.post { onRouteChanged(path) }
        }

        override fun notLoaded(why: CharSequence?) {
            progressBar.isVisible = false
            problem.notLoaded(why)
        }

        override fun openCamera(homeId: String?) = onOpenCamera(homeId)

        override fun showFull(video: View, closed: WebChromeClient.CustomViewCallback) = fullVideo.show(video, closed)

        override fun leaveFull() = fullVideo.leave()
    }
    private val webView: WebView = WebView(ctx).apply {
        setBackgroundColor(ui.bg)
        showOurPages(ctx, events, WebBridge(ctx, main, { onRouteChanged(it) }, { reload() }))
    }
    private val fullVideo: FullVideo = FullVideo(ctx) { webView }

    val view: FrameLayout = FrameLayout(ctx).apply {
        setBackgroundColor(ui.bg)
        addView(webView, FrameLayout.LayoutParams(-1, -1))
        addView(problem.view, FrameLayout.LayoutParams(-1, -1))
        addView(progressBar, FrameLayout.LayoutParams(-1, ui.dp(3), Gravity.TOP))
    }

    /** Back to the page. False: nothing was on full screen. */
    fun leaveFull(): Boolean = fullVideo.leave()

    /** Load [url] unless already showing that path on the same origin (unless [force] is set). */
    fun open(url: String, force: Boolean = false, resetHistory: Boolean = false) {
        val target = url.toUri()
        allowedHost = target.host?.lowercase() ?: ""
        if (problem.tooOld()) {
            progressBar.isVisible = false
            return
        }
        problem.hide()
        val cur = webView.url?.toUri()
        val samePage = cur != null &&
            cur.host?.equals(target.host, ignoreCase = true) == true &&
            cur.path == target.path
        if (!force && samePage) return
        clearNextHistory = resetHistory
        currentUrl = url
        progressBar.isVisible = true
        webView.loadUrl(url)
    }

    private fun reload() {
        problem.hide()
        if (webView.url.isNullOrEmpty() && currentUrl.isNotEmpty()) webView.loadUrl(currentUrl) else webView.reload()
    }

    /** Back to the page before; false when there is none. */
    fun goBack(): Boolean = webView.canGoBack().also { if (it) webView.goBack() }

    fun onPause() = webView.onPause()

    fun onResume() = webView.onResume()

    fun destroy() {
        leaveFull()
        webView.destroy()
    }
}
