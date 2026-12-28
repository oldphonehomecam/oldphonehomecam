/* The camera while nothing records: its picture on the screen, and maybe its frames for a QR code. */
package app.homecam.adapters.camera

import androidx.camera.core.ImageAnalysis
import androidx.camera.core.Preview
import androidx.camera.lifecycle.ProcessCameraProvider
import androidx.lifecycle.LifecycleOwner

/**
 * Shows what the [front] or back camera of [lenses] sees on [surface] while [owner] is open; [frames] too,
 * when given.
 */
fun ProcessCameraProvider.show(
    owner: LifecycleOwner,
    lenses: Lenses,
    front: Boolean,
    surface: Preview.SurfaceProvider,
    frames: (() -> ImageAnalysis)?
) {
    val selector = lenses.choose(front)
    val prev = Preview.Builder().build().also { it.surfaceProvider = surface }
    unbindAll()
    if (frames != null) {
        bindToLifecycle(owner, selector, prev, frames())
    } else {
        bindToLifecycle(owner, selector, prev)
    }
}
