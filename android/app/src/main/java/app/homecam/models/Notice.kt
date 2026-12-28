/* Something the screen tells the person: how serious it is, a title and a line. */
package app.homecam.models

enum class Tone { Info, Warn, Danger }

data class Notice(val tone: Tone, val title: String, val line: String)
