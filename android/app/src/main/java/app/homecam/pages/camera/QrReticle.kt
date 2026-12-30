/* QR viewfinder reticle: dimmed surround with clear square and crisp corner brackets. */
package app.homecam.pages.camera

import android.annotation.SuppressLint
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.Path
import android.view.View
import app.homecam.components.Ui

@SuppressLint("ViewConstructor")
class QrReticle(private val ui: Ui) : View(ui.ctx) {
    private val mask = Paint().apply { color = Color.argb(115, 0, 0, 0) }
    private val corner = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeWidth = ui.dp(3).toFloat()
        strokeCap = Paint.Cap.ROUND
        strokeJoin = Paint.Join.ROUND
        color = ui.here
    }
    private val path = Path()
    private val cornerRadius = ui.dp(10).toFloat()
    private var arm = 0f
    var locked: Boolean = false
        set(value) {
            if (field == value) return
            field = value
            corner.color = if (value) ui.ok else ui.here
            invalidate()
        }

    init {
        importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_NO
    }

    override fun onDraw(canvas: Canvas) {
        val w = width.toFloat()
        val h = height.toFloat()
        if (w <= 0f || h <= 0f) return
        val side = minOf(ui.dp(196).toFloat(), w - ui.dp(48), h - ui.dp(72)).coerceAtLeast(ui.dp(96).toFloat())
        val left = (w - side) / 2f
        val top = ((h - side) / 2f - ui.dp(12)).coerceAtLeast(ui.dp(12).toFloat())
        val right = left + side
        val bottom = top + side

        canvas.drawRect(0f, 0f, w, top, mask)
        canvas.drawRect(0f, bottom, w, h, mask)
        canvas.drawRect(0f, top, left, bottom, mask)
        canvas.drawRect(right, top, w, bottom, mask)

        arm = ui.dp(26).toFloat().coerceAtMost(side * 0.28f)
        path.reset()
        drawCorner(left, top, 1f, 1f)
        drawCorner(right, top, -1f, 1f)
        drawCorner(left, bottom, 1f, -1f)
        drawCorner(right, bottom, -1f, -1f)
        canvas.drawPath(path, corner)
    }

    private fun drawCorner(x: Float, y: Float, sx: Float, sy: Float) {
        val r = cornerRadius
        path.moveTo(x, y + sy * arm)
        path.lineTo(x, y + sy * r)
        path.quadTo(x, y, x + sx * r, y)
        path.lineTo(x + sx * arm, y)
    }
}
