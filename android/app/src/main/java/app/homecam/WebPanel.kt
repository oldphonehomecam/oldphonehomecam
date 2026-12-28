package app.homecam

import android.Manifest
import android.annotation.SuppressLint
import android.app.Activity
import android.content.ClipData
import android.content.ContentValues
import android.content.Intent
import android.content.pm.ActivityInfo
import android.content.pm.PackageManager
import android.content.res.Resources
import android.graphics.Color
import android.media.MediaScannerConnection
import android.net.Uri
import android.os.Build
import android.os.Environment
import android.os.Handler
import android.os.Looper
import android.provider.MediaStore
import android.util.Base64
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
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
import androidx.appcompat.app.AppCompatDelegate
import androidx.core.content.FileProvider
import androidx.core.os.LocaleListCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import androidx.webkit.WebViewCompat
import java.io.File

/**
 * Authenticated embedded WebView for the Watch and Account tabs: shares `hc_session` cookies
 * via Android [CookieManager], intercepts `/camera` links to jump to the native screen-off
 * Camera tab, and bridges `blob:` / JSON downloads directly into [MediaStore.Downloads].
 */
@SuppressLint("SetJavaScriptEnabled")
class WebPanel(
    private val ctx: Activity,
    private val ui: Ui,
    private val onOpenCamera: (homeId: String?) -> Unit,
    private val onRouteChanged: (path: String) -> Unit = {}
) {
    private val main = Handler(Looper.getMainLooper())
    private var allowedHost: String = ""
    private var currentUrl: String = ""

    /** The video shown over the whole screen, how to tell the page it closed, and how the screen turned before. */
    private class Full(val box: View, val closed: WebChromeClient.CustomViewCallback, val turned: Int)

    private var full: Full? = null

    private val progressBar = ProgressBar(ctx, null, android.R.attr.progressBarStyleHorizontal).apply {
        isIndeterminate = true
        visibility = View.GONE
    }

    private val errorTitle = ui.h2(ctx.getString(R.string.web_load_failed))
    private val errorAction = ui.button(ctx.getString(R.string.try_again), Ui.Kind.Primary) { reload() }
    private val errorLine = ui.muted(ctx.getString(R.string.web_server_unreachable), 14f)
    private val errorBox = ui.column().apply {
        setBackgroundColor(ui.bg)
        gravity = Gravity.CENTER
        setPadding(ui.dp(24), ui.dp(24), ui.dp(24), ui.dp(24))
        visibility = View.GONE
        addView(errorTitle.apply { gravity = Gravity.CENTER })
        addView(errorLine.apply { gravity = Gravity.CENTER }, ui.gap(top = 8))
        addView(errorAction, ui.gap(top = 16, w = LinearLayout.LayoutParams.WRAP_CONTENT))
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

            // without these two, a web view turns its videos' full screen button off
            override fun onShowCustomView(video: View, closed: CustomViewCallback) = showFull(video, closed)

            override fun onHideCustomView() {
                leaveFull()
            }
        }
        webViewClient = object : WebViewClient() {
            override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
                val uri = request.url ?: return false
                val host = uri.host?.lowercase() ?: ""
                if (host == allowedHost && uri.path == "/camera") {
                    onOpenCamera(uri.getQueryParameter("home_id"))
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
                    errorLine.text = error?.description?.takeIf { it.isNotBlank() } ?: ctx.getString(R.string.web_server_unreachable)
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

    /** The phone's web view is too old for the pages: say so, and where to update it. */
    private fun tooOld(): Boolean {
        val v = WebViewCompat.getCurrentWebViewPackage(ctx)
        val major = v?.versionName?.substringBefore('.')?.toIntOrNull() ?: return false
        if (major >= OLDEST_WEB_VIEW) return false
        errorTitle.text = ctx.getString(R.string.web_update_title)
        errorLine.text = ctx.getString(R.string.web_update_help, major)
        errorAction.text = ctx.getString(R.string.web_update_action)
        errorAction.setOnClickListener {
            runCatching {
                ctx.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse("https://play.google.com/store/apps/details?id=${v.packageName}")))
            }
        }
        progressBar.visibility = View.GONE
        errorBox.visibility = View.VISIBLE
        return true
    }

    /** Load [url] unless the WebView is already displaying that exact path on the same origin. */
    fun open(url: String, force: Boolean = false) {
        val target = Uri.parse(url)
        allowedHost = target.host?.lowercase() ?: ""
        if (tooOld()) return
        errorBox.visibility = View.GONE
        val cur = webView.url?.let { Uri.parse(it) }
        val samePage = !force && cur != null && cur.host?.equals(target.host, ignoreCase = true) == true && cur.path == target.path
        if (samePage) return
        currentUrl = url
        progressBar.visibility = View.VISIBLE
        webView.loadUrl(url)
    }

    /** Share a cookie obtained by native [Join.login] with the WebView; kept [maxAgeS] when given. */
    fun syncCookie(serverOrigin: String, cookiePair: String, maxAgeS: Long? = null) {
        val cm = CookieManager.getInstance()
        val secure = if (serverOrigin.startsWith("https://")) "; Secure" else ""
        val age = maxAgeS?.let { "; Max-Age=$it" } ?: ""
        cm.setCookie(serverOrigin, "$cookiePair; Path=/; SameSite=Strict$secure$age")
        cm.flush()
    }

    /** This phone's device cookie for the server, from an earlier login here or in the WebView. */
    fun deviceCookie(serverOrigin: String): String? =
        CookieManager.getInstance().getCookie(serverOrigin)?.let { Join.cookieNamed(it.split(';'), "hc_device") }

    fun reload() {
        errorBox.visibility = View.GONE
        if (webView.url.isNullOrEmpty() && currentUrl.isNotEmpty()) {
            webView.loadUrl(currentUrl)
        } else {
            webView.reload()
        }
    }

    /** A page's video over everything, without the system's bars, on the phone's side. */
    private fun showFull(video: View, closed: WebChromeClient.CustomViewCallback) {
        if (full != null) return closed.onCustomViewHidden()
        val box = FrameLayout(ctx).apply {
            setBackgroundColor(Color.BLACK)
            keepScreenOn = true
            addView(video, FrameLayout.LayoutParams(-1, -1, Gravity.CENTER))
        }
        full = Full(box, closed, ctx.requestedOrientation)
        (ctx.window.decorView as ViewGroup).addView(box, ViewGroup.LayoutParams(-1, -1))
        ctx.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE
        WindowCompat.getInsetsController(ctx.window, box).apply {
            systemBarsBehavior = WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
            hide(WindowInsetsCompat.Type.systemBars())
        }
    }

    /** Back to the page. False: nothing was on full screen. */
    fun leaveFull(): Boolean {
        val f = full ?: return false
        full = null
        (ctx.window.decorView as ViewGroup).removeView(f.box)
        ctx.requestedOrientation = f.turned
        WindowCompat.getInsetsController(ctx.window, webView).show(WindowInsetsCompat.Type.systemBars())
        f.closed.onCustomViewHidden()
        return true
    }

    fun canGoBack(): Boolean = webView.canGoBack()

    fun goBack() {
        webView.goBack()
    }

    fun onPause() {
        webView.onPause()
    }

    fun onResume() {
        webView.onResume()
    }

    fun destroy() {
        leaveFull()
        webView.destroy()
    }

    private inner class DownloadBridge {
        @JavascriptInterface
        fun saveBase64(filename: String, mime: String, b64: String) {
            val bytes = runCatching { Base64.decode(b64, Base64.DEFAULT) }.getOrNull() ?: return
            saveToDownloads(filename, mime, bytes)
        }

        /** The system's share sheet: the web view has none of its own. */
        @JavascriptInterface
        fun shareBase64(filename: String, mime: String, b64: String, title: String) {
            val bytes = runCatching { Base64.decode(b64, Base64.DEFAULT) }.getOrNull() ?: return
            share(filename, mime, bytes, title)
        }

        @JavascriptInterface
        fun saveText(filename: String, mime: String, content: String) {
            saveToDownloads(filename, mime, content.toByteArray(Charsets.UTF_8))
        }

        @JavascriptInterface
        fun onRouteChanged(path: String) {
            main.post { this@WebPanel.onRouteChanged(path) }
        }

        /** The app's saved per-app language tags (empty when following the phone). */
        @JavascriptInterface
        fun appLanguage(): String = AppCompatDelegate.getApplicationLocales().toLanguageTags()

        /** The phone's system language tags, unaffected by the per-app locale. */
        @JavascriptInterface
        fun systemLanguage(): String = Resources.getSystem().configuration.locales.toLanguageTags()

        /** Switch the app's per-app locale (empty string = Automatic / follow the phone). */
        @JavascriptInterface
        fun setLanguage(code: String): Boolean {
            val tag = code.trim()
            val target = if (tag.isEmpty()) LocaleListCompat.getEmptyLocaleList() else LocaleListCompat.forLanguageTags(tag)
            main.post {
                AppCompatDelegate.setApplicationLocales(target)
                // If the effective locale didn't change (e.g. Automatic <-> phone's own language),
                // Android skips activity recreation, so reload the WebView to reflect the saved choice.
                main.post {
                    if (!ctx.isFinishing && !ctx.isDestroyed) reload()
                }
            }
            return true
        }
    }

    private fun safeName(filename: String) = filename.replace(Regex("[^A-Za-z0-9._-]"), "_").trimStart('.')
        .ifBlank { ctx.getString(R.string.web_default_download_filename) }

    private fun share(filename: String, mime: String, bytes: ByteArray, title: String) {
        val ok = runCatching {
            val dir = File(ctx.cacheDir, "shared")
            // the last one shared has been read by now
            dir.deleteRecursively()
            dir.mkdirs()
            val file = File(dir, safeName(filename)).apply { writeBytes(bytes) }
            val uri = FileProvider.getUriForFile(ctx, "${ctx.packageName}.files", file)
            val send = Intent(Intent.ACTION_SEND).apply {
                type = mime.ifBlank { "application/octet-stream" }
                putExtra(Intent.EXTRA_STREAM, uri)
                putExtra(Intent.EXTRA_SUBJECT, title)
                clipData = ClipData.newRawUri(title, uri)
                addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            }
            main.post { ctx.startActivity(Intent.createChooser(send, title).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)) }
        }.isSuccess
        if (!ok) main.post { Toast.makeText(ctx, ctx.getString(R.string.web_share_failed), Toast.LENGTH_SHORT).show() }
    }

    /** Before Android 10, saving where other apps see it needs the person's yes. False: asked now. */
    private fun maySave(): Boolean {
        val write = Manifest.permission.WRITE_EXTERNAL_STORAGE
        if (Build.VERSION.SDK_INT >= 29 || ctx.checkSelfPermission(write) == PackageManager.PERMISSION_GRANTED) return true
        main.post {
            ctx.requestPermissions(arrayOf(write), SAVE)
            Toast.makeText(ctx, ctx.getString(R.string.web_allow_saving), Toast.LENGTH_LONG).show()
        }
        return false
    }

    @Suppress("DEPRECATION") // the only way before Android 10
    private fun saveAsFile(name: String, bytes: ByteArray): Boolean {
        val dir = Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_DOWNLOADS).apply { mkdirs() }
        val dot = name.lastIndexOf('.').takeIf { it > 0 } ?: name.length
        // never over another file
        val file =
            generateSequence(0) { it + 1 }.map {
                File(
                    dir,
                    if (it ==
                        0
                    ) {
                        name
                    } else {
                        "${name.take(dot)}-$it${name.drop(dot)}"
                    }
                )
            }.first { !it.exists() }
        file.writeBytes(bytes)
        // and the gallery finds it
        MediaScannerConnection.scanFile(ctx, arrayOf(file.path), null, null)
        return true
    }

    private fun saveToDownloads(filename: String, mime: String, bytes: ByteArray) {
        val safeName = safeName(filename)
        if (!maySave()) return
        val ok = runCatching {
            if (Build.VERSION.SDK_INT < 29) return@runCatching saveAsFile(safeName, bytes)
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
            Toast.makeText(
                ctx,
                if (ok) ctx.getString(R.string.web_video_saved, safeName) else ctx.getString(R.string.web_video_not_saved, safeName),
                Toast.LENGTH_SHORT
            ).show()
        }
    }

    private companion object {
        /** the request for the permission to save */
        const val SAVE = 5

        /** what the pages need (WebAssembly, colours): Chrome 111, of 2023 */
        const val OLDEST_WEB_VIEW = 111
    }
}
