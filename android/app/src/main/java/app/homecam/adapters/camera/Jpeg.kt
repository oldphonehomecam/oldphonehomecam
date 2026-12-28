/* A JPEG of one camera frame. */
package app.homecam.adapters.camera

import android.graphics.ImageFormat
import android.graphics.Rect
import android.graphics.YuvImage
import androidx.camera.core.ImageProxy
import java.io.ByteArrayOutputStream

/** A JPEG of the frame (NV21 through YuvImage). */
internal fun jpeg(img: ImageProxy): ByteArray {
    val w = img.width
    val h = img.height
    val nv21 = ByteArray(w * h * 3 / 2)
    val y = img.planes[0]
    val yb = y.buffer
    for (r in 0 until h) {
        yb.position(r * y.rowStride)
        yb.get(nv21, r * w, w)
    }
    val u = img.planes[1]
    val v = img.planes[2]
    var o = w * h
    for (r in 0 until h / 2) {
        for (c in 0 until w / 2) {
            nv21[o++] = v.buffer.get(r * v.rowStride + c * v.pixelStride)
            nv21[o++] = u.buffer.get(r * u.rowStride + c * u.pixelStride)
        }
    }
    val out = ByteArrayOutputStream()
    YuvImage(nv21, ImageFormat.NV21, w, h, null).compressToJpeg(Rect(0, 0, w, h), 80, out)
    return out.toByteArray()
}
