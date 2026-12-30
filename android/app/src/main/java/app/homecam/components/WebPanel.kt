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
import androidx.core.net.toUri
import androidx.core.view.isVisible
import app.homecam.adapters.web.PageEvents
import app.homecam.adapters.web.WebBridge
import app.homecam.adapters.web.showOurPages

/**
 * Authenticated embedded WebView for the Watch and Account tabs: shares `hc_session` cookies,
 * intercepts `/camera` links to jump to the native Camera tab, and bridges downloads.
 */
class WebPanel(
    ctx: Activity,
    ui: Ui,
    private val onOpenCamera: (homeId: String?) -> Unit,
    private val onRouteChanged: (path: String) -> Unit,
    private val onLocalWatch: () -> Unit = {},
    private val isCloud: () -> Boolean = { false }
) {
    private val main = Handler(Looper.getMainLooper())
    private var allowedHost = ""
    private var currentUrl = ""
    private var clearNextHistory = false
    private var failed = false

    private val progressBar = ui.warmProgress().apply { visibility = View.GONE }
    private val problem = WebProblem(ctx, ui, { reload() }, onLocalWatch, { onOpenCamera(null) })
    private val events = object : PageEvents {
        override val allowedHost get() = this@WebPanel.allowedHost

        override fun loading(percent: Int) {
            progressBar.isVisible = percent in 1..99
        }

        override fun loaded(path: String?) {
            progressBar.isVisible = false
            if (!failed) problem.cover(webView, false)
            if (clearNextHistory) {
                clearNextHistory = false
                webView.clearHistory()
            }
            if (!path.isNullOrEmpty()) main.post { onRouteChanged(path) }
        }

        override fun notLoaded(why: CharSequence?) {
            failed = true
            progressBar.isVisible = false
            problem.notLoaded(why, showLocalEscape = isCloud())
            problem.cover(webView, true)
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

    fun leaveFull(): Boolean = fullVideo.leave()

    /** Load [url] unless already showing that path on the same origin (unless [force] is set). */
    fun open(url: String, force: Boolean = false, resetHistory: Boolean = false) {
        val target = url.toUri()
        allowedHost = target.host?.lowercase() ?: ""
        if (problem.tooOld()) {
            problem.cover(webView, true)
            return run { progressBar.isVisible = false }
        }
        val cur = webView.url?.toUri()
        val same = !failed && cur != null && cur.host.equals(target.host, true) && cur.path == target.path
        if (!force && same) return
        if (failed) problem.setBusy(true) else problem.cover(webView, false)
        failed = false
        clearNextHistory = resetHistory
        currentUrl = url
        progressBar.isVisible = true
        webView.loadUrl(url)
    }

    private fun reload() {
        failed = false
        problem.setBusy(true)
        progressBar.isVisible = true
        if (webView.url.isNullOrEmpty() && currentUrl.isNotEmpty()) webView.loadUrl(currentUrl) else webView.reload()
    }

    fun goBack(): Boolean = webView.canGoBack().also { if (it) webView.goBack() }

    fun onPause() = webView.onPause()

    fun onResume() = webView.onResume()

    fun destroy() {
        leaveFull()
        webView.destroy()
    }
}
