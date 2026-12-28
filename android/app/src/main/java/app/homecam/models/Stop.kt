/* Why the camera is off. */
package app.homecam.models

import org.json.JSONException
import org.json.JSONObject

/** As the core says it (crates/recorder, Stopped) or the app, and as it's kept on the phone. */
data class Stop(val why: Why, val detail: String = "") {
    enum class Why(val code: String) {
        Person("person"),

        /** it was started again somewhere else */
        Replaced("replaced"),

        /** the owner removed it from the home */
        Removed("removed"),
        Storage("storage"),
        Encoder("encoder"),
        Updated("updated"),
        Restarted("restarted"),
        Killed("killed"),

        /** Android started it again, without the camera */
        NoPermission("no_permission"),
        NotStarted("not_started")
    }

    override fun toString() = JSONObject().put("code", why.code).put("detail", detail).toString()

    companion object {
        fun of(json: JSONObject): Stop {
            val code = json.optString("code")
            val why = Why.entries.firstOrNull { it.code == code } ?: return Stop(Why.NotStarted, code)
            return Stop(why, json.optString("detail"))
        }

        /** From what [toString] made; null when there's none. */
        fun of(text: String?): Stop? = try {
            text?.let { of(JSONObject(it)) }
        } catch (_: JSONException) {
            null
        }
    }
}
