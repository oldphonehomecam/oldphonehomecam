/* Why another program refused something: a code with its details, as it travels (crates/protocol, Reason). */
package app.homecam.models

import org.json.JSONException
import org.json.JSONObject

/** [detail]: what broke, for whoever looks after it; [seconds]: how long to wait. */
data class Reason(val code: String, val detail: String = "", val seconds: Int = 0) {
    companion object {
        const val CODE_NEEDED = "code_needed"

        fun of(json: JSONObject) = Reason(json.optString("code"), json.optString("detail"), json.optInt("seconds"))

        /** From a server's answer; null when it says no reason. */
        fun of(text: String): Reason? = try {
            of(JSONObject(text)).takeIf { it.code.isNotEmpty() }
        } catch (_: JSONException) {
            null
        }
    }
}
