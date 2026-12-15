package app.homecam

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
    class Shown(s: JSONObject, name: String) {
        val conn: Conn = conn(s.optString("link"))
        val recording = s.optBoolean("recording")
        val live = s.optBoolean("live")
        /** another app holds the camera: nothing is recorded */
        val blind = s.optBoolean("blind")
        val headline = if (blind) "Camera paused" else if (recording) "Recording a video" else "Camera on"
        val sub = if (blind) "Another app is using the camera." else when (conn) {
            Conn.Connecting -> "Connecting to the home computer…"
            Conn.Waiting -> "Waiting for approval. It records here meanwhile."
            Conn.Away, is Conn.Refused -> "Videos wait on this phone for now."
            is Conn.In -> when {
                live -> "Someone is watching live."
                recording -> "Something moved. It records until things are still."
                else -> "Records a video when something moves."
            }
        }
        val notices: List<Notice> = buildList {
            if (blind) add(Notice(Ui.Tone.Warn, "Another app is using the camera.", "Nothing is recorded until it lets go. homecam starts again by itself."))
            when (conn) {
                Conn.Waiting -> add(Notice(Ui.Tone.Warn, "Waiting for the owner to approve $name.", "The owner approves it on the home's page in homecam. Until then it records here and sends the videos later."))
                Conn.Away -> add(Notice(Ui.Tone.Warn, "Can't reach the home computer.", "It keeps recording here and sends the videos when it's back."))
                is Conn.Refused -> add(Notice(Ui.Tone.Danger, "The home computer refused this camera.", sentence(conn.why)))
                else -> {}
            }
            power(s.optJSONObject("power"))?.let { add(it) }
        }
        val details: List<Pair<String, String>> = listOf(
            "Home" to when (conn) {
                Conn.Connecting -> "Connecting…"
                Conn.Waiting -> "Waiting for the owner's approval"
                Conn.Away -> "Can't reach the home computer, trying again"
                is Conn.Refused -> "Refused"
                is Conn.In -> "Sending to ${conn.home}"
            },
            "Videos since it started" to s.optInt("periods").toString(),
            "Waiting to send" to s.optJSONArray("outbox").let { o -> if (o == null || o.getInt(0) == 0) "Nothing" else "%.1f MB".format(o.getLong(1) / 1e6) },
            "Picture" to s.optString("video").replace("×", " × ").ifEmpty { "Starting…" },
            "Power" to powerLine(s.optJSONObject("power")),
            "Camera id" to s.optString("camera"),
        )
    }

    fun conn(link: String): Conn = when {
        link.isEmpty() -> Conn.Connecting
        link.startsWith("connected to ") -> Conn.In(link.removePrefix("connected to "))
        link.startsWith("not connected") || link.startsWith("no address") -> Conn.Away
        link.contains("approv") -> Conn.Waiting
        else -> Conn.Refused(link.removePrefix("the agent refused: "))
    }

    /** One power notice at a time: low battery, then heat, then on battery. */
    private fun power(p: JSONObject?): Notice? {
        p ?: return null
        val pct = if (p.isNull("battery")) -1 else p.optInt("battery", -1)
        val charging = p.optBoolean("charging")
        return when {
            pct in 0..19 && !charging -> Notice(Ui.Tone.Warn, "The battery is low ($pct%).", "Plug it in: the camera stops when the battery runs out.")
            p.optBoolean("hot") -> Notice(Ui.Tone.Warn, "This phone is hot.", "It records at lower quality to cool down. Move it out of the sun or away from heat.")
            p.optBoolean("saver") -> Notice(Ui.Tone.Info, "On battery: it records at lower quality.", "Plug it in for full quality.")
            else -> null
        }
    }

    private fun powerLine(p: JSONObject?): String {
        p ?: return "Not known"
        val parts = buildList {
            if (!p.isNull("battery")) add("battery ${p.getInt("battery")}%" + if (p.optBoolean("charging")) ", charging" else "")
            if (p.optBoolean("hot")) add("hot")
            if (p.optBoolean("saver")) add("lower quality to save power")
        }
        return sentence(parts.joinToString(", ").ifEmpty { "not known" }).removeSuffix(".")
    }

    /** Why the camera stopped by itself, from the core's reason. */
    fun stopped(failed: String): String = when {
        failed.contains("started again somewhere else") -> "This camera was started again somewhere else."
        failed == "update" -> "It stopped when homecam was updated."
        failed == "restart" -> "It stopped when the phone restarted."
        failed == "killed" -> "Android stopped it."
        failed.contains("removed this camera") -> "The owner removed this camera from the home. Started again, it waits for the owner to approve it."
        failed.startsWith("storage:") -> "This phone couldn't save the videos (${failed.removePrefix("storage:").trim()})."
        failed.contains("encoder") -> "This phone's video encoder didn't work."
        failed.startsWith("could not start:") -> "It couldn't start (${failed.removePrefix("could not start:").trim()})."
        else -> sentence(failed)
    }

    /** First letter up, a full stop at the end. */
    fun sentence(s: String): String {
        val t = s.trim().replaceFirstChar { it.uppercase() }
        return if (t.isEmpty() || t.endsWith(".")) t else "$t."
    }
}
