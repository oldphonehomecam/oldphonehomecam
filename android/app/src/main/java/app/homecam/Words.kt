package app.homecam

import android.content.Context
import org.json.JSONObject

/**
 * What the camera says, from the Rust core's status (JSON): the same states and words as the
 * browser's camera page (docs/design/04-camera.md), for the screen and the notification.
 */
object Words {
    /** Where the link to the home computer is. */
    sealed interface Conn {
        data object Connecting : Conn

        data object Waiting : Conn

        data object Away : Conn

        data class Refused(val why: String) : Conn

        data class In(val home: String) : Conn
    }

    data class Notice(val tone: Ui.Tone, val title: String, val line: String)

    /** The status, read for people. */
    class Shown(ctx: Context, s: JSONObject, name: String) {
        val conn: Conn = conn(s.optString("link"))
        val recording = s.optBoolean("recording")
        val live = s.optBoolean("live")
        private val videos = s.optInt("recordings")

        /** another app holds the camera: nothing is recorded */
        val blind = s.optBoolean("blind")
        val headline = ctx.getString(
            when {
                blind -> R.string.camera_paused
                recording -> R.string.camera_recording_video
                else -> R.string.camera_on
            }
        )
        val sub = if (blind) {
            ctx.getString(R.string.camera_in_use)
        } else {
            when (conn) {
                Conn.Connecting -> ctx.getString(R.string.camera_connecting)

                Conn.Waiting -> ctx.getString(R.string.camera_waiting)

                Conn.Away, is Conn.Refused -> ctx.getString(R.string.camera_videos_wait)

                is Conn.In -> when {
                    live -> ctx.getString(R.string.camera_watching_live)
                    recording -> ctx.getString(R.string.camera_movement)
                    else -> ctx.getString(R.string.camera_waiting_for_movement)
                }
            }
        }
        val notices: List<Notice> = buildList {
            if (blind) add(Notice(Ui.Tone.Warn, ctx.getString(R.string.camera_in_use), ctx.getString(R.string.camera_in_use_help)))
            when (conn) {
                Conn.Waiting -> add(
                    Notice(
                        Ui.Tone.Warn,
                        ctx.getString(R.string.camera_waiting_for_owner, name),
                        ctx.getString(R.string.camera_waiting_help)
                    )
                )

                Conn.Away -> add(
                    Notice(Ui.Tone.Warn, ctx.getString(R.string.camera_home_away), ctx.getString(R.string.camera_home_away_help))
                )

                is Conn.Refused -> add(Notice(Ui.Tone.Danger, ctx.getString(R.string.camera_home_refused), sentence(conn.why)))

                else -> {}
            }
            power(ctx, s.optJSONObject("power"))?.let { add(it) }
        }
        val details: List<Pair<String, String>> = listOf(
            ctx.getString(R.string.details_home) to when (conn) {
                Conn.Connecting -> ctx.getString(R.string.camera_connecting)
                Conn.Waiting -> ctx.getString(R.string.details_waiting)
                Conn.Away -> ctx.getString(R.string.details_retrying)
                is Conn.Refused -> ctx.getString(R.string.details_refused)
                is Conn.In -> ctx.getString(R.string.details_sending_to, conn.home)
            },
            ctx.resources.getQuantityString(R.plurals.details_videos, videos) to videos.toString(),
            ctx.getString(R.string.details_outbox) to
                s.optJSONArray("outbox").let { o ->
                    if (o == null ||
                        o.getInt(0) == 0
                    ) {
                        ctx.getString(R.string.details_outbox_empty)
                    } else {
                        ctx.getString(R.string.details_outbox_size, o.getLong(1) / 1e6)
                    }
                },
            ctx.getString(R.string.details_picture) to
                s.optString("video").replace("×", " × ").ifEmpty { ctx.getString(R.string.details_picture_starting) },
            ctx.getString(R.string.details_power) to powerLine(ctx, s.optJSONObject("power")),
            ctx.getString(R.string.details_camera_id) to s.optString("camera")
        )
    }

    fun conn(link: String): Conn = when {
        link.isEmpty() -> Conn.Connecting
        link.startsWith("connected to ") -> Conn.In(link.removePrefix("connected to "))
        link.startsWith("not connected") || link.startsWith("no address") -> Conn.Away
        link.contains("approv") -> Conn.Waiting
        else -> Conn.Refused(link.removePrefix("the home computer refused: "))
    }

    /** One power notice at a time: low battery, then heat, then on battery. */
    private fun power(ctx: Context, p: JSONObject?): Notice? {
        p ?: return null
        val pct = if (p.isNull("battery")) -1 else p.optInt("battery", -1)
        val charging = p.optBoolean("charging")
        return when {
            pct in 0..19 && !charging -> Notice(
                Ui.Tone.Warn,
                ctx.getString(R.string.power_low_battery, pct),
                ctx.getString(R.string.power_low_battery_help)
            )

            p.optBoolean("hot") -> Notice(Ui.Tone.Warn, ctx.getString(R.string.power_hot), ctx.getString(R.string.power_hot_help))

            p.optBoolean("saver") -> Notice(Ui.Tone.Info, ctx.getString(R.string.power_saver), ctx.getString(R.string.power_saver_help))

            else -> null
        }
    }

    private fun powerLine(ctx: Context, p: JSONObject?): String {
        val hot = p?.optBoolean("hot") == true
        val saver = p?.optBoolean("saver") == true
        if (p == null || p.isNull("battery")) {
            return ctx.getString(
                when {
                    hot && saver -> R.string.power_details_hot_saver
                    hot -> R.string.power_details_hot
                    saver -> R.string.power_details_saver
                    else -> R.string.power_details_unknown
                }
            )
        }
        val charging = p.optBoolean("charging")
        val label = when {
            charging && hot && saver -> R.string.power_details_charging_hot_saver
            charging && hot -> R.string.power_details_charging_hot
            charging && saver -> R.string.power_details_charging_saver
            charging -> R.string.power_details_charging
            hot && saver -> R.string.power_details_battery_hot_saver
            hot -> R.string.power_details_battery_hot
            saver -> R.string.power_details_battery_saver
            else -> R.string.power_details_battery
        }
        return ctx.getString(label, p.getInt("battery"))
    }

    /** Why the camera stopped by itself, from the core's reason. */
    fun stopped(ctx: Context, failed: String): String = when {
        failed.contains("started again somewhere else") -> ctx.getString(R.string.camera_stopped_replaced)

        failed == "update" -> ctx.getString(R.string.camera_stopped_update)

        failed == "restart" -> ctx.getString(R.string.camera_stopped_restart)

        failed == "killed" -> ctx.getString(R.string.camera_stopped_android)

        // Recognize the reason already stored by older Android builds too.
        failed == "camera_permission_lost" || failed == "Android stopped it and didn't let it use the camera again." ->
            ctx.getString(R.string.camera_stopped_permission)

        failed.contains("removed this camera") -> ctx.getString(R.string.camera_stopped_removed)

        failed.startsWith("storage:") -> ctx.getString(R.string.camera_stopped_storage, failed.substringAfter(':').trim())

        failed.contains("encoder") -> ctx.getString(R.string.camera_stopped_encoder)

        failed.startsWith("start_failed:") || failed.startsWith("could not start:") ->
            ctx.getString(R.string.camera_stopped_start, failed.substringAfter(':').trim())

        else -> ctx.getString(R.string.camera_stopped_other, sentence(failed))
    }

    /** First letter up, a full stop at the end. */
    fun sentence(s: String): String {
        val t = s.trim().replaceFirstChar { it.uppercase() }
        return if (t.isEmpty() || t.endsWith(".")) t else "$t."
    }
}
