package app.homecam

import android.annotation.SuppressLint
import android.content.ContentValues
import android.content.Context
import android.content.Intent
import android.graphics.Color
import android.net.Uri
import android.os.Environment
import android.os.Handler
import android.os.Looper
import android.provider.MediaStore
import android.util.Base64
import android.view.Gravity
import android.view.View
import android.webkit.CookieManager
import android.webkit.JavascriptInterface
import android.webkit.WebChromeClient
import android.webkit.WebResourceError
import android.webkit.WebResourceRequest
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.ProgressBar
import android.widget.Toast

/**
 * Authenticated embedded WebView for the Watch and Account tabs: shares `hc_session` cookies
 * via Android [CookieManager], intercepts `/camera` links to jump to the native screen-off
 * Camera tab, and bridges `blob:` / JSON downloads directly into [MediaStore.Downloads].
 */
@SuppressLint("SetJavaScriptEnabled", "SetTextI18n")
class WebPanel(
    private val ctx: Context,
    private val ui: Ui,
    private val onOpenCamera: (site: String?) -> Unit,
    private val onRouteChanged: (path: String) -> Unit = {},
) {
    private val main = Handler(Looper.getMainLooper())
    private var allowedHost: String = ""
    private var currentUrl: String = ""

    private val progressBar = ProgressBar(ctx, null, android.R.attr.progressBarStyleHorizontal).apply {
        isIndeterminate = true
        visibility = View.GONE
    }

    private val errorLine = ui.muted("Couldn't reach the server.", 14f)
    private val errorBox = ui.column().apply {
        setBackgroundColor(ui.bg)
        gravity = Gravity.CENTER
        setPadding(ui.dp(24), ui.dp(24), ui.dp(24), ui.dp(24))
        visibility = View.GONE
        addView(ui.h2("Can't load page").apply { gravity = Gravity.CENTER })
        addView(errorLine.apply { gravity = Gravity.CENTER }, ui.gap(top = 8))
        addView(ui.button("Try again", Ui.Kind.Primary) { reload() }, ui.gap(top = 16, w = LinearLayout.LayoutParams.WRAP_CONTENT))
    }

    val webView: WebView = WebView(ctx).apply {
        setBackgroundColor(ui.bg)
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
        addJavascriptInterface(DownloadBridge(), "AndroidHomecam")
        webChromeClient = object : WebChromeClient() {
            override fun onProgressChanged(view: WebView?, newProgress: Int) {
                progressBar.visibility = if (newProgress in 1..99) View.VISIBLE else View.GONE
            }
        }
        webViewClient = object : WebViewClient() {
            override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
                val uri = request.url ?: return false
                val host = uri.host?.lowercase() ?: ""
                if (host == allowedHost && uri.path == "/camera") {
                    onOpenCamera(uri.getQueryParameter("site"))
                    return true
                }
                if (host == allowedHost || host.endsWith(".oldphonehomecam.com")) {
                    return false
                }
                // External link (e.g. Stripe billing or docs): open in system browser
                runCatching { ctx.startActivity(Intent(Intent.ACTION_VIEW, uri)) }
                return true
            }

            override fun onPageFinished(view: WebView?, url: String?) {
                progressBar.visibility = View.GONE
                CookieManager.getInstance().flush()
                val path = url?.let { runCatching { Uri.parse(it).path }.getOrNull() }
                if (!path.isNullOrEmpty()) {
                    main.post { onRouteChanged(path) }
                }
            }

            override fun onReceivedError(view: WebView?, request: WebResourceRequest?, error: WebResourceError?) {
                if (request?.isForMainFrame == true) {
                    progressBar.visibility = View.GONE
                    errorLine.text = error?.description?.toString()?.ifBlank { "Couldn't reach the server." } ?: "Couldn't reach the server."
                    errorBox.visibility = View.VISIBLE
                }
            }
        }
    }

    val view: FrameLayout = FrameLayout(ctx).apply {
        setBackgroundColor(ui.bg)
        addView(webView, FrameLayout.LayoutParams(-1, -1))
        addView(errorBox, FrameLayout.LayoutParams(-1, -1))
        addView(progressBar, FrameLayout.LayoutParams(-1, ui.dp(3), Gravity.TOP))
    }

    /** Load [url] unless the WebView is already displaying that exact path on the same origin. */
    fun open(url: String, force: Boolean = false) {
        val target = Uri.parse(url)
        allowedHost = target.host?.lowercase() ?: ""
        errorBox.visibility = View.GONE
        val cur = webView.url?.let { Uri.parse(it) }
        val samePage = !force && cur != null && cur.host?.equals(target.host, ignoreCase = true) == true && cur.path == target.path
        if (samePage) return
        currentUrl = url
        progressBar.visibility = View.VISIBLE
        webView.loadUrl(url)
    }

    /** Share a session cookie obtained by native [Join.login] with the WebView. */
    fun syncCookie(serverOrigin: String, cookiePair: String) {
        val cm = CookieManager.getInstance()
        val secure = if (serverOrigin.startsWith("https://")) "; Secure" else ""
        cm.setCookie(serverOrigin, "$cookiePair; Path=/; SameSite=Strict$secure")
        cm.flush()
    }

    fun reload() {
        errorBox.visibility = View.GONE
        if (webView.url.isNullOrEmpty() && currentUrl.isNotEmpty()) {
            webView.loadUrl(currentUrl)
        } else {
            webView.reload()
        }
    }

    fun canGoBack(): Boolean = webView.canGoBack()
    fun goBack() { webView.goBack() }
    fun onPause() { webView.onPause() }
    fun onResume() { webView.onResume() }
    fun destroy() { webView.destroy() }

    private inner class DownloadBridge {
        @JavascriptInterface
        fun saveBase64(filename: String, mime: String, b64: String) {
            val bytes = runCatching { Base64.decode(b64, Base64.DEFAULT) }.getOrNull() ?: return
            saveToDownloads(filename, mime, bytes)
        }

        @JavascriptInterface
        fun saveText(filename: String, mime: String, content: String) {
            saveToDownloads(filename, mime, content.toByteArray(Charsets.UTF_8))
        }

        @JavascriptInterface
        fun onRouteChanged(path: String) {
            main.post { this@WebPanel.onRouteChanged(path) }
        }
    }

    private fun saveToDownloads(filename: String, mime: String, bytes: ByteArray) {
        val safeName = filename.replace(Regex("[^A-Za-z0-9._-]"), "_").ifBlank { "homecam-download" }
        val ok = runCatching {
            val values = ContentValues().apply {
                put(MediaStore.Downloads.DISPLAY_NAME, safeName)
                put(MediaStore.Downloads.MIME_TYPE, mime.ifBlank { "application/octet-stream" })
                put(MediaStore.Downloads.RELATIVE_PATH, Environment.DIRECTORY_DOWNLOADS)
                put(MediaStore.Downloads.IS_PENDING, 1)
            }
            val resolver = ctx.contentResolver
            val uri = resolver.insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, values) ?: return@runCatching false
            resolver.openOutputStream(uri)?.use { it.write(bytes) } ?: return@runCatching false
            values.clear()
            values.put(MediaStore.Downloads.IS_PENDING, 0)
            resolver.update(uri, values, null, null)
            true
        }.getOrDefault(false)
        main.post {
            Toast.makeText(ctx, if (ok) "Saved $safeName to Downloads" else "Couldn't save $safeName", Toast.LENGTH_SHORT).show()
        }
    }
}
