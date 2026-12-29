/* The three wayfinding marks drawn on the camera band: eye, crossed circle, warning triangle. */
package app.homecam.components

import android.graphics.Canvas
import android.graphics.ColorFilter
import android.graphics.Paint
import android.graphics.Path
import android.graphics.PixelFormat
import android.graphics.drawable.Drawable

internal fun eyeDrawable(color: Int, pupil: Int, watching: Boolean, size: Int): Drawable = VectorMark(size) { c, s ->
    val p = strokePaint(color, s * 0.08f)
    val eye = Path().apply {
        moveTo(s * 0.08f, s * 0.5f)
        quadTo(s * 0.5f, s * 0.14f, s * 0.92f, s * 0.5f)
        quadTo(s * 0.5f, s * 0.86f, s * 0.08f, s * 0.5f)
        close()
    }
    c.drawPath(eye, p)
    val fill = Paint(Paint.ANTI_ALIAS_FLAG).apply { this.color = color }
    c.drawCircle(s * 0.5f, s * 0.5f, s * 0.17f, fill)
    if (watching) {
        fill.color = pupil
        c.drawCircle(s * 0.5f, s * 0.5f, s * 0.08f, fill)
    }
}

internal fun offlineDrawable(color: Int, size: Int): Drawable = VectorMark(size) { c, s ->
    val p = strokePaint(color, s * 0.085f)
    c.drawCircle(s * 0.5f, s * 0.5f, s * 0.38f, p)
    c.drawLine(s * 0.23f, s * 0.23f, s * 0.77f, s * 0.77f, p)
}

internal fun todoDrawable(color: Int, size: Int): Drawable = VectorMark(size) { c, s ->
    val p = strokePaint(color, s * 0.09f)
    val tri = Path().apply {
        moveTo(s * 0.5f, s * 0.12f)
        lineTo(s * 0.9f, s * 0.84f)
        lineTo(s * 0.1f, s * 0.84f)
        close()
    }
    c.drawPath(tri, p)
    c.drawLine(s * 0.5f, s * 0.38f, s * 0.5f, s * 0.6f, p)
    val dot = Paint(Paint.ANTI_ALIAS_FLAG).apply { this.color = color }
    c.drawCircle(s * 0.5f, s * 0.72f, s * 0.055f, dot)
}

private fun strokePaint(color: Int, width: Float) = Paint(Paint.ANTI_ALIAS_FLAG).apply {
    this.color = color
    style = Paint.Style.STROKE
    strokeWidth = width
    strokeCap = Paint.Cap.ROUND
    strokeJoin = Paint.Join.ROUND
}

private class VectorMark(private val size: Int, private val render: (Canvas, Float) -> Unit) : Drawable() {
    override fun getIntrinsicWidth(): Int = size

    override fun getIntrinsicHeight(): Int = size

    override fun draw(canvas: Canvas) {
        val s = minOf(bounds.width(), bounds.height()).takeIf { it > 0 }?.toFloat() ?: size.toFloat()
        render(canvas, s)
    }

    override fun setAlpha(alpha: Int) {}

    override fun setColorFilter(colorFilter: ColorFilter?) {}

    @Deprecated("Deprecated in Java")
    override fun getOpacity(): Int = PixelFormat.TRANSLUCENT
}
