/* Where the link to the home computer is, from the core's status (crates/recorder, LinkState). */
package app.homecam.models

import org.json.JSONObject

sealed interface HomeLink {
    data object Connecting : HomeLink

    data object Waiting : HomeLink

    data object Away : HomeLink

    data class Refused(val reason: Reason) : HomeLink

    data class In(val home: String) : HomeLink

    companion object {
        fun of(link: JSONObject?): HomeLink = when (link?.optString("state")) {
            "connected" -> In(link.optString("home"))
            "away" -> Away
            "waiting" -> Waiting
            "refused" -> Refused(Reason.of(link.getJSONObject("reason")))
            else -> Connecting
        }
    }
}
