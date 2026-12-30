/* A lightweight wrapping row for room-name chips that grows cleanly at large font scales. */
package app.homecam.components

import android.annotation.SuppressLint
import android.content.Context
import android.util.TypedValue
import android.view.Gravity
import android.view.ViewGroup
import android.widget.TextView
import androidx.core.view.isGone

/** Created programmatically only; never inflated from XML. */
@SuppressLint("ViewConstructor")
class ChipWrap(ctx: Context, private val hGap: Int, private val vGap: Int) : ViewGroup(ctx) {
    override fun onMeasure(wSpec: Int, hSpec: Int) {
        val maxW = MeasureSpec.getSize(wSpec) - paddingLeft - paddingRight
        var x = 0
        var y = 0
        var rowH = 0
        for (i in 0 until childCount) {
            val child = getChildAt(i)
            if (child.isGone) continue
            measureChild(child, MeasureSpec.makeMeasureSpec(maxW, MeasureSpec.AT_MOST), hSpec)
            val cw = child.measuredWidth
            val ch = child.measuredHeight
            if (x > 0 && x + cw > maxW) {
                x = 0
                y += rowH + vGap
                rowH = 0
            }
            x += cw + hGap
            if (ch > rowH) rowH = ch
        }
        val totalH = y + rowH + paddingTop + paddingBottom
        setMeasuredDimension(resolveSize(MeasureSpec.getSize(wSpec), wSpec), resolveSize(totalH, hSpec))
    }

    override fun onLayout(changed: Boolean, l: Int, t: Int, r: Int, b: Int) {
        val maxW = r - l - paddingLeft - paddingRight
        var x = 0
        var y = 0
        var rowH = 0
        for (i in 0 until childCount) {
            val child = getChildAt(i)
            if (child.isGone) continue
            val cw = child.measuredWidth
            val ch = child.measuredHeight
            if (x > 0 && x + cw > maxW) {
                x = 0
                y += rowH + vGap
                rowH = 0
            }
            val left = paddingLeft + x
            val top = paddingTop + y
            child.layout(left, top, left + cw, top + ch)
            x += cw + hGap
            if (ch > rowH) rowH = ch
        }
    }
}

/** Builds a wrapping row of 1-tap room chips and returns the container + chip views. */
fun Ui.roomChips(labelIds: List<Int>, onPick: (String) -> Unit): Pair<ChipWrap, List<TextView>> {
    val chips = labelIds.map { id ->
        val label = ctx.getString(id)
        TextView(ctx).apply {
            text = label
            setTextSize(TypedValue.COMPLEX_UNIT_SP, 14f)
            gravity = Gravity.CENTER
            minHeight = dp(44)
            setPadding(dp(14), dp(10), dp(14), dp(10))
            isClickable = true
            isFocusable = true
            styleChip(this, selected = false)
            setOnClickListener { onPick(label) }
        }
    }
    val wrap = ChipWrap(ctx, dp(8), dp(8)).apply { chips.forEach(::addView) }
    return wrap to chips
}

fun Ui.styleChip(chip: TextView, selected: Boolean) {
    chip.isSelected = selected
    chip.typeface = semi
    if (selected) {
        chip.setTextColor(onHere)
        chip.background = ripple(round(here, 10, 2, if (dark) here else ink), radius = 10)
    } else {
        chip.setTextColor(ink)
        chip.background = ripple(round(bg, 10, 2, edge), radius = 10)
    }
}
