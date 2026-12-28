/* The addresses a camera tries to reach its home at, kept as one text with spaces between. */
package app.homecam.services

/** Direct cloud WebSocket endpoint accepted by `recorder::link`. */
fun cloudEndpoint(server: String, homeId: String): String = "${server.trimEnd('/')}/ws/camera?home_id=$homeId"

/** Every address in [list] once, in order. */
fun addresses(list: List<String>): String =
    list.flatMap { it.split(' ') }.filter { it.isNotBlank() }.distinct().joinToString(" ")

private fun named(a: String): Boolean =
    a.startsWith("https://") && a.removePrefix("https://").substringBefore(':').any { it.isLetter() }

/** The home computer's HTTPS address by name first, when it has one, then [a]. */
fun secureFirst(secure: String, a: String): String = addresses(listOfNotNull(secure.takeIf { named(it) }, a))

/** The address as a person types it, with `http://` when they left it out. */
fun typedAddress(text: String): String =
    text.trim().let { if (it.isEmpty() || it.startsWith("http")) it else "http://$it" }

/** Of the [saved] addresses, the one a person would have typed. */
fun addressToEdit(saved: String): String =
    saved.split(' ').firstOrNull { !it.contains("/ws/camera") && !it.startsWith("https://") } ?: ""
