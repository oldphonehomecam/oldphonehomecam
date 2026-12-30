/* The Camera tab while the camera is off: why it stopped, setup, ready box, and tips. */
package app.homecam.pages.camera

import android.content.Intent
import android.provider.Settings
import android.view.View
import android.widget.FrameLayout
import androidx.core.view.isNotEmpty
import androidx.core.view.isVisible
import app.homecam.R
import app.homecam.actions.CameraService
import app.homecam.actions.stopped
import app.homecam.adapters.power.mayBeStoppedForBattery
import app.homecam.adapters.preferences.isPaired
import app.homecam.components.Kind
import app.homecam.components.button
import app.homecam.components.choiceCard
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
    private val toCloud = ui.choiceCard(ctx.getString(R.string.setup_cloud_account)) { setup.selectMode(Mode.Cloud) }
    private val toWifi = ui.button(ctx.getString(R.string.setup_use_wifi), Kind.Quiet) { setup.selectMode(Mode.Local) }
    private val joining = ui.column().apply {
        addView(setup.cloud.view)
        addView(setup.local.view)
        addView(toCloud, ui.gap(top = 12))
        addView(toWifi, ui.narrow(top = 8))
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
    private val tips = ui.column().apply {
        for (tip in listOf(R.string.camera_tip_place, R.string.camera_tip_point, R.string.camera_screen_off_help)) {
            addView(ui.quiet(ctx.getString(R.string.camera_tip_bullet, ctx.getString(tip)), 14f), ui.gap(top = 8))
        }
    }
    val view = ui.column().apply {
        addView(why, ui.gap(bottom = 8))
        addView(setup.ready.view, ui.gap(bottom = 12))
        addView(joining)
        addView(battery, ui.gap(top = 16))
        addView(tips, ui.gap(top = 8))
    }
    val footer: View get() = setup.ready.footer

    fun showStartFooter(): Boolean {
        val ready = (screen.saved.isPaired() && !screen.editHome) || screen.mode != Mode.Cloud
        return ready && !screen.scanningQr && !screen.qrLocked && !screen.imeOpen
    }

    fun refresh() {
        val qrActive = screen.scanningQr || screen.qrLocked
        val cloudMode = screen.mode == Mode.Cloud
        val paired = screen.saved.isPaired() && !screen.editHome
        sayWhy()
        why.isVisible = !qrActive && why.isNotEmpty()
        battery.isVisible = !qrActive && ctx.mayBeStoppedForBattery()
        tips.isVisible = !qrActive
        joining.isVisible = !paired
        setup.ready.view.isVisible = !qrActive && (paired || !cloudMode)
        setup.ready.canSwitch(paired)
        toCloud.isVisible = !cloudMode && !qrActive
        toWifi.isVisible = cloudMode && !qrActive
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
        if (ended == null || ended.why == Why.Person) return
        why.addView(ui.notice(Notice(Tone.Danger, ctx.getString(R.string.camera_stopped_notice), stopped(ctx, ended))))
    }
}
