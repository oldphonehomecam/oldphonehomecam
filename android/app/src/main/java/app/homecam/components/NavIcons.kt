/* Vector icons for navigation tabs, status indicators, QR, and cards. */
package app.homecam.components

import android.graphics.Paint
import android.graphics.Path
import android.graphics.RectF
import android.graphics.drawable.Drawable
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.sin

fun ringDrawable(color: Int, size: Int): Drawable = VectorMark(size) { c, s ->
    c.drawCircle(s * 0.5f, s * 0.5f, s * 0.36f, strokePaint(color, s * 0.09f))
}

fun checkDrawable(color: Int, size: Int): Drawable = VectorMark(size) { c, s ->
    val p = strokePaint(color, s * 0.095f)
    val path = Path().apply {
        moveTo(s * 0.2f, s * 0.53f)
        lineTo(s * 0.42f, s * 0.75f)
        lineTo(s * 0.82f, s * 0.28f)
    }
    c.drawPath(path, p)
}

fun chevronDrawable(color: Int, size: Int): Drawable = VectorMark(size) { c, s ->
    val p = strokePaint(color, s * 0.095f)
    val path = Path().apply {
        moveTo(s * 0.36f, s * 0.22f)
        lineTo(s * 0.66f, s * 0.5f)
        lineTo(s * 0.36f, s * 0.78f)
    }
    c.drawPath(path, p)
}

internal fun cameraTabDrawable(color: Int, size: Int): Drawable = VectorMark(size) { c, s ->
    val p = strokePaint(color, s * 0.085f)
    c.drawRoundRect(RectF(s * 0.1f, s * 0.26f, s * 0.9f, s * 0.82f), s * 0.12f, s * 0.12f, p)
    val top = Path().apply {
        moveTo(s * 0.33f, s * 0.26f)
        lineTo(s * 0.4f, s * 0.14f)
        lineTo(s * 0.6f, s * 0.14f)
        lineTo(s * 0.67f, s * 0.26f)
    }
    c.drawPath(top, p)
    c.drawCircle(s * 0.5f, s * 0.54f, s * 0.16f, p)
}

internal fun gearTabDrawable(color: Int, size: Int): Drawable = VectorMark(size) { c, s ->
    val p = strokePaint(color, s * 0.085f)
    c.drawCircle(s * 0.5f, s * 0.5f, s * 0.16f, p)
    c.drawCircle(s * 0.5f, s * 0.5f, s * 0.31f, p)
    for (i in 0 until 8) {
        val a = i * PI / 4.0
        val cx = s * 0.5f
        val cy = s * 0.5f
        c.drawLine(
            cx + (s * 0.31f * cos(a)).toFloat(),
            cy + (s * 0.31f * sin(a)).toFloat(),
            cx + (s * 0.43f * cos(a)).toFloat(),
            cy + (s * 0.43f * sin(a)).toFloat(),
            p
        )
    }
}

fun qrDrawable(color: Int, size: Int): Drawable = VectorMark(size) { c, s ->
    val p = strokePaint(color, s * 0.085f)
    val fill = Paint(Paint.ANTI_ALIAS_FLAG).apply { this.color = color }
    c.drawRect(s * 0.14f, s * 0.14f, s * 0.42f, s * 0.42f, p)
    c.drawRect(s * 0.58f, s * 0.14f, s * 0.86f, s * 0.42f, p)
    c.drawRect(s * 0.14f, s * 0.58f, s * 0.42f, s * 0.86f, p)
    c.drawRect(s * 0.58f, s * 0.58f, s * 0.72f, s * 0.72f, fill)
    c.drawRect(s * 0.74f, s * 0.74f, s * 0.88f, s * 0.88f, fill)
    c.drawRect(s * 0.74f, s * 0.58f, s * 0.86f, s * 0.68f, fill)
}
