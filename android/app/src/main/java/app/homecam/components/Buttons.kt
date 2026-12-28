/* The buttons, by how much they ask for attention. */
package app.homecam.components

import android.content.Intent
import android.content.res.ColorStateList
import android.graphics.Color
import android.util.TypedValue
import android.view.Gravity
import android.widget.Button
import androidx.core.net.toUri
import app.homecam.R
import app.homecam.config.GUIDE

fun Ui.button(label: String, kind: Kind = Kind.Secondary, click: () -> Unit) = Button(ctx).apply {
    text = label
    isAllCaps = false
    stateListAnimator = null
    typeface = semi
    setTextSize(TypedValue.COMPLEX_UNIT_SP, 16f)
    minHeight = dp(48)
    minimumHeight = dp(48)
    setPadding(dp(16), 0, dp(16), 0)
    val (fill, fg, edge) = when (kind) {
        Kind.Primary -> Triple(accent, onAccent, 0)
        Kind.Secondary -> Triple(Color.TRANSPARENT, ink, borderStrong)
        Kind.Danger -> Triple(Color.TRANSPARENT, danger, danger)
        Kind.Quiet -> Triple(Color.TRANSPARENT, accent, 0)
        Kind.OnPicture -> Triple(Color.TRANSPARENT, Color.WHITE, Color.argb(178, 255, 255, 255))
    }
    background = round(fill, 6, if (edge != 0) 1 else 0, edge)
    if (kind == Kind.Quiet) {
        setPadding(0, 0, 0, 0)
        gravity = Gravity.START or Gravity.CENTER_VERTICAL
    }
    setTextColor(
        ColorStateList(
            arrayOf(intArrayOf(-android.R.attr.state_enabled), intArrayOf()),
            intArrayOf(Color.argb(128, Color.red(fg), Color.green(fg), Color.blue(fg)), fg)
        )
    )
    setOnClickListener { click() }
}

enum class Kind { Primary, Secondary, Danger, Quiet, OnPicture }

/** How to set up the free home computer, in the browser. */
fun Ui.guideButton() = button(ctx.getString(R.string.setup_home_computer), Kind.Quiet) {
    runCatching { ctx.startActivity(Intent(Intent.ACTION_VIEW, GUIDE.toUri())) }
}
