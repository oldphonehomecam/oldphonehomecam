package app.homecam

import android.content.Context
import android.content.res.ColorStateList
import android.content.res.Configuration
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.graphics.drawable.StateListDrawable
import android.os.Build
import android.text.InputType
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.Button
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.TextView
import androidx.core.view.ViewCompat

/** The design system's tokens (docs/design/SYSTEM.md §1-§4) and the few parts this app is
 *  built from, in code: the screen has no XML layouts. */
class Ui(val ctx: Context) {
    val dark = ctx.resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK == Configuration.UI_MODE_NIGHT_YES

    private fun c(light: String, dark: String) = Color.parseColor(if (this.dark) dark else light)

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
    val scrim = Color.argb(166, 0, 0, 0)
    val live = Color.parseColor("#e5332a")

    private val semi: Typeface = if (Build.VERSION.SDK_INT >=
        28
    ) {
        Typeface.create(Typeface.DEFAULT, 600, false)
    } else {
        Typeface.create("sans-serif-medium", Typeface.NORMAL)
    }

    fun dp(v: Number) = TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_DIP, v.toFloat(), ctx.resources.displayMetrics).toInt()

    fun round(fill: Int, radius: Int, stroke: Int = 0, strokeColor: Int = 0) = GradientDrawable().apply {
        setColor(fill)
        cornerRadius = dp(radius).toFloat()
        if (stroke > 0) setStroke(dp(stroke), strokeColor)
    }

    fun text(s: CharSequence = "", size: Float = 16f, color: Int = ink, bold: Boolean = false) = TextView(ctx).apply {
        this.text = s
        setTextSize(TypedValue.COMPLEX_UNIT_SP, size)
        setTextColor(color)
        if (bold) typeface = semi
        setLineSpacing(0f, 1.2f)
    }

    fun h1(s: String) = text(s, 24f, bold = true).apply {
        isFocusable = true
        ViewCompat.setAccessibilityHeading(this, true)
    }

    fun h2(s: String) = text(s, 18f, bold = true).apply { ViewCompat.setAccessibilityHeading(this, true) }

    fun muted(s: String = "", size: Float = 16f) = text(s, size, muted)

    fun error() = text("", 16f, danger).apply {
        visibility = View.GONE
        accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_ASSERTIVE
    }

    /** A field with its label above and a hint under the label (SYSTEM §5). */
    fun field(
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
            if (hint.isNotEmpty()) addView(muted(hint, 14f), gap(top = 2))
            addView(edit, gap(top = 4))
        }
        return box to edit
    }

    enum class Kind { Primary, Secondary, Danger, Quiet, OnPicture }

    fun button(label: String, kind: Kind = Kind.Secondary, click: () -> Unit) = Button(ctx).apply {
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

    /** A badge on the picture (SYSTEM §7), with the live dot when [dot]. */
    fun badge(dot: Boolean = false) = text("", 14f, Color.WHITE, bold = true).apply {
        background = round(scrim, 6)
        setPadding(dp(8), dp(2), dp(8), dp(2))
        if (dot) {
            compoundDrawablePadding = dp(6)
            setCompoundDrawablesRelativeWithIntrinsicBounds(
                GradientDrawable().apply {
                    shape = GradientDrawable.OVAL
                    setColor(live)
                    setSize(dp(8), dp(8))
                },
                null,
                null,
                null
            )
        }
    }

    enum class Tone { Info, Warn, Danger }

    /** A notice (SYSTEM §16): a panel with a 4 dp edge in its tone, a title and a line. */
    fun notice(tone: Tone, title: String, line: String, action: View? = null) = LinearLayout(ctx).apply {
        orientation = LinearLayout.VERTICAL
        val (fill, edge) = when (tone) {
            Tone.Info -> surface to accent
            Tone.Warn -> warnBg to warnDot
            Tone.Danger -> dangerBg to danger
        }
        background =
            android.graphics.drawable.LayerDrawable(arrayOf(round(edge, 14), round(fill, 14))).apply { setLayerInset(1, dp(4), 0, 0, 0) }
        setPadding(dp(16), dp(12), dp(16), dp(12))
        addView(text(title, bold = true))
        if (line.isNotEmpty()) addView(text(line, 14f), gap(top = 2))
        action?.let { addView(it, gap(top = 8)) }
        if (tone == Tone.Danger) accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
    }

    fun dot(color: Int) = View(ctx).apply {
        background = GradientDrawable().apply {
            shape = GradientDrawable.OVAL
            setColor(color)
        }
    }

    fun gap(top: Int = 0, bottom: Int = 0, w: Int = ViewGroup.LayoutParams.MATCH_PARENT) =
        LinearLayout.LayoutParams(w, ViewGroup.LayoutParams.WRAP_CONTENT).apply {
            topMargin = dp(top)
            bottomMargin = dp(bottom)
        }

    fun column() = LinearLayout(ctx).apply {
        orientation = LinearLayout.VERTICAL
        gravity = Gravity.TOP
    }
}
