/* What the web app's pages can ask of the phone: the JavaScript object `AndroidHomecam`. */
package app.homecam.adapters.web

import android.app.Activity
import android.content.res.Resources
import android.os.Handler
import android.util.Base64
import android.webkit.JavascriptInterface
import androidx.appcompat.app.AppCompatDelegate
import androidx.core.os.LocaleListCompat

/** The pages call it on a thread of the web view's; what touches the screen goes to [main]. */
class WebBridge(
    private val ctx: Activity,
    private val main: Handler,
    private val routeChanged: (path: String) -> Unit,
    private val reload: () -> Unit
) {
    @JavascriptInterface
    fun saveBase64(filename: String, mime: String, b64: String) {
        val bytes = runCatching { Base64.decode(b64, Base64.DEFAULT) }.getOrNull() ?: return
        saveToDownloads(ctx, main, filename, mime, bytes)
    }

    /** The system's share sheet: the web view has none of its own. */
    @JavascriptInterface
    fun shareBase64(filename: String, mime: String, b64: String, title: String) {
        val bytes = runCatching { Base64.decode(b64, Base64.DEFAULT) }.getOrNull() ?: return
        shareFile(ctx, main, SharedFile(filename, mime, bytes, title))
    }

    @JavascriptInterface
    fun saveText(filename: String, mime: String, content: String) {
        saveToDownloads(ctx, main, filename, mime, content.toByteArray(Charsets.UTF_8))
    }

    @JavascriptInterface
    fun onRouteChanged(path: String) {
        main.post { routeChanged(path) }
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
