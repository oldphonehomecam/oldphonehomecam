/* The kinds of text: plain, headings, quiet, vector-anchored errors, and side-by-side password toggle. */
package app.homecam.components

import android.graphics.Typeface
import android.text.InputType
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.TextView
import androidx.core.view.ViewCompat
import androidx.core.view.isVisible
import app.homecam.R

fun Ui.text(s: CharSequence = "", size: Float = 16f, color: Int = ink, bold: Boolean = false) = TextView(ctx).apply {
    this.text = s
    setTextSize(TypedValue.COMPLEX_UNIT_SP, size)
    setTextColor(color)
    if (bold) typeface = semi
    setLineSpacing(0f, 1.25f)
}

fun Ui.h1(s: String) = text(s, 24f, bold = true).apply {
    isFocusable = true
    ViewCompat.setAccessibilityHeading(this, true)
}

fun Ui.h2(s: String) = text(s, 18f, bold = true).apply { ViewCompat.setAccessibilityHeading(this, true) }

fun Ui.quiet(s: String = "", size: Float = 16f) = text(s, size, muted)

fun Ui.error() = text("", 14f, danger).apply {
    visibility = View.GONE
    accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_ASSERTIVE
    gravity = Gravity.CENTER_VERTICAL
    compoundDrawablePadding = dp(6)
    setCompoundDrawablesRelativeWithIntrinsicBounds(todoDrawable(danger, dp(16)), null, null, null)
}

/** Shows this error; null: there is none. */
fun TextView.showError(text: String?) {
    this.text = text ?: ""
    isVisible = text != null
}

/** Places [edit] and its Show/Hide toggle side-by-side inside one warm bordered box so text never overlaps. */
internal fun Ui.wrapPassword(edit: EditText): LinearLayout {
    var shown = false
    val toggle = TextView(ctx).apply {
        text = ctx.getString(R.string.setup_show_password)
        contentDescription = ctx.getString(R.string.setup_show_password_desc)
        typeface = semi
        setTextSize(TypedValue.COMPLEX_UNIT_SP, 14f)
        setTextColor(ink)
        gravity = Gravity.CENTER
        minWidth = dp(48)
        minHeight = dp(48)
        setPadding(dp(10), 0, dp(12), 0)
        background = ripple(null, 8)
        isClickable = true
        isFocusable = true
        setOnClickListener {
            shown = !shown
            val pos = edit.selectionEnd.coerceAtLeast(0)
            edit.inputType = InputType.TYPE_CLASS_TEXT or
                if (shown) InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD else InputType.TYPE_TEXT_VARIATION_PASSWORD
            edit.typeface = Typeface.DEFAULT
            edit.setSelection(pos.coerceAtMost(edit.text.length))
            text = ctx.getString(if (shown) R.string.setup_hide_password else R.string.setup_show_password)
            contentDescription = ctx.getString(
                if (shown) R.string.setup_hide_password_desc else R.string.setup_show_password_desc
            )
            isSelected = shown
        }
    }
    return LinearLayout(ctx).apply {
        tag = "password_box"
        orientation = LinearLayout.HORIZONTAL
        gravity = Gravity.CENTER_VERTICAL
        minimumHeight = dp(48)
        background = borderFor(focused = false, invalid = false)
        addView(edit, LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f))
        addView(toggle, LinearLayout.LayoutParams(-2, LinearLayout.LayoutParams.MATCH_PARENT))
        edit.setOnFocusChangeListener { _, hasFocus ->
            background = borderFor(hasFocus, edit.tag == true)
        }
    }
}
