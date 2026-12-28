/* The kinds of text: plain, headings, quiet, errors; and a field to type in. */
package app.homecam.components

import android.graphics.Typeface
import android.graphics.drawable.StateListDrawable
import android.text.InputType
import android.util.TypedValue
import android.view.View
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.TextView
import androidx.core.view.ViewCompat
import androidx.core.view.isVisible

fun Ui.text(s: CharSequence = "", size: Float = 16f, color: Int = ink, bold: Boolean = false) = TextView(ctx).apply {
    this.text = s
    setTextSize(TypedValue.COMPLEX_UNIT_SP, size)
    setTextColor(color)
    if (bold) typeface = semi
    setLineSpacing(0f, 1.2f)
}

fun Ui.h1(s: String) = text(s, 24f, bold = true).apply {
    isFocusable = true
    ViewCompat.setAccessibilityHeading(this, true)
}

fun Ui.h2(s: String) = text(s, 18f, bold = true).apply { ViewCompat.setAccessibilityHeading(this, true) }

fun Ui.quiet(s: String = "", size: Float = 16f) = text(s, size, muted)

fun Ui.error() = text("", 16f, danger).apply {
    visibility = View.GONE
    accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_ASSERTIVE
}

/** Shows this error; null: there is none. */
fun TextView.showError(text: String?) {
    this.text = text ?: ""
    isVisible = text != null
}

/** A field with its label above and a hint under the label (SYSTEM §5). */
fun Ui.field(
    label: String,
    hint: String,
    uri: Boolean = false,
    password: Boolean = false,
    number: Boolean = false
): Pair<LinearLayout, EditText> {
    val edit = EditText(ctx).apply {
        id = View.generateViewId()
        isSingleLine = true
        setTextSize(TypedValue.COMPLEX_UNIT_SP, 16f)
        setTextColor(ink)
        inputType = when {
            password -> InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_PASSWORD
            number -> InputType.TYPE_CLASS_NUMBER
            uri -> InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_URI
            else -> InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_CAP_SENTENCES
        }
        if (password) typeface = Typeface.DEFAULT
        minHeight = dp(48)
        setPadding(dp(12), dp(8), dp(12), dp(8))
        background = StateListDrawable().apply {
            addState(intArrayOf(android.R.attr.state_focused), round(bg, 6, 2, accent))
            addState(intArrayOf(), round(bg, 6, 1, borderStrong))
        }
        contentDescription = null
    }
    val box = LinearLayout(ctx).apply {
        orientation = LinearLayout.VERTICAL
        addView(text(label, bold = true).apply { labelFor = edit.id })
        if (hint.isNotEmpty()) addView(quiet(hint, 14f), gap(top = 2))
        addView(edit, gap(top = 4))
    }
    return box to edit
}
