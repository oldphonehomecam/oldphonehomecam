/* The three tabs at the bottom of the screen: watch, camera, settings. */
package app.homecam.components

import android.graphics.Typeface
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.Button
import android.widget.LinearLayout
import androidx.core.view.isVisible
import app.homecam.R
import app.homecam.models.Tab

class BottomBar(private val ui: Ui, private val choose: (Tab) -> Unit) {
    private val ctx = ui.ctx
    private val watch = tabButton(R.string.tab_watch, Tab.Watch)
    private val camera = tabButton(R.string.tab_camera, Tab.Camera)
    private val account = tabButton(R.string.tab_settings, Tab.Account)
    val view: View = build()

    private fun build(): View {
        val row = LinearLayout(ctx).apply {
            orientation = LinearLayout.HORIZONTAL
            setBackgroundColor(ui.surface)
            minimumHeight = ui.dp(56)
            addView(watch, LinearLayout.LayoutParams(0, ui.dp(56), 1f))
            addView(camera, LinearLayout.LayoutParams(0, ui.dp(56), 1f))
            addView(account, LinearLayout.LayoutParams(0, ui.dp(56), 1f))
        }
        val divider = View(ctx).apply { setBackgroundColor(ui.border) }
        return LinearLayout(ctx).apply {
            orientation = LinearLayout.VERTICAL
            addView(divider, LinearLayout.LayoutParams(-1, ui.dp(1)))
            addView(row, LinearLayout.LayoutParams(-1, ViewGroup.LayoutParams.WRAP_CONTENT))
        }
    }

    private fun tabButton(label: Int, tab: Tab): Button = Button(ctx).apply {
        text = ctx.getString(label)
        isAllCaps = false
        stateListAnimator = null
        background = null
        gravity = Gravity.CENTER
        textSize = 15f
        setPadding(0, 0, 0, 0)
        setOnClickListener { choose(tab) }
    }

    /** Marks the open [tab], and the camera's when it's [recording]. A home on the Wi-Fi needs no account. */
    fun show(tab: Tab, recording: Boolean, withAccount: Boolean) {
        camera.text = if (recording) ctx.getString(R.string.tab_camera_active) else ctx.getString(R.string.tab_camera)
        account.isVisible = withAccount
        for ((b, active) in listOf(
            watch to (tab == Tab.Watch),
            camera to (tab == Tab.Camera),
            account to (tab == Tab.Account)
        )) {
            b.isSelected = active
            b.setTextColor(if (active) ui.accent else ui.muted)
            b.setTypeface(null, if (active) Typeface.BOLD else Typeface.NORMAL)
        }
    }
}
