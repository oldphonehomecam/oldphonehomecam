/* A web page's video over the whole screen. */
package app.homecam.components

import android.app.Activity
import android.content.pm.ActivityInfo
import android.graphics.Color
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.webkit.WebChromeClient
import android.widget.FrameLayout
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat

/** [page] is the view to go back to. */
internal class FullVideo(private val ctx: Activity, private val page: () -> View) {
    /** The video shown over the whole screen, how to tell the page it closed, and how the screen turned before. */
    private class Full(val box: View, val closed: WebChromeClient.CustomViewCallback, val turned: Int)

    private var full: Full? = null

    /** A page's video over everything, without the system's bars, on the phone's side. */
    fun show(video: View, closed: WebChromeClient.CustomViewCallback) {
        if (full != null) return closed.onCustomViewHidden()
        val box = FrameLayout(ctx).apply {
            setBackgroundColor(Color.BLACK)
            keepScreenOn = true
            addView(video, FrameLayout.LayoutParams(-1, -1, Gravity.CENTER))
        }
        full = Full(box, closed, ctx.requestedOrientation)
        (ctx.window.decorView as ViewGroup).addView(box, ViewGroup.LayoutParams(-1, -1))
        ctx.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE
        WindowCompat.getInsetsController(ctx.window, box).apply {
            systemBarsBehavior = WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
            hide(WindowInsetsCompat.Type.systemBars())
        }
    }

    /** Back to the page. False: nothing was on full screen. */
    fun leave(): Boolean {
        val f = full ?: return false
        full = null
        (ctx.window.decorView as ViewGroup).removeView(f.box)
        ctx.requestedOrientation = f.turned
        WindowCompat.getInsetsController(ctx.window, page()).show(WindowInsetsCompat.Type.systemBars())
        f.closed.onCustomViewHidden()
        return true
    }
}
