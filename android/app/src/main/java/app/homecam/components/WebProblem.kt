/* Calm warm card shown in place of a web page that couldn't load, with a clear way out. */
package app.homecam.components

import android.content.Context
import android.content.Intent
import android.view.View
import android.widget.ImageView
import android.widget.LinearLayout
import androidx.core.net.toUri
import androidx.core.view.isVisible
import androidx.webkit.WebViewCompat
import app.homecam.R

/** what the pages need (WebAssembly, colours): Chrome 111, of 2023 */
private const val OLDEST_WEB_VIEW = 111

internal class WebProblem(
    private val ctx: Context,
    private val ui: Ui,
    private val reload: () -> Unit,
    private val onLocalWatch: () -> Unit,
    private val onGoCamera: () -> Unit
) {
    private val mark = ImageView(ctx).apply {
        importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        setImageDrawable(offlineDrawable(ui.bad, ui.dp(28)))
    }
    private val title = ui.h2(ctx.getString(R.string.web_load_failed))
    private val line = ui.quiet(ctx.getString(R.string.web_server_unreachable), 14f)
    private val action = ui.button(ctx.getString(R.string.try_again), Kind.Primary) { reload() }
    private val escape = ui.button(ctx.getString(R.string.web_watch_local_instead), Kind.Quiet) { onLocalWatch() }
        .apply { visibility = View.GONE }
    private val card = ui.panel(padding = 20).apply {
        addView(mark, LinearLayout.LayoutParams(ui.dp(28), ui.dp(28)))
        addView(title, ui.gap(top = 12))
        addView(line, ui.gap(top = 8))
        addView(action, ui.gap(top = 16))
        addView(escape, ui.narrow(top = 8))
    }
    val view: View = ui.scrollCard(card)
    val visible: Boolean get() = view.isVisible

    fun hide() {
        setBusy(false)
        view.isVisible = false
    }

    /** Keeps the warm fallback card over the failed WebView while retrying so Chromium errors never flash. */
    fun setBusy(busy: Boolean) {
        action.isEnabled = !busy
        if (busy) action.text = ctx.getString(R.string.camera_connecting)
    }

    /** Hides [target] from vision and TalkBack while the fallback card covers it. */
    fun cover(target: View, covered: Boolean) {
        if (!covered) hide()
        target.visibility = if (covered) View.INVISIBLE else View.VISIBLE
        target.importantForAccessibility =
            if (covered) View.IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS else View.IMPORTANT_FOR_ACCESSIBILITY_AUTO
    }

    /** The page didn't load: always show plain copy and offer local Wi-Fi escape when in Cloud mode. */
    fun notLoaded(@Suppress("UNUSED_PARAMETER") why: CharSequence?, showLocalEscape: Boolean) {
        setBusy(false)
        mark.setImageDrawable(offlineDrawable(ui.bad, ui.dp(28)))
        title.text = ctx.getString(R.string.web_load_failed)
        line.text = ctx.getString(R.string.web_server_unreachable)
        action.text = ctx.getString(R.string.try_again)
        action.setOnClickListener { reload() }
        escape.text = ctx.getString(R.string.web_watch_local_instead)
        escape.setOnClickListener { onLocalWatch() }
        escape.isVisible = showLocalEscape
        view.isVisible = true
    }

    /** The phone's web view is too old for the pages: say so, and where to update it. */
    fun tooOld(): Boolean {
        val v = WebViewCompat.getCurrentWebViewPackage(ctx)
        val major = v?.versionName?.substringBefore('.')?.toIntOrNull() ?: return false
        if (major >= OLDEST_WEB_VIEW) return false
        mark.setImageDrawable(todoDrawable(ui.bad, ui.dp(28)))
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
        escape.text = ctx.getString(R.string.web_go_to_camera)
        escape.setOnClickListener { onGoCamera() }
        escape.isVisible = true
        view.isVisible = true
        return true
    }
}
