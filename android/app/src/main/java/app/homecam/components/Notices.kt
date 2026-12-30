/* Clean notice cards with leading semantic icon, status headers, scroll card, and warm progress bar. */
package app.homecam.components

import android.content.res.ColorStateList
import android.graphics.Color
import android.view.Gravity
import android.view.View
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ProgressBar
import android.widget.ScrollView
import app.homecam.models.Notice
import app.homecam.models.Tone

/** A flat rounded notice card matching the web design system (12 dp radius, 20 dp semantic icon). */
fun Ui.notice(n: Notice, action: View? = null) = LinearLayout(ctx).apply {
    orientation = LinearLayout.HORIZONTAL
    gravity = Gravity.TOP
    val iconSize = dp(20)
    val (bgDraw, iconDraw, titleColor) = when (n.tone) {
        Tone.Info -> Triple(round(surface, 12, 1, line), ringDrawable(ink, iconSize), ink)
        Tone.Warn -> Triple(round(badBg, 12), todoDrawable(bad, iconSize), bad)
        Tone.Danger -> Triple(round(badBg, 12, 2, danger), offlineDrawable(danger, iconSize), danger)
    }
    background = bgDraw
    setPadding(dp(16), dp(14), dp(16), dp(14))
    val mark = ImageView(ctx).apply {
        importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        setImageDrawable(iconDraw)
    }
    val iconLp = LinearLayout.LayoutParams(iconSize, iconSize).apply {
        topMargin = dp(2)
        marginEnd = dp(12)
    }
    addView(mark, iconLp)
    val body = column().apply {
        addView(text(n.title, color = titleColor, bold = true))
        if (n.line.isNotEmpty()) addView(text(n.line, 14f), gap(top = 4))
        action?.let { addView(it, gap(top = 10)) }
    }
    addView(body, LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f))
    if (n.tone == Tone.Danger) accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
}

/** An indeterminate horizontal bar tinted in warm yellow (--here). */
fun Ui.warmProgress() = ProgressBar(ctx, null, android.R.attr.progressBarStyleHorizontal).apply {
    isIndeterminate = true
    indeterminateTintList = ColorStateList.valueOf(here)
    progressBackgroundTintList = ColorStateList.valueOf(Color.TRANSPARENT)
}

/** Horizontal row with leading decorative icon, expanding main view, and optional trailing action. */
fun Ui.iconRow(icon: ImageView, sizeDp: Int, body: View, end: View? = null, center: Boolean = false) =
    LinearLayout(ctx).apply {
        orientation = LinearLayout.HORIZONTAL
        gravity = if (center) Gravity.CENTER_VERTICAL else Gravity.TOP
        val sz = dp(sizeDp)
        val lp = LinearLayout.LayoutParams(sz, sz).apply {
            if (!center) topMargin = dp(2)
            marginEnd = dp(10)
        }
        addView(icon, lp)
        addView(body, LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f))
        end?.let { addView(it) }
    }

/** Wraps a standalone warm card in a full-viewport ScrollView so landscape and 2x fonts never overflow. */
fun Ui.scrollCard(card: View): View = ScrollView(ctx).apply {
    isFillViewport = true
    setBackgroundColor(bg)
    visibility = View.GONE
    addView(
        column().apply {
            gravity = Gravity.CENTER
            setPadding(dp(16), dp(20), dp(16), dp(20))
            addView(card, LinearLayout.LayoutParams(-1, -2))
        }
    )
}
