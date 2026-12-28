/* The recording camera's look for a home that moved to another address. */
package app.homecam.actions

import android.content.Context
import androidx.core.content.edit
import app.homecam.Native
import app.homecam.adapters.discovery.Discover
import app.homecam.adapters.preferences.saved
import app.homecam.models.Found
import app.homecam.services.addresses

/** For the camera of [homeId], which tries [computers]. */
internal class LookForHome(private val ctx: Context, private val homeId: String, private var computers: String) {
    /** seconds the home can't be reached, and the look for it on this Wi-Fi meanwhile */
    private var awayTicks = 0
    private var looking: Discover? = null

    /** the running core's, 0 when it's off */
    private var handle = 0L

    /** Every second, for the core running as [core]. The home can't be reached for 20 s: look for it
     *  on this Wi-Fi (its address may have changed), and add where it is now to the addresses the
     *  camera tries. */
    fun tick(core: Long, away: Boolean) {
        handle = core
        awayTicks = if (away) awayTicks + 1 else 0
        if (awayTicks == 0) {
            looking?.stop()
            looking = null
        } else if (awayTicks >= 20 && looking == null && homeId.isNotEmpty()) {
            looking = Discover(ctx) { found(it) }.also { it.start() }
        }
    }

    private fun found(f: Found) {
        if (f.homeId != homeId || handle == 0L || f.url in computers.split(' ')) return
        computers = addresses(listOf(f.url, computers))
        ctx.saved.edit { putString("computer", computers) }
        Native.computers(handle, computers)
    }

    fun stop() {
        handle = 0
        looking?.stop()
    }
}
