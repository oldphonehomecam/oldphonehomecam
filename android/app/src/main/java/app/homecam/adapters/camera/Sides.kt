/* Which side of the phone is up: the owner's word, its motion sensor, or its screen. */
package app.homecam.adapters.camera

import android.content.Context
import android.view.OrientationEventListener
import android.view.Surface
import kotlin.math.abs

internal class Sides(private val ctx: Context) {
    /** How the phone stands, from its motion sensor, as a screen rotation: what is recorded
     *  follows the phone, not the screen (off, or showing the home screen or the lock screen,
     *  which stay upright). -1 while it lies flat (no side is up): the screen's side then. */
    @Volatile private var orientation = -1
    private val standing by lazy {
        object : OrientationEventListener(ctx) {
            override fun onOrientationChanged(deg: Int) {
                if (deg == ORIENTATION_UNKNOWN) {
                    orientation = -1
                    return
                }
                // degrees the phone is turned clockwise: 90 is lying on its right side, the
                // screen turned the other way (ROTATION_270)
                val side = ((deg + 45) / 90) % 4
                val off = abs(deg - side * 90).let { minOf(it, 360 - it) }
                // within 30° of a side, so a phone near the edge between two doesn't flap
                if (orientation == -1 || off <= 30) orientation = ROTATIONS[side]
            }
        }
    }

    /** How the owner says it stands ("up", "left", "right", "down"), from the status; else "". */
    @Volatile var fixed = ""

    /** The side the frames follow: the owner's, else the phone's, else the screen's. Lying on
     *  its right side (seen from behind it, its top to the right) is the screen turned to 270. */
    fun forFrames(): Int = when (fixed) {
        "up" -> Surface.ROTATION_0
        "right" -> Surface.ROTATION_270
        "down" -> Surface.ROTATION_180
        "left" -> Surface.ROTATION_90
        else -> orientation.takeIf { it >= 0 } ?: ofScreen()
    }

    fun ofScreen(): Int = ctx.screenRotation() ?: Surface.ROTATION_0

    fun watch() {
        if (standing.canDetectOrientation()) standing.enable()
    }

    fun stopWatching() = standing.disable()

    private companion object {
        val ROTATIONS = intArrayOf(Surface.ROTATION_0, Surface.ROTATION_270, Surface.ROTATION_180, Surface.ROTATION_90)
    }
}
