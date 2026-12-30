/* One tab button inside BottomBar: active yellow pill, icon, optional live red dot, auto-sized label. */
package app.homecam.components

import android.graphics.Typeface
import android.graphics.drawable.Drawable
import android.text.TextUtils
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.TextView
import androidx.core.widget.TextViewCompat

internal class BottomTab(
    private val ui: Ui,
    labelRes: Int,
    badge: View?,
    private val draw: (Int) -> Drawable,
    click: () -> Unit
) {
    private val ctx = ui.ctx
    private val icon = ImageView(ctx).apply { importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO }
    private val pill = FrameLayout(ctx).apply {
        addView(icon, FrameLayout.LayoutParams(ui.dp(20), ui.dp(20), Gravity.CENTER))
        badge?.let {
            val lp = FrameLayout.LayoutParams(ui.dp(10), ui.dp(10), Gravity.TOP or Gravity.END).apply {
                topMargin = ui.dp(2)
                marginEnd = ui.dp(8)
            }
            addView(it, lp)
        }
    }
    private val label = TextView(ctx).apply {
        text = ctx.getString(labelRes)
        maxLines = 1
        ellipsize = TextUtils.TruncateAt.END
        gravity = Gravity.CENTER
        includeFontPadding = false
        setTextSize(TypedValue.COMPLEX_UNIT_SP, 12f)
        TextViewCompat.setAutoSizeTextTypeUniformWithConfiguration(this, 9, 12, 1, TypedValue.COMPLEX_UNIT_SP)
    }
    val view = LinearLayout(ctx).apply {
        orientation = LinearLayout.VERTICAL
        gravity = Gravity.CENTER
        minimumHeight = ui.dp(60)
        setPadding(ui.dp(4), ui.dp(6), ui.dp(4), ui.dp(6))
        background = ui.ripple(null, radius = 10)
        isClickable = true
        isFocusable = true
        addView(pill, LinearLayout.LayoutParams(ui.dp(48), ui.dp(28)))
        addView(label, ui.gap(top = 3))
        setOnClickListener { click() }
    }

    fun setActive(active: Boolean) {
        view.isSelected = active
        pill.background = if (active) ui.round(ui.here, 14) else null
        icon.setImageDrawable(draw(if (active) ui.onHere else ui.muted))
        label.setTextColor(if (active) ui.ink else ui.muted)
        label.typeface = if (active) ui.semi else Typeface.DEFAULT
    }
}
