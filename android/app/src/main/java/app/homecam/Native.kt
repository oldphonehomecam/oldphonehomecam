/* The door to the Rust core. It stays in this package: the core's functions carry its full name
   (Java_app_homecam_Native_...). */
package app.homecam

import java.nio.ByteBuffer

/** The Rust core (crates/recorder): recording, outbox, and the link to the home computer. */
// one function for each of the core's (Java_app_homecam_Native_...), with its arguments
@Suppress("TooManyFunctions", "LongParameterList")
object Native {
    init {
        System.loadLibrary("recorder")
    }

    /** `{"id", "name", "secure"}` of the home the home computer at [computer] (`http://host:port`) serves;
     *  `secure` is its HTTPS address by name (a real certificate), or null. */
    @JvmStatic external fun discover(computer: String): String

    @JvmStatic external fun cameraId(dir: String): String

    /** A running camera's handle. */
    @JvmStatic external fun start(dir: String, computer: String, homeId: String, name: String): Long

    @JvmStatic external fun stop(h: Long)

    /** A frame's Y plane; returns the JPEGs wanted of this frame (answer with [jpeg]). */
    @JvmStatic external fun gray(h: Long, tUs: Long, y: ByteBuffer, w: Int, ht: Int, stride: Int): LongArray

    @JvmStatic external fun jpeg(h: Long, ask: Long, bytes: ByteArray)

    /** The encoder's codec config (SPS and PPS): a new encoder of [w]×[ht] starts. */
    @JvmStatic external fun config(h: Long, config: ByteArray, w: Int, ht: Int)

    @JvmStatic external fun sample(h: Long, tUs: Long, data: ByteBuffer, off: Int, len: Int, key: Boolean)

    /** The home computer is at these addresses now (space-separated): used from the next try. */
    @JvmStatic external fun computers(h: Long, computer: String)

    /** The frames turn with the screen from now (the detector starts over). */
    @JvmStatic external fun turned(h: Long)

    /** [battery] percent or -1; [charging] 1, 0 or -1 (unknown). */
    @JvmStatic external fun power(h: Long, battery: Int, charging: Int, hot: Boolean)

    /** The next thing the owner says: the volume in percent, then the samples (16 kHz, one
     *  channel); null when nothing came for half a second. One plays at a time. */
    @JvmStatic external fun voice(h: Long): ShortArray?

    /** It plays now, or ([error] not empty) why it can't. */
    @JvmStatic external fun voiced(h: Long, error: String)

    /** JSON: link, recording, live, recordings, video, outbox [n, bytes], encode [height, fps], power, failed. */
    @JvmStatic external fun status(h: Long): String
}
