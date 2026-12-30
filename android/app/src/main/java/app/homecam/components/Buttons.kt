/* The buttons, by how much they ask for attention. */
package app.homecam.components

import android.annotation.SuppressLint
import android.content.Context
import android.content.Intent
import android.graphics.Color
import android.graphics.Paint
import android.text.TextUtils
import android.util.TypedValue
import android.view.Gravity
import android.widget.Button
import androidx.core.net.toUri
import app.homecam.R
import app.homecam.config.GUIDE

/** Button that dims uniformly (alpha = 0.45f) when disabled instead of fading only its label. */
@SuppressLint("AppCompatCustomView")
private class WarmButton(ctx: Context) : Button(ctx) {
    override fun setEnabled(enabled: Boolean) {
        super.setEnabled(enabled)
        alpha = if (enabled) 1f else 0.45f
    }
}

fun Ui.button(label: String, kind: Kind = Kind.Secondary, click: () -> Unit): Button = WarmButton(ctx).apply {
    text = label
    isAllCaps = false
    stateListAnimator = null
    typeface = semi
    maxLines = 2
    ellipsize = TextUtils.TruncateAt.END
    restyle(this, kind)
    setOnClickListener { click() }
}

/** Applies the visual style of [kind] to an existing button (e.g. promoting/demoting an action). */
fun Ui.restyle(button: Button, kind: Kind) {
    val size = if (kind == Kind.Danger) 17f else 16f
    button.setTextSize(TypedValue.COMPLEX_UNIT_SP, size)
    val h = when (kind) {
        Kind.Primary -> dp(52)
        Kind.Danger -> dp(56)
        Kind.OnPicture -> dp(44)
        Kind.Secondary, Kind.Quiet -> dp(48)
    }
    button.minHeight = h
    button.minimumHeight = h
    button.minWidth = if (kind == Kind.Quiet) dp(48) else 0
    button.minimumWidth = if (kind == Kind.Quiet) dp(48) else 0
    when (kind) {
        Kind.Primary -> {
            button.setTextColor(onInk)
            button.background = ripple(round(ink, 10), radius = 10, onInk = true)
            button.setPadding(dp(16), dp(12), dp(16), dp(12))
            button.gravity = Gravity.CENTER
            button.paintFlags = button.paintFlags and Paint.UNDERLINE_TEXT_FLAG.inv()
        }

        Kind.Secondary -> {
            button.setTextColor(ink)
            button.background = ripple(round(bg, 10, 2, edge), radius = 10)
            button.setPadding(dp(16), dp(12), dp(16), dp(12))
            button.gravity = Gravity.CENTER
            button.paintFlags = button.paintFlags and Paint.UNDERLINE_TEXT_FLAG.inv()
        }

        Kind.Danger -> {
            button.setTextColor(danger)
            button.background = ripple(round(bg, 10, 3, danger), radius = 10)
            button.setPadding(dp(16), dp(12), dp(16), dp(12))
            button.gravity = Gravity.CENTER
            button.paintFlags = button.paintFlags and Paint.UNDERLINE_TEXT_FLAG.inv()
        }

        Kind.Quiet -> {
            button.setTextColor(ink)
            button.background = ripple(null, radius = 10)
            button.setPadding(dp(12), dp(12), dp(12), dp(12))
            button.gravity = Gravity.START or Gravity.CENTER_VERTICAL
            button.paintFlags = button.paintFlags or Paint.UNDERLINE_TEXT_FLAG
        }

        Kind.OnPicture -> {
            button.setTextColor(Color.WHITE)
            button.background =
                ripple(round(scrim, 6, 1, Color.argb(178, 255, 255, 255)), radius = 6, onInk = true)
            button.setPadding(dp(12), dp(8), dp(12), dp(8))
            button.gravity = Gravity.CENTER
            button.paintFlags = button.paintFlags and Paint.UNDERLINE_TEXT_FLAG.inv()
        }
    }
}

enum class Kind { Primary, Secondary, Danger, Quiet, OnPicture }

/** How to set up the free home computer, in the browser. */
fun Ui.guideButton() = button(ctx.getString(R.string.setup_home_computer), Kind.Quiet) {
    runCatching { ctx.startActivity(Intent(Intent.ACTION_VIEW, GUIDE.toUri())) }
}
