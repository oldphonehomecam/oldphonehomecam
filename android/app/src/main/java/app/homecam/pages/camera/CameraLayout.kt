/* Where the Camera tab's parts go: the picture above the rest, or beside it when the phone lies on its side. */
package app.homecam.pages.camera

import android.content.res.Configuration
import android.view.View
import android.view.ViewGroup
import android.widget.LinearLayout
import android.widget.ScrollView
import app.homecam.components.Ui

/** [stage] is the picture; the [parts], from the title down, scroll. */
class CameraLayout(private val ui: Ui, private val stage: View, parts: List<View>) {
    private val column = ui.column().apply {
        setPadding(ui.dp(8), ui.dp(4), ui.dp(16), ui.dp(24))
        val (title, lead) = parts
        addView(title)
        addView(lead, ui.gap(top = 2))
        for (part in parts.drop(2)) addView(part, ui.gap(top = 8))
    }
    private val scroll = ScrollView(ui.ctx).apply {
        isFillViewport = true
        addView(column)
    }
    val view = LinearLayout(ui.ctx).apply {
        setBackgroundColor(ui.bg)
        addView(stage)
        addView(scroll)
    }

    init {
        arrange()
    }

    fun arrange() {
        val standing = ui.ctx.resources.configuration.orientation == Configuration.ORIENTATION_PORTRAIT
        val fill = ViewGroup.LayoutParams.MATCH_PARENT
        view.orientation = if (standing) LinearLayout.VERTICAL else LinearLayout.HORIZONTAL
        stage.layoutParams = if (standing) {
            LinearLayout.LayoutParams(fill, 0, 1f).apply { setMargins(ui.dp(16), ui.dp(12), ui.dp(16), ui.dp(8)) }
        } else {
            LinearLayout.LayoutParams(0, fill, 1.2f).apply { setMargins(ui.dp(16), ui.dp(12), ui.dp(8), ui.dp(12)) }
        }
        scroll.layoutParams =
            if (standing) LinearLayout.LayoutParams(fill, 0, 1.3f) else LinearLayout.LayoutParams(0, fill, 1f)
        scroll.setPadding(if (standing) ui.dp(8) else 0, 0, 0, 0)
    }
}
