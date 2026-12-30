/* Ready to record: camera name, 4 one-tap room chips, filming disclosure, and pinned Start footer. */
package app.homecam.pages.setup

import android.view.Gravity
import android.view.View
import android.view.inputmethod.EditorInfo
import android.widget.LinearLayout
import android.widget.TextView
import androidx.core.view.isVisible
import androidx.core.widget.doOnTextChanged
import app.homecam.R
import app.homecam.adapters.preferences.saved
import app.homecam.components.Kind
import app.homecam.components.button
import app.homecam.components.error
import app.homecam.components.field
import app.homecam.components.quiet
import app.homecam.components.roomChips
import app.homecam.components.setInvalid
import app.homecam.components.showError
import app.homecam.components.styleChip
import app.homecam.pages.Screen

/** Start does [begin]; canceling a LAN search does [cancelSearch]; switching home does [switchHome]. */
class ReadyBox(screen: Screen, begin: () -> Unit, cancelSearch: () -> Unit, switchHome: () -> Unit) {
    private val ctx = screen.activity
    private val ui = screen.ui
    private val field = ui.field(
        ctx.getString(R.string.camera_name),
        ctx.getString(R.string.camera_name_help),
        ime = EditorInfo.IME_ACTION_GO,
        onAction = begin
    )
    private val nameField = field.second.apply { setText(ctx.saved.getString("name", "")) }
    private val roomPair = ui.roomChips(
        listOf(R.string.room_front_door, R.string.room_living_room, R.string.room_kitchen, R.string.room_babys_room)
    ) { pickRoom(it) }
    private val chips = roomPair.second
    private val problem = ui.error()
    private val start = ui.button(ctx.getString(R.string.camera_start), Kind.Primary) { begin() }.apply {
        minHeight = ui.dp(56)
    }
    private val cancelFind = ui.button(ctx.getString(R.string.cancel), Kind.Quiet) { cancelSearch() }
        .apply { visibility = View.GONE }
    private val switch = ui.button(ctx.getString(R.string.camera_switch_home), Kind.Quiet) { switchHome() }
    val view = ui.column().apply {
        addView(field.first)
        addView(roomPair.first, ui.gap(top = 10))
        addView(problem, ui.gap(top = 6))
        addView(ui.quiet(ctx.getString(R.string.camera_filming_notice), 14f), ui.gap(top = 10))
        addView(switch, ui.narrow(top = 4))
    }
    val footer: View = ui.column().apply {
        setBackgroundColor(ui.bg)
        addView(ui.divider(), LinearLayout.LayoutParams(-1, ui.dp(1)))
        addView(
            LinearLayout(ctx).apply {
                orientation = LinearLayout.HORIZONTAL
                gravity = Gravity.CENTER_VERTICAL
                setPadding(ui.dp(16), ui.dp(12), ui.dp(16), ui.dp(12))
                addView(start, LinearLayout.LayoutParams(0, -2, 1f))
                addView(cancelFind, LinearLayout.LayoutParams(-2, -2).apply { marginStart = ui.dp(8) })
            }
        )
    }
    val name: String get() = nameField.text.toString().trim()

    init {
        syncChips()
        nameField.doOnTextChanged { _, _, _, _ ->
            nameField.setInvalid(ui, false)
            syncChips()
        }
    }

    private fun pickRoom(label: String) {
        nameField.setText(label)
        nameField.setSelection(label.length)
        showError(null)
        syncChips()
    }

    private fun syncChips() {
        for (chip: TextView in chips) ui.styleChip(chip, name.equals(chip.text.toString(), ignoreCase = true))
    }

    fun showError(text: String?) {
        problem.showError(text)
        nameField.setInvalid(ui, text != null)
    }

    fun askName() = nameField.requestFocus()

    fun focusStart() = start.post { start.requestFocus() }

    fun canSwitch(yes: Boolean) {
        switch.isVisible = yes
    }

    fun searching(now: Boolean) {
        start.isEnabled = !now
        start.text = ctx.getString(if (now) R.string.setup_searching_home else R.string.camera_start)
        cancelFind.isVisible = now
    }
}
