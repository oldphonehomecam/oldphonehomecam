/* A camera's frame into the encoder's own picture. */
package app.homecam.adapters.codec

import android.media.Image
import androidx.camera.core.ImageProxy

/** Copy a YUV 4:2:0 frame plane by plane, whatever the strides. */
internal fun copyFrame(src: ImageProxy, dst: Image) {
    for (p in 0..2) {
        val pw = if (p == 0) src.width else src.width / 2
        val ph = if (p == 0) src.height else src.height / 2
        copyPlane(src.planes[p], dst.planes[p], pw, ph)
    }
}

private fun copyPlane(s: ImageProxy.PlaneProxy, d: Image.Plane, pw: Int, ph: Int) {
    val sb = s.buffer.duplicate()
    val db = d.buffer.duplicate()
    if (s.pixelStride == d.pixelStride && s.rowStride == d.rowStride) {
        sb.limit(minOf(sb.capacity(), db.capacity()))
        sb.position(0)
        db.position(0)
        db.put(sb)
    } else if (s.pixelStride == d.pixelStride) {
        val row = (pw - 1) * s.pixelStride + 1
        for (y in 0 until ph) {
            sb.limit(y * s.rowStride + row).position(y * s.rowStride)
            db.position(y * d.rowStride)
            db.put(sb)
            sb.limit(sb.capacity())
        }
    } else {
        for (y in 0 until ph) {
            for (x in 0 until pw) {
                db.put(y * d.rowStride + x * d.pixelStride, sb.get(y * s.rowStride + x * s.pixelStride))
            }
        }
    }
}
