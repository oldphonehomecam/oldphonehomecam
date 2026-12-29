/* The design system's colours, sizes and spaces, for the parts the screen is built from. */
package app.homecam.components

import android.content.Context
import android.content.res.Configuration
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.os.Build
import android.util.TypedValue
import android.view.Gravity
import android.view.ViewGroup
import android.widget.LinearLayout
import androidx.core.graphics.toColorInt

/** The design system's tokens (docs/design/SYSTEM.md §1-§4). The few parts this app is built from are
 *  functions on it, in the files next to this one: the screen has no XML layouts. */
class Ui(val ctx: Context) {
    val dark =
        ctx.resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK == Configuration.UI_MODE_NIGHT_YES

    private fun c(light: String, dark: String) = (if (this.dark) dark else light).toColorInt()

    val bg = c("#ffffff", "#121418")
    val surface = c("#f5f6f8", "#1b1e24")
    val ink = c("#1b1f24", "#e7e9ec")
    val muted = c("#58616c", "#a2aab4")
    val border = c("#d6dbe1", "#323842")
    val borderStrong = c("#7d8794", "#78828f")
    val accent = c("#1d5fb4", "#7cb0ff")
    val onAccent = c("#ffffff", "#0b1526")
    val warn = c("#8f5200", "#f2b452")
    val warnDot = c("#d08200", "#e9a43a")
    val warnBg = c("#fff3dc", "#2e2312")
    val danger = c("#b3261e", "#ff8b82")
    val dangerBg = c("#fdecea", "#33191a")
    val here = c("#ffc91f", "#f5cd62")
    val onHere = "#171613".toColorInt()
    val rec = c("#c21d15", "#a01a14")
    val bad = c("#a13f00", "#ff9d57")
    val scrim = Color.argb(166, 0, 0, 0)
    val live = "#e3241b".toColorInt()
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

    /** A column on a panel of its own. */
    fun panel(padding: Int) = column().apply {
        background = round(surface, 14)
        setPadding(dp(padding), dp(padding), dp(padding), dp(padding))
    }
}
