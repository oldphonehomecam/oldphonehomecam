/* A list of discovered homes on this Wi-Fi (with IP subtitle) or cloud homes to pick from. */
package app.homecam.components

import android.view.Gravity
import android.view.View
import android.widget.ImageView
import android.widget.LinearLayout
import androidx.core.view.isVisible
import app.homecam.models.Found

/** Extracts the host/IP from a LAN URL (e.g. `http://192.168.1.20:8766` -> `192.168.1.20`). */
fun hostIp(url: String): String =
    url.removePrefix("http://").removePrefix("https://").substringBefore(':').substringBefore('/')

/** Renders a warm bordered card per home when [homes] is non-empty, skipping unchanged rebuilds. */
class HomeChoices(private val ui: Ui, private val pick: (Found) -> Unit) {
    private var key = ""
    val view = ui.column().apply { visibility = View.GONE }

    fun show(homes: List<Found>) {
        view.isVisible = homes.isNotEmpty()
        if (homes.isEmpty()) return
        val next = homes.joinToString("|") { "${it.homeId}:${it.name}:${it.url}" }
        if (next == key) return
        key = next
        view.removeAllViews()
        for (h in homes) {
            view.addView(ui.choiceCard(h.name, hostIp(h.url).ifBlank { null }) { pick(h) }, ui.gap(top = 8))
        }
    }
}

/** A 2-line warm bordered choice row with optional tabular subtitle and right chevron. */
fun Ui.choiceCard(title: String, subtitle: String? = null, click: () -> Unit): LinearLayout {
    val labels = column().apply {
        addView(text(title, bold = true))
        if (!subtitle.isNullOrBlank()) {
            addView(quiet(subtitle, 14f).apply { fontFeatureSettings = "tnum" }, gap(top = 2))
        }
    }
    val chevron = ImageView(ctx).apply {
        importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        setImageDrawable(chevronDrawable(muted, dp(18)))
    }
    return LinearLayout(ctx).apply {
        orientation = LinearLayout.HORIZONTAL
        gravity = Gravity.CENTER_VERTICAL
        minimumHeight = dp(56)
        background = ripple(round(bg, 10, 2, edge), radius = 10)
        setPadding(dp(16), dp(10), dp(14), dp(10))
        isClickable = true
        isFocusable = true
        addView(labels, LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f))
        addView(chevron, LinearLayout.LayoutParams(dp(18), dp(18)).apply { marginStart = dp(8) })
        setOnClickListener { click() }
    }
}
