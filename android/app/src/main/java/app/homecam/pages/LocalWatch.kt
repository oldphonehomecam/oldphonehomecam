/* The Watch tab without an account: scrollable warm card, HTTPS probe, and immediate manual IP fallback. */
package app.homecam.pages

import android.view.View
import android.widget.ImageView
import android.widget.LinearLayout
import androidx.core.view.isVisible
import app.homecam.R
import app.homecam.components.HomeChoices
import app.homecam.components.Kind
import app.homecam.components.WebPanel
import app.homecam.components.button
import app.homecam.components.guideButton
import app.homecam.components.h2
import app.homecam.components.iconRow
import app.homecam.components.quiet
import app.homecam.components.scrollCard
import app.homecam.components.warmProgress
import app.homecam.models.Found

/** [toCloud]: the person has an account and wants to watch with it. */
class LocalWatch(private val screen: Screen, private val web: WebPanel, toCloud: () -> Unit) {
    private val ctx = screen.activity
    private val ui = screen.ui
    private val look = screen.look
    private val icon = ImageView(ctx).apply { importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO }
    private val title = ui.h2(ctx.getString(R.string.watch_searching))
    private val line = ui.quiet(ctx.getString(R.string.watch_check_wifi), 14f).apply { fontFeatureSettings = "tnum" }
    private val progress = ui.warmProgress()
    private val choices = HomeChoices(ui) { look.choose(it) }
    private val primary = ui.button(ctx.getString(R.string.try_again), Kind.Primary) { retry() }
    private val switchHome = ui.button(ctx.getString(R.string.watch_switch_home), Kind.Quiet) { look.pickAnother() }
    private val manual = LocalWatchManual(screen)
    private val guide = ui.guideButton()
    private var lastKey = ""
    val view: View = ui.scrollCard(
        ui.panel(padding = 20).apply {
            val cloud = ui.button(ctx.getString(R.string.setup_cloud_account), Kind.Quiet) { toCloud() }
            addView(ui.iconRow(icon, 24, title, center = true))
            addView(line, ui.gap(top = 8))
            addView(progress, LinearLayout.LayoutParams(-1, ui.dp(4)).apply { topMargin = ui.dp(12) })
            addView(choices.view, ui.gap(top = 12))
            addView(primary, ui.gap(top = 16))
            addView(switchHome.apply { visibility = View.GONE }, ui.narrow(top = 6))
            addView(manual.view, ui.gap(top = 6))
            addView(guide, ui.narrow(top = 4))
            addView(ui.divider(), LinearLayout.LayoutParams(-1, ui.dp(1)).apply { topMargin = ui.dp(14) })
            addView(cloud, ui.narrow(top = 6))
        }
    )

    fun back(): Boolean = when {
        !view.isVisible -> false
        manual.close() -> true
        look.chosen != null && look.homes.size > 1 -> true.also { look.pickAnother() }
        else -> false
    }

    fun refresh(force: Boolean = false) {
        val f = look.found
        val secure = f?.let { look.secureUrl(it) }
        view.isVisible = secure == null
        web.view.isVisible = secure != null
        if (secure != null) return web.open("${secure.trimEnd('/')}/watch", force = force)
        showCard(f, f != null && look.isProbing(f))
    }

    private fun showCard(f: Found?, probing: Boolean) {
        val many = look.homes.size > 1
        val ready = f != null && !probing
        val missing = f == null && !many && look.looked
        progress.isVisible = probing || (f == null && !many && !look.looked)
        guide.isVisible = missing
        manual.show(f == null)
        switchHome.isVisible = ready && many
        choices.show(if (f == null && many) look.homes else emptyList())
        primary.isVisible = ready || missing
        val key = "$probing:$many:$missing:${f?.url}:${f?.name}"
        if (key == lastKey) return
        lastKey = key
        bindCard(f, probing, many, missing, ready)
    }

    private fun bindCard(f: Found?, probing: Boolean, many: Boolean, missing: Boolean, ready: Boolean) {
        val (draw, heading, sub) = watchCardContent(ui, f, probing, many, missing)
        icon.setImageDrawable(draw)
        title.text = heading
        line.text = sub
        if (ready && f != null) {
            primary.text = ctx.getString(R.string.watch_open_in_browser)
            primary.setOnClickListener { openWatchBrowser(ctx, f.url) }
        } else if (missing) {
            primary.text = ctx.getString(R.string.try_again)
            primary.setOnClickListener { retry() }
        }
    }

    private fun retry() = look.also { it.forget() }.again { refresh() }
}
