/* A list of discovered homes on this Wi-Fi to pick from ("Which home?"). */
package app.homecam.components

import android.view.View
import androidx.core.view.isVisible
import app.homecam.models.Found

/** Renders a button per home when [homes] is non-empty, skipping rebuilds when the list didn't change. */
class HomeChoices(private val ui: Ui, private val pick: (Found) -> Unit) {
    private var key = ""
    val view = ui.column().apply { visibility = View.GONE }

    fun show(homes: List<Found>) {
        view.isVisible = homes.isNotEmpty()
        if (homes.isEmpty()) return
        val next = homes.joinToString("|") { "${it.homeId}:${it.name}:${it.url}" }
        if (next == key) return
        key = next
        view.removeAllViews()
        for (h in homes) {
            view.addView(ui.button(h.name, Kind.Secondary) { pick(h) }, ui.gap(top = 8))
        }
    }
}
