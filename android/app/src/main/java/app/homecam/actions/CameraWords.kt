/* What the camera says, from the core's status: for the screen and the notification. */
package app.homecam.actions

import android.content.Context
import app.homecam.R
import app.homecam.locales.powerLine
import app.homecam.models.HomeLink
import app.homecam.models.Notice
import org.json.JSONObject

/** The status (JSON), read for people: the same states and words as the browser's camera page
 *  (docs/design/04-camera.md). */
class CameraWords(ctx: Context, s: JSONObject, name: String) {
    val link: HomeLink = HomeLink.of(s.optJSONObject("link"))
    val recording = s.optBoolean("recording")
    val live = s.optBoolean("live")
    private val videos = s.optInt("recordings")

    /** another app holds the camera: nothing is recorded */
    private val blind = s.optBoolean("blind")
    val headline: String = ctx.getString(
        when {
            blind -> R.string.camera_paused
            recording -> R.string.camera_recording_video
            else -> R.string.camera_on
        }
    )
    val sub: String = ctx.getString(
        when {
            blind -> R.string.camera_in_use
            link is HomeLink.Connecting -> R.string.camera_connecting
            link is HomeLink.Waiting -> R.string.camera_waiting
            link is HomeLink.Away || link is HomeLink.Refused -> R.string.camera_videos_wait
            live -> R.string.camera_watching_live
            recording -> R.string.camera_movement
            else -> R.string.camera_waiting_for_movement
        }
    )
    val notices: List<Notice> = listOfNotNull(
        if (blind) blindNotice(ctx) else null,
        linkNotice(ctx, link, name),
        powerNotice(ctx, s.optJSONObject("power"))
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
        ctx.getString(R.string.details_outbox) to outbox(ctx, s),
        ctx.getString(R.string.details_picture) to
            s.optString("video").replace("×", " × ").ifEmpty { ctx.getString(R.string.details_picture_starting) },
        ctx.getString(R.string.details_power) to powerLine(ctx, s.optJSONObject("power")),
        ctx.getString(R.string.details_camera_id) to s.optString("camera")
    )

    private fun outbox(ctx: Context, s: JSONObject): String {
        val o = s.optJSONArray("outbox")
        if (o == null || o.getInt(0) == 0) return ctx.getString(R.string.details_outbox_empty)
        return ctx.getString(R.string.details_outbox_size, o.getLong(1) / 1e6)
    }
}
