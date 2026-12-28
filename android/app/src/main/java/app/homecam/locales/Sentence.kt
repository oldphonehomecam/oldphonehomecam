/* Words that come from elsewhere, written as a sentence. */
package app.homecam.locales

/** First letter up, a full stop at the end. */
fun sentence(s: String): String {
    val t = s.trim().replaceFirstChar { it.uppercase() }
    return if (t.isEmpty() || t.endsWith(".")) t else "$t."
}
