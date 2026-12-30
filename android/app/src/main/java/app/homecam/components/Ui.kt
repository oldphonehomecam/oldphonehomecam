/* The design system's colours, sizes and spaces, matching web/styles/01-tokens.css. */
package app.homecam.components

import android.content.Context
import android.content.res.ColorStateList
import android.content.res.Configuration
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.Drawable
import android.graphics.drawable.GradientDrawable
import android.graphics.drawable.RippleDrawable
import android.os.Build
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.LinearLayout
import androidx.core.graphics.toColorInt

/** The warm paper / ink / yellow design tokens (web/styles/01-tokens.css & docs/design/SYSTEM.md). */
class Ui(val ctx: Context) {
    val dark =
        ctx.resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK == Configuration.UI_MODE_NIGHT_YES

    private fun c(light: String, dark: String) = (if (this.dark) dark else light).toColorInt()

    val bg = c("#ffffff", "#131210")
    val surface = c("#f4f3f0", "#211f1c")
    val surface2 = c("#e6e4df", "#302d29")
    val ink = c("#171613", "#f1eee6")
    val onInk = c("#ffffff", "#131210")
    val muted = c("#57544c", "#b3aea2")
    val line = c("#dcd9d2", "#35322d")
    val edge = c("#7a766c", "#8a8478")
    val here = c("#ffc91f", "#f5cd62")
    val onHere = "#171613".toColorInt()
    val nightBand = c("#ffc91f", "#0b0a09")
    val live = "#e3241b".toColorInt()
    val rec = c("#c21d15", "#a01a14")
    val bad = c("#a13f00", "#ff9d57")
    val badBg = c("#fdeee2", "#2c2119")
    val danger = c("#b3261e", "#ff8b82")
    val ok = c("#1b6b38", "#74cf92")
    val scrim = "#b812110e".toColorInt()
    val shade = "#db12110e".toColorInt()
    val rippleColor = c("#1f171613", "#29f1eee6")
    val rippleOnInk = c("#33ffffff", "#33171613")
    val scale = ctx.resources.configuration.fontScale

    internal val semi: Typeface = if (Build.VERSION.SDK_INT >= 28) {
        Typeface.create(Typeface.DEFAULT, 600, false)
    } else {
        Typeface.create("sans-serif-medium", Typeface.NORMAL)
    }

    fun dp(v: Number) =
        TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_DIP, v.toFloat(), ctx.resources.displayMetrics).toInt()

    fun round(fill: Int, radius: Int, stroke: Int = 0, strokeColor: Int = 0) = GradientDrawable().apply {
        setColor(fill)
        cornerRadius = dp(radius).toFloat()
        if (stroke > 0) setStroke(dp(stroke), strokeColor)
    }

    fun ripple(content: Drawable?, radius: Int = 10, onInk: Boolean = false): Drawable = RippleDrawable(
        ColorStateList.valueOf(if (onInk) rippleOnInk else rippleColor),
        content,
        round(Color.WHITE, radius)
    )

    fun divider() = View(ctx).apply { setBackgroundColor(line) }

    fun gap(top: Int = 0, bottom: Int = 0, w: Int = ViewGroup.LayoutParams.MATCH_PARENT) =
        LinearLayout.LayoutParams(w, ViewGroup.LayoutParams.WRAP_CONTENT).apply {
            topMargin = dp(top)
            bottomMargin = dp(bottom)
        }

    /** A space above, and only as wide as it needs. */
    fun narrow(top: Int) = gap(top = top, w = ViewGroup.LayoutParams.WRAP_CONTENT)

    fun column() = LinearLayout(ctx).apply {
        orientation = LinearLayout.VERTICAL
        gravity = Gravity.TOP
    }

    /** A column on a warm surface card with a hairline border. */
    fun panel(padding: Int) = column().apply {
        background = round(surface, 12, 1, line)
        setPadding(dp(padding), dp(padding), dp(padding), dp(padding))
    }
}

enum class FieldKind { Text, Uri, Password, Number }
