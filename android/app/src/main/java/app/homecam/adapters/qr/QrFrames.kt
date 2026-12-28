/* Looks for a pairing QR code in the camera's frames. */
package app.homecam.adapters.qr

import androidx.camera.core.ImageAnalysis
import androidx.camera.core.ImageProxy
import app.homecam.models.PairQr
import com.google.zxing.BinaryBitmap
import com.google.zxing.PlanarYUVLuminanceSource
import com.google.zxing.common.HybridBinarizer
import com.google.zxing.qrcode.QRCodeReader

/** Calls [onCode] on the frames' thread for each code read while a code is [wanted]. */
class QrFrames(private val wanted: () -> Boolean, private val onCode: (PairQr) -> Unit) : ImageAnalysis.Analyzer {
    private val reader = QRCodeReader()

    override fun analyze(image: ImageProxy) {
        try {
            if (!wanted()) return
            val source =
                PlanarYUVLuminanceSource(
                    brightness(image),
                    image.width,
                    image.height,
                    0,
                    0,
                    image.width,
                    image.height,
                    false
                )
            val result = runCatching { reader.decode(BinaryBitmap(HybridBinarizer(source))) }.getOrNull() ?: return
            onCode(pairingCode(result.text) ?: return)
        } finally {
            reader.reset()
            image.close()
        }
    }

    /** The frame's Y plane without the padding at the end of its rows. */
    private fun brightness(image: ImageProxy): ByteArray {
        val yPlane = image.planes[0]
        val buf = yPlane.buffer
        val data = ByteArray(buf.remaining())
        buf.get(data)
        val stride = yPlane.rowStride
        val w = image.width
        val h = image.height
        if (stride == w) return data
        return ByteArray(w * h).also { out ->
            for (r in 0 until h) System.arraycopy(data, r * stride, out, r * w, w)
        }
    }
}
