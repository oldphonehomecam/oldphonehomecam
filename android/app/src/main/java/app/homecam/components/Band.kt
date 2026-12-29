/* What the camera does now, to read from across the room (docs/design/10-redesign.md §7, §11). */
package app.homecam.components

import android.annotation.SuppressLint
import android.graphics.Color
import android.graphics.Typeface
import android.text.TextPaint
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.widget.ImageView
import android.widget.LinearLayout
import androidx.core.graphics.toColorInt
import androidx.core.view.isVisible
import kotlin.math.abs

/**
 * Full-width camera state band: yellow with the camera's eye while on (dark surface at night so
 * it doesn't light up a dark room), filled live red while recording, and outlined in danger with
 * a crossed circle when it can't record.
 */
@SuppressLint("ViewConstructor")
class Band(private val ui: Ui) : LinearLayout(ui.ctx) {
    enum class Look { On, Recording, Off }

    private val sign = ImageView(ui.ctx).apply { importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_NO }
    private val word = ui.text("", bold = true).apply {
        maxLines = 1
        letterSpacing = -0.03f
        includeFontPadding = false
    }
    private val mark = ImageView(ui.ctx).apply { importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_NO }
    private val line = ui.text("", 18f)
    private val measurePaint = TextPaint()
    private var shown: List<Any>? = null

    init {
        orientation = VERTICAL
        gravity = Gravity.CENTER_VERTICAL
        setPadding(ui.dp(16), ui.dp(18), ui.dp(16), ui.dp(18))
        accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
        addView(sign, LayoutParams(ui.dp(52), ui.dp(52)))
        addView(word, ui.gap(top = 8))
        addView(
            LinearLayout(ui.ctx).apply {
                orientation = HORIZONTAL
                gravity = Gravity.CENTER_VERTICAL
                addView(mark, LayoutParams(ui.dp(22), ui.dp(22)).apply { marginEnd = ui.dp(8) })
                addView(line, LayoutParams(0, LayoutParams.WRAP_CONTENT, 1f))
            },
            ui.gap(top = 4)
        )
    }

    /** [inTheWay]: [second] is something to do or know, so it gets the warning triangle. */
    fun show(look: Look, big: String, second: String, inTheWay: Boolean = false) {
        val now = listOf<Any>(look, big, second, inTheWay)
        if (now == shown) return
        shown = now
        val night = ui.dark && look == Look.On
        applyVisuals(look, night)
        word.text = big
        line.text = second
        val wordsColor = when {
            look == Look.On && !night -> ui.onHere
            look == Look.Recording -> Color.WHITE
            else -> ui.ink
        }
        line.setTextColor(wordsColor)
        line.typeface = if (inTheWay) Typeface.DEFAULT_BOLD else Typeface.DEFAULT
        mark.isVisible = inTheWay
        if (inTheWay) mark.setImageDrawable(todoDrawable(if (night) ui.bad else wordsColor, ui.dp(22)))
        requestLayout()
    }

    private fun applyVisuals(look: Look, night: Boolean) {
        val nightBg = "#0b0a09".toColorInt()
        val fill = if (night) nightBg else ui.here
        val lit = when (look) {
            Look.On -> if (night) ui.here else ui.onHere
            Look.Recording -> Color.WHITE
            Look.Off -> ui.danger
        }
        background = when (look) {
            Look.On -> ui.round(fill, 12)
            Look.Recording -> ui.round(ui.rec, 12)
            Look.Off -> ui.round(ui.bg, 12, 4, ui.danger)
        }
        val iconSize = ui.dp(52)
        sign.setImageDrawable(
            when (look) {
                Look.On -> eyeDrawable(lit, fill, false, iconSize)
                Look.Recording -> eyeDrawable(Color.WHITE, ui.live, true, iconSize)
                Look.Off -> offlineDrawable(lit, iconSize)
            }
        )
        word.setTextColor(lit)
    }

    /** Scales the big word to fit the width so it reads from across the room. */
    override fun onMeasure(w: Int, h: Int) {
        val room = MeasureSpec.getSize(w) - paddingLeft - paddingRight
        measurePaint.set(word.paint)
        measurePaint.textSize = 100f
        val one = measurePaint.measureText(word.text.toString())
        if (one > 0f && room > 0) {
            val size = minOf(room * 96f / one, ui.dp(52) * ui.scale.coerceIn(1f, 1.4f))
            if (abs(word.textSize - size) > 0.5f) word.setTextSize(TypedValue.COMPLEX_UNIT_PX, size)
        }
        super.onMeasure(w, h)
    }
}
