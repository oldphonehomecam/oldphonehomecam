/* What the camera says, from the core's status: for the screen and the notification. */
package app.homecam.actions

import android.content.Context
import app.homecam.R
import app.homecam.locales.powerLine
import app.homecam.models.CameraStatus
import app.homecam.models.HomeLink
import app.homecam.models.Notice
import app.homecam.models.Outbox

/** The status, read for people: the same states and words as the browser's camera page
 *  (docs/design/04-camera.md). Band shows link/blind/refused states once; notices carry orthogonal alerts. */
class CameraWords(ctx: Context, s: CameraStatus) {
    val link: HomeLink = s.link
    val recording = s.recording
    val live = s.live
    private val videos = s.recordings

    /** another app holds the camera or the home refused it: nothing is kept */
    val stopped = s.blind || s.link is HomeLink.Refused
    val inTheWay = !stopped && (link is HomeLink.Waiting || link is HomeLink.Away)
    val headline: String = ctx.getString(
        when {
            stopped -> R.string.camera_paused
            recording -> R.string.camera_recording_video
            else -> R.string.camera_on
        }
    )
    val sub: String = when {
        s.blind -> ctx.getString(R.string.camera_in_use)
        link is HomeLink.Refused -> reasonWords(ctx, link.reason)
        link is HomeLink.Connecting -> ctx.getString(R.string.camera_connecting)
        link is HomeLink.Waiting -> ctx.getString(R.string.camera_waiting)
        link is HomeLink.Away -> ctx.getString(R.string.camera_videos_wait)
        live -> ctx.getString(R.string.camera_watching_live)
        recording -> ctx.getString(R.string.camera_movement)
        else -> ctx.getString(R.string.camera_waiting_for_movement)
    }
    val notices: List<Notice> = listOfNotNull(
        outboxNotice(ctx, s.outbox),
        powerNotice(ctx, s.power)
    )
    val details: List<Pair<String, String>> = listOf(
        ctx.getString(R.string.details_home) to when (link) {
            HomeLink.Connecting -> ctx.getString(R.string.camera_connecting)
            HomeLink.Waiting -> ctx.getString(R.string.details_waiting)
            HomeLink.Away -> ctx.getString(R.string.details_retrying)
            is HomeLink.Refused -> ctx.getString(R.string.details_refused)
            is HomeLink.In -> ctx.getString(R.string.details_sending_to, link.home)
        },
        ctx.resources.getQuantityString(R.plurals.details_videos, videos) to videos.toString(),
        ctx.getString(R.string.details_outbox) to outbox(ctx, s.outbox),
        ctx.getString(R.string.details_picture) to
            s.video.replace("×", " × ").ifEmpty { ctx.getString(R.string.details_picture_starting) },
        ctx.getString(R.string.details_power) to
            powerLine(ctx, s.power.battery, s.power.charging == true, s.power.hot, s.power.saver),
        ctx.getString(R.string.details_camera_id) to s.camera
    )

    private fun outbox(ctx: Context, o: Outbox): String {
        if (o.pieces == 0) return ctx.getString(R.string.details_outbox_empty)
        return ctx.getString(R.string.details_outbox_size, o.bytes / 1e6)
    }
}
