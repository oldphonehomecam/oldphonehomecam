/* The Watch tab without an account: the home on this Wi-Fi, in the app or in the browser. */
package app.homecam.pages

import android.content.Intent
import android.view.Gravity
import android.view.View
import android.widget.LinearLayout
import androidx.core.net.toUri
import androidx.core.view.isVisible
import app.homecam.R
import app.homecam.components.HomeChoices
import app.homecam.components.Kind
import app.homecam.components.WebPanel
import app.homecam.components.button
import app.homecam.components.guideButton
import app.homecam.components.h2
import app.homecam.components.quiet
import app.homecam.models.Found

/** [toCloud]: the person has an account and wants to watch with it. */
class LocalWatch(private val screen: Screen, private val web: WebPanel, toCloud: () -> Unit) {
    private val ctx = screen.activity
    private val ui = screen.ui
    private val look = screen.look
    private val title = ui.h2(ctx.getString(R.string.watch_searching)).apply { gravity = Gravity.CENTER }
    private val line = ui.quiet(ctx.getString(R.string.watch_check_wifi), 14f).apply { gravity = Gravity.CENTER }
    private val choices = HomeChoices(ui) { look.choose(it) }
    private val primary = ui.button(ctx.getString(R.string.try_again), Kind.Primary) { retryLook() }
    private val switchHome = ui.button(ctx.getString(R.string.watch_switch_home), Kind.Quiet) { look.pickAnother() }
        .apply { visibility = View.GONE }
    private val guide = ui.guideButton()
    private val card = ui.panel(padding = 20).apply {
        addView(title)
        addView(line, ui.gap(top = 8))
        addView(choices.view, ui.gap(top = 12))
        addView(primary, ui.gap(top = 16))
        addView(switchHome, ui.narrow(top = 8))
        addView(guide, ui.narrow(top = 12))
        addView(ui.button(ctx.getString(R.string.setup_cloud_account), Kind.Quiet) { toCloud() }, ui.narrow(top = 4))
    }
    val view: LinearLayout = ui.column().apply {
        setBackgroundColor(ui.bg)
        gravity = Gravity.CENTER
        setPadding(ui.dp(20), ui.dp(20), ui.dp(20), ui.dp(20))
        visibility = View.GONE
        addView(card)
    }

    fun refresh(force: Boolean = false) {
        val f = look.found
        val secure = f?.let { look.secureUrl(it) }
        if (secure != null) {
            view.isVisible = false
            web.view.isVisible = true
            web.open("${secure.trimEnd('/')}/watch", force = force)
            return
        }
        showCard(f)
    }

    private fun showCard(f: Found?) {
        web.view.isVisible = false
        view.isVisible = true
        val many = look.homes.size > 1
        val picking = f == null && many
        guide.isVisible = f == null && !many
        switchHome.isVisible = f != null && many
        choices.show(if (picking) look.homes else emptyList())
        primary.isVisible = !picking
        when {
            f != null -> showFound(f)

            many -> {
                title.text = ctx.getString(R.string.setup_which_home)
                line.text = ctx.getString(R.string.watch_check_wifi)
            }

            look.looked -> showRetry(R.string.watch_home_missing) { look.again { refresh() } }

            else -> showRetry(R.string.watch_searching) { look.restart().also { refresh() } }
        }
    }

    private fun retryLook() {
        look.forget()
        look.again { refresh() }
    }

    private fun showFound(f: Found) {
        title.text = ctx.getString(R.string.watch_home_title, f.name)
        line.text = ctx.getString(R.string.watch_local_address, f.url)
        primary.text = ctx.getString(R.string.watch_open_in_browser)
        primary.setOnClickListener {
            runCatching { ctx.startActivity(Intent(Intent.ACTION_VIEW, "${f.url.trimEnd('/')}/watch".toUri())) }
        }
    }

    private fun showRetry(heading: Int, retry: () -> Unit) {
        title.text = ctx.getString(heading)
        line.text = ctx.getString(R.string.watch_check_wifi)
        primary.text = ctx.getString(R.string.try_again)
        primary.setOnClickListener { retry() }
    }
}
