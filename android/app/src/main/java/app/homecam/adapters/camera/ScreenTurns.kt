/* How the phone's screen is turned, and when that changes. */
package app.homecam.adapters.camera

import android.content.Context
import android.hardware.display.DisplayManager
import android.os.Handler
import android.view.Display

private val Context.displays get() = getSystemService(Context.DISPLAY_SERVICE) as DisplayManager

/** How the screen is turned now, as a `Surface.ROTATION_*` (a phone's natural side is ROTATION_0). */
fun Context.screenRotation(): Int? = displays.getDisplay(Display.DEFAULT_DISPLAY)?.rotation

/** Calls [changed] on [main] when the screen changed: turned, or anything else about it. */
class ScreenTurns(private val ctx: Context, private val main: Handler, private val changed: () -> Unit) {
    private val listener = object : DisplayManager.DisplayListener {
        override fun onDisplayAdded(id: Int) {}

        override fun onDisplayRemoved(id: Int) {}

        override fun onDisplayChanged(id: Int) {
            if (id == Display.DEFAULT_DISPLAY) changed()
        }
    }

    fun start() = ctx.displays.registerDisplayListener(listener, main)

    fun stop() = ctx.displays.unregisterDisplayListener(listener)
}
