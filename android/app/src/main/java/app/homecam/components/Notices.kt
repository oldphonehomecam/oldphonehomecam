/* The notices: something the person should know, sometimes with a button. */
package app.homecam.components

import android.graphics.drawable.LayerDrawable
import android.view.View
import android.widget.LinearLayout
import app.homecam.models.Notice
import app.homecam.models.Tone

/** A notice (SYSTEM §16): a panel with a 4 dp edge in its tone, a title and a line. */
fun Ui.notice(n: Notice, action: View? = null) = LinearLayout(ctx).apply {
    orientation = LinearLayout.VERTICAL
    val (fill, edge) = when (n.tone) {
        Tone.Info -> surface to accent
        Tone.Warn -> warnBg to warnDot
        Tone.Danger -> dangerBg to danger
    }
    background = LayerDrawable(arrayOf(round(edge, 14), round(fill, 14))).apply { setLayerInset(1, dp(4), 0, 0, 0) }
    setPadding(dp(16), dp(12), dp(16), dp(12))
    addView(text(n.title, bold = true))
    if (n.line.isNotEmpty()) addView(text(n.line, 14f), gap(top = 2))
    action?.let { addView(it, gap(top = 8)) }
    if (n.tone == Tone.Danger) accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
}
