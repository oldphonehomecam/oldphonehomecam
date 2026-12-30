/* Text inputs with warm borders, focus/invalid states, non-overlapping password toggle, and IME actions. */
package app.homecam.components

import android.graphics.Typeface
import android.graphics.drawable.StateListDrawable
import android.text.InputFilter
import android.text.InputType
import android.util.TypedValue
import android.view.View
import android.view.inputmethod.EditorInfo
import android.widget.EditText
import android.widget.LinearLayout

/** A field with its label above, optional hint, 10 dp corners, and 2 dp warm border. */
fun Ui.field(
    label: String,
    hint: String = "",
    kind: FieldKind = FieldKind.Text,
    ime: Int = EditorInfo.IME_ACTION_DONE,
    onAction: (() -> Unit)? = null
): Pair<LinearLayout, EditText> {
    val edit = EditText(ctx).apply {
        id = View.generateViewId()
        isSingleLine = true
        setTextSize(TypedValue.COMPLEX_UNIT_SP, 16f)
        setTextColor(ink)
        setHintTextColor(muted)
        configureKind(kind)
        imeOptions = ime
        onAction?.let { attachImeAction(ime, it) }
        minHeight = dp(48)
        setPadding(dp(12), dp(8), dp(if (kind == FieldKind.Password) 4 else 12), dp(8))
        background = if (kind == FieldKind.Password) null else fieldBackground(invalid = false)
        contentDescription = null
    }
    val box = LinearLayout(ctx).apply {
        orientation = LinearLayout.VERTICAL
        addView(text(label, bold = true).apply { labelFor = edit.id })
        if (hint.isNotEmpty()) addView(quiet(hint, 14f), gap(top = 2))
        addView(if (kind == FieldKind.Password) wrapPassword(edit) else edit, gap(top = 6))
    }
    return box to edit
}

private fun EditText.configureKind(kind: FieldKind) {
    inputType = when (kind) {
        FieldKind.Password -> InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_PASSWORD
        FieldKind.Number -> InputType.TYPE_CLASS_NUMBER
        FieldKind.Uri -> InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_URI
        FieldKind.Text -> InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_CAP_SENTENCES
    }
    if (kind == FieldKind.Password) {
        typeface = Typeface.DEFAULT
        setAutofillHints(View.AUTOFILL_HINT_PASSWORD)
    } else if (kind == FieldKind.Number) {
        filters = arrayOf(InputFilter.LengthFilter(6))
        setAutofillHints("2faAppOTPCode")
    }
}

private fun EditText.attachImeAction(ime: Int, action: () -> Unit) {
    setOnEditorActionListener { _, id, _ ->
        val fire = id == ime || id == EditorInfo.IME_ACTION_DONE || id == EditorInfo.IME_ACTION_GO
        if (fire) action()
        fire
    }
}

fun Ui.fieldBackground(invalid: Boolean) = StateListDrawable().apply {
    val focusColor = if (dark) here else ink
    addState(intArrayOf(android.R.attr.state_focused), round(bg, 10, 2, if (invalid) danger else focusColor))
    addState(intArrayOf(), round(bg, 10, 2, if (invalid) danger else edge))
}

fun Ui.borderFor(focused: Boolean, invalid: Boolean) = round(
    bg,
    10,
    2,
    when {
        invalid -> danger
        focused && dark -> here
        focused -> ink
        else -> edge
    }
)

fun EditText.setInvalid(ui: Ui, invalid: Boolean) {
    val box = parent as? LinearLayout
    if (box != null && box.tag == "password_box") {
        tag = invalid
        box.background = ui.borderFor(isFocused, invalid)
    } else {
        background = ui.fieldBackground(invalid)
    }
}
