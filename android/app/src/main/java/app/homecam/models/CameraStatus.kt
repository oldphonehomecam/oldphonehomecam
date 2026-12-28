/* A running camera in a few facts, as the core says them once a second (crates/recorder, Status). */
package app.homecam.models

import org.json.JSONObject

/** How the owner says the camera stands, seen from behind it (crates/domain, Orientation). */
enum class Orientation(val code: String) {
    Up("up"),

    /** lying on its left side (its top to the left) */
    Left("left"),

    /** lying on its right side (its top to the right) */
    Right("right"),
    Down("down")
}

/** The phone's battery and heat, as the core last heard them (crates/domain, Power). */
data class Power(
    /** percent, if the phone tells */
    val battery: Int? = null,
    /** null: the phone doesn't tell */
    val charging: Boolean? = null,
    /** under heat or load pressure */
    val hot: Boolean = false,
    /** recording at lower quality to save battery or cool down */
    val saver: Boolean = false
)

/** What still waits to be sent home. */
data class Outbox(val pieces: Int = 0, val bytes: Long = 0)

/** `Native.status`, read once. A field the core didn't send has its default. */
data class CameraStatus(
    val camera: String = "",
    val link: HomeLink = HomeLink.Connecting,
    /** what it sends its home is encrypted (or never leaves this phone) */
    val encrypted: Boolean = false,
    val recording: Boolean = false,
    /** someone watches */
    val live: Boolean = false,
    val recordings: Int = 0,
    /** "1280×720", once the encoder said; else empty */
    val video: String = "",
    val outbox: Outbox = Outbox(),
    /** what the encoder should make: height, frames a second; (0, 0) before the core says */
    val encode: Pair<Int, Int> = Pair(0, 0),
    val power: Power = Power(),
    /** why it stopped by itself; null while it runs */
    val failed: Stop? = null,
    /** null: as the phone's motion sensor says */
    val orientation: Orientation? = null,
    /** the app's own, not the core's: another app holds the camera, nothing is recorded */
    val blind: Boolean = false
) {
    companion object {
        /** Before the core said anything. */
        val NONE = CameraStatus()

        fun of(text: String): CameraStatus = of(JSONObject(text))

        fun of(s: JSONObject) = CameraStatus(
            camera = s.optString("camera"),
            link = HomeLink.of(s.optJSONObject("link")),
            encrypted = s.optBoolean("encrypted"),
            recording = s.optBoolean("recording"),
            live = s.optBoolean("live"),
            recordings = s.optInt("recordings"),
            video = s.optString("video"),
            outbox = s.optJSONArray("outbox")?.let { Outbox(it.optInt(0), it.optLong(1)) } ?: Outbox(),
            encode = s.optJSONArray("encode")?.let { Pair(it.optInt(0), it.optInt(1)) } ?: Pair(0, 0),
            power = s.optJSONObject("power")?.let(::power) ?: Power(),
            failed = s.optJSONObject("failed")?.let { Stop.of(it) },
            orientation = word(s, "orientation")?.let { w -> Orientation.entries.firstOrNull { it.code == w } }
        )

        private fun power(p: JSONObject) = Power(
            battery = if (p.isNull("battery")) null else p.optInt("battery"),
            charging = if (p.isNull("charging")) null else p.optBoolean("charging"),
            hot = p.optBoolean("hot"),
            saver = p.optBoolean("saver")
        )

        /** null when it's missing or null */
        private fun word(s: JSONObject, key: String): String? = if (s.isNull(key)) null else s.optString(key)
    }
}
