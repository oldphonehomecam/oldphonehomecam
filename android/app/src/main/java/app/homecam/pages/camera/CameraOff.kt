/* The Camera tab while the camera is off: why it is, how to join a home, and Start. */
package app.homecam.pages.camera

import android.content.Intent
import android.provider.Settings
import android.widget.FrameLayout
import androidx.core.view.isVisible
import app.homecam.R
import app.homecam.actions.CameraService
import app.homecam.actions.stopped
import app.homecam.adapters.power.mayBeStoppedForBattery
import app.homecam.adapters.preferences.isPaired
import app.homecam.components.Kind
import app.homecam.components.button
import app.homecam.components.notice
import app.homecam.components.quiet
import app.homecam.models.Mode
import app.homecam.models.Notice
import app.homecam.models.Stop
import app.homecam.models.Stop.Why
import app.homecam.models.Tone
import app.homecam.pages.Screen
import app.homecam.pages.setup.Setup

class CameraOff(private val screen: Screen, private val setup: Setup) {
    private val ctx = screen.activity
    private val ui = screen.ui
    private val why = FrameLayout(ctx)

    // the home's own computer on this Wi-Fi first; a cloud account is for who already has one
    private val otherMode = ui.button("", Kind.Quiet) {
        setup.selectMode(if (screen.mode == Mode.Cloud) Mode.Local else Mode.Cloud)
    }
    private val cancelSwitch = ui.button(ctx.getString(R.string.cancel), Kind.Quiet) {
        setup.cancelSwitch()
    }
    private val joining = ui.column().apply {
        addView(setup.cloud.view)
        addView(setup.local.view)
        addView(otherMode, ui.narrow(top = 4))
        addView(cancelSwitch, ui.narrow(top = 2))
    }
    private val battery = ui.notice(
        Notice(
            Tone.Info,
            ctx.getString(R.string.camera_battery_optimization),
            ctx.getString(R.string.camera_battery_optimization_help)
        ),
        ui.button(ctx.getString(R.string.camera_open_battery_settings)) {
            ctx.startActivity(Intent(Settings.ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS))
        }
    )
    val view = ui.column().apply {
        addView(why, ui.gap(bottom = 4))
        addView(joining, ui.gap(top = 4))
        addView(setup.ready.view, ui.gap(top = 12))
        addView(battery, ui.gap(top = 16))
        for (tip in listOf(R.string.camera_tip_place, R.string.camera_tip_point, R.string.camera_screen_off_help)) {
            addView(ui.quiet(ctx.getString(R.string.camera_tip_bullet, ctx.getString(tip)), 14f), ui.gap(top = 8))
        }
    }

    fun refresh() {
        sayWhy()
        battery.isVisible = ctx.mayBeStoppedForBattery()

        val cloudMode = screen.mode == Mode.Cloud
        val paired = screen.saved.isPaired() && !screen.editHome
        joining.isVisible = !paired
        // In Cloud setup, hide Start until paired (pairing completes via QR or Sign in).
        // In Local setup (or once paired), show camera name + Start immediately!
        setup.ready.view.isVisible = paired || !cloudMode
        setup.ready.canSwitch(paired)

        otherMode.text = ctx.getString(if (cloudMode) R.string.setup_use_wifi else R.string.setup_cloud_account)
        cancelSwitch.isVisible = screen.editHome
        setup.cloud.view.isVisible = cloudMode
        setup.local.view.isVisible = !cloudMode
        setup.cloud.refresh()
        setup.local.refresh()
    }

    private fun sayWhy() {
        val saved = screen.saved
        val ended =
            CameraService.ended ?: Stop.of(saved.getString("ended", null))
                ?: if (saved.getBoolean("on", false)) Stop(Why.Killed) else null
        if (why.tag == ended) return
        why.tag = ended
        why.removeAllViews()
        ended ?: return
        val notice = if (ended.why == Why.Person) {
            Notice(Tone.Info, ctx.getString(R.string.camera_off_notice), stopped(ctx, ended))
        } else {
            Notice(Tone.Danger, ctx.getString(R.string.camera_stopped_notice), stopped(ctx, ended))
        }
        why.addView(ui.notice(notice))
    }
}
