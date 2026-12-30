/* The three tabs at the bottom of the screen: watch, camera (with M4 live/on dot), settings. */
package app.homecam.components

import android.graphics.drawable.GradientDrawable
import android.view.View
import android.view.ViewGroup
import android.widget.LinearLayout
import androidx.core.view.isVisible
import app.homecam.R
import app.homecam.models.Tab

class BottomBar(private val ui: Ui, private val choose: (Tab) -> Unit) {
    private val ctx = ui.ctx
    private val liveDotDraw = GradientDrawable().apply { shape = GradientDrawable.OVAL }
    private val liveBadge = View(ctx).apply {
        background = liveDotDraw
        visibility = View.GONE
    }
    private val watch = BottomTab(
        ui,
        R.string.tab_watch,
        null,
        { c -> eyeDrawable(c, ui.surface, false, ui.dp(20)) }
    ) { choose(Tab.Watch) }
    private val camera = BottomTab(
        ui,
        R.string.tab_camera,
        liveBadge,
        { c -> cameraTabDrawable(c, ui.dp(20)) }
    ) { choose(Tab.Camera) }
    private val account = BottomTab(
        ui,
        R.string.tab_settings,
        null,
        { c -> gearTabDrawable(c, ui.dp(20)) }
    ) { choose(Tab.Account) }

    val view: View = LinearLayout(ctx).apply {
        orientation = LinearLayout.VERTICAL
        setBackgroundColor(ui.surface)
        val row = LinearLayout(ctx).apply {
            orientation = LinearLayout.HORIZONTAL
            minimumHeight = ui.dp(60)
            for (t in listOf(watch, camera, account)) {
                addView(t.view, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            }
        }
        addView(ui.divider(), LinearLayout.LayoutParams(-1, ui.dp(1)))
        addView(row, LinearLayout.LayoutParams(-1, ViewGroup.LayoutParams.WRAP_CONTENT))
    }

    /** Marks the open [tab]; M4 red dot only when [recording], yellow dot when [running] idle. */
    fun show(tab: Tab, running: Boolean, recording: Boolean, withAccount: Boolean) {
        liveBadge.isVisible = running
        if (running) {
            liveDotDraw.setColor(if (recording) ui.live else ui.here)
            val ring = if (!recording && tab == Tab.Camera) ui.onHere else ui.surface
            liveDotDraw.setStroke(ui.dp(1.5f), ring)
            liveBadge.invalidate()
        }
        camera.view.contentDescription = ctx.getString(
            when {
                recording -> R.string.tab_camera_recording_desc
                running -> R.string.tab_camera_on_desc
                else -> R.string.tab_camera
            }
        )
        account.view.isVisible = withAccount
        watch.setActive(tab == Tab.Watch)
        camera.setActive(tab == Tab.Camera)
        account.setActive(tab == Tab.Account)
    }
}
