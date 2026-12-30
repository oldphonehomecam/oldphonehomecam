/* The badges on the picture and the dots that say it's live or on. */
package app.homecam.components

import android.graphics.Color
import android.graphics.drawable.GradientDrawable
import android.view.View

/** A badge on the picture (SYSTEM §7), with the live dot when [dot]. */
fun Ui.badge(dot: Boolean = false) = text("", 14f, Color.WHITE, bold = true).apply {
    background = round(scrim, 6)
    setPadding(dp(8), dp(2), dp(8), dp(2))
    if (dot) {
        compoundDrawablePadding = dp(6)
        setCompoundDrawablesRelativeWithIntrinsicBounds(liveDot(), null, null, null)
    }
}

fun Ui.dotDrawable(color: Int) = GradientDrawable().apply {
    shape = GradientDrawable.OVAL
    setColor(color)
    setSize(dp(8), dp(8))
}

fun Ui.liveDot() = dotDrawable(live)

fun Ui.dot(color: Int) = View(ctx).apply {
    background = GradientDrawable().apply {
        shape = GradientDrawable.OVAL
        setColor(color)
    }
}
