/* What CameraX is asked for while recording: the frames' size and side, and the picture on screen. */
package app.homecam.adapters.camera

import android.util.Size
import androidx.camera.core.ImageAnalysis
import androidx.camera.core.Preview
import androidx.camera.core.resolutionselector.ResolutionSelector
import androidx.camera.core.resolutionselector.ResolutionStrategy

/** The camera's size nearest to a video [height] lines high. */
internal fun sizeFor(height: Int): ResolutionSelector {
    val size = when {
        height >= 1080 -> Size(1920, 1080)
        height >= 720 -> Size(1280, 720)
        else -> Size(854, 480)
    }
    return ResolutionSelector.Builder()
        .setResolutionStrategy(ResolutionStrategy(size, ResolutionStrategy.FALLBACK_RULE_CLOSEST_LOWER_THEN_HIGHER))
        .build()
}

internal fun framesToRecord(size: ResolutionSelector, turned: Int): ImageAnalysis = ImageAnalysis.Builder()
    .setResolutionSelector(size)
    .setBackpressureStrategy(ImageAnalysis.STRATEGY_KEEP_ONLY_LATEST)
    .setOutputImageFormat(ImageAnalysis.OUTPUT_IMAGE_FORMAT_YUV_420_888)
    // CameraX turns the frames to the screen's side, so what is recorded is upright
    .setOutputImageRotationEnabled(true)
    .setTargetRotation(turned)
    .build()

internal fun pictureOnScreen(size: ResolutionSelector, turned: Int, on: Preview.SurfaceProvider): Preview =
    Preview.Builder().setResolutionSelector(size).setTargetRotation(turned).build().also { it.surfaceProvider = on }
