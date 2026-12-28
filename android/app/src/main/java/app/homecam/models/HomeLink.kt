/* Where the link to the home computer is, read from the core's words. */
package app.homecam.models

sealed interface HomeLink {
    data object Connecting : HomeLink

    data object Waiting : HomeLink

    data object Away : HomeLink

    data class Refused(val why: String) : HomeLink

    data class In(val home: String) : HomeLink

    companion object {
        fun of(link: String): HomeLink = when {
            link.isEmpty() -> Connecting
            link.startsWith("connected to ") -> In(link.removePrefix("connected to "))
            link.startsWith("not connected") || link.startsWith("no address") -> Away
            link.contains("approv") -> Waiting
            else -> Refused(link.removePrefix("the home computer refused: "))
        }
    }
}
