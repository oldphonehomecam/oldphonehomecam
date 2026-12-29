/* What stands in the place of a web page that can't be shown, and why. */
package app.homecam.components

import android.content.Context
import android.content.Intent
import android.view.Gravity
import android.view.View
import androidx.core.net.toUri
import androidx.core.view.isVisible
import androidx.webkit.WebViewCompat
import app.homecam.R

/** what the pages need (WebAssembly, colours): Chrome 111, of 2023 */
private const val OLDEST_WEB_VIEW = 111

internal class WebProblem(private val ctx: Context, ui: Ui, reload: () -> Unit) {
    private val title = ui.h2(ctx.getString(R.string.web_load_failed))
    private val action = ui.button(ctx.getString(R.string.try_again), Kind.Primary) { reload() }
    private val line = ui.quiet(ctx.getString(R.string.web_server_unreachable), 14f)
    val view = ui.column().apply {
        setBackgroundColor(ui.bg)
        gravity = Gravity.CENTER
        setPadding(ui.dp(24), ui.dp(24), ui.dp(24), ui.dp(24))
        visibility = View.GONE
        addView(title.apply { gravity = Gravity.CENTER })
        addView(line.apply { gravity = Gravity.CENTER }, ui.gap(top = 8))
        addView(action, ui.narrow(top = 16))
    }

    fun hide() {
        view.isVisible = false
    }

    /** The page didn't load: always show a plain sentence instead of raw WebView codes. */
    fun notLoaded(@Suppress("UNUSED_PARAMETER") why: CharSequence?) {
        line.text = ctx.getString(R.string.web_server_unreachable)
        view.isVisible = true
    }

    /** The phone's web view is too old for the pages: say so, and where to update it. */
    fun tooOld(): Boolean {
        val v = WebViewCompat.getCurrentWebViewPackage(ctx)
        val major = v?.versionName?.substringBefore('.')?.toIntOrNull() ?: return false
        if (major >= OLDEST_WEB_VIEW) return false
        title.text = ctx.getString(R.string.web_update_title)
        line.text = ctx.getString(R.string.web_update_help, major)
        action.text = ctx.getString(R.string.web_update_action)
        action.setOnClickListener {
            runCatching {
                ctx.startActivity(
                    Intent(Intent.ACTION_VIEW, "https://play.google.com/store/apps/details?id=${v.packageName}".toUri())
                )
            }
        }
        view.isVisible = true
        return true
    }
}
