/* The phone's cameras, on its back and on its front, and which one to use. */
package app.homecam.adapters.camera

import androidx.camera.core.CameraSelector
import androidx.camera.lifecycle.ProcessCameraProvider

/** The phone's cameras: on its back, on its front. */
class Lenses(prov: ProcessCameraProvider) {
    private val back = prov.hasCamera(CameraSelector.DEFAULT_BACK_CAMERA)
    private val front = prov.hasCamera(CameraSelector.DEFAULT_FRONT_CAMERA)
    val count = listOf(back, front).count { it }

    /** The front one when it's [wanted] or the only one. */
    internal fun choose(wanted: Boolean): CameraSelector = lens(front = (wanted && front) || !back)
}

internal fun lens(front: Boolean): CameraSelector =
    if (front) CameraSelector.DEFAULT_FRONT_CAMERA else CameraSelector.DEFAULT_BACK_CAMERA
