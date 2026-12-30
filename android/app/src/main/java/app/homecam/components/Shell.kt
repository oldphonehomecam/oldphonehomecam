/* What holds the tabs and the bar, and how it fits the system's own bars. */
package app.homecam.components

import android.view.View
import android.view.ViewGroup
import android.view.Window
import android.widget.FrameLayout
import android.widget.LinearLayout
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.isVisible

/** The tabs' views on top of each other, and the bar below them, inside the system's own bars. */
fun Ui.shell(views: List<View>, bar: View, onImeChanged: (Boolean) -> Unit = {}): View {
    val content = FrameLayout(ctx).apply {
        setBackgroundColor(bg)
        for (view in views) addView(view, FrameLayout.LayoutParams(-1, -1))
    }
    val shell = LinearLayout(ctx).apply {
        orientation = LinearLayout.VERTICAL
        setBackgroundColor(bg)
        addView(content, LinearLayout.LayoutParams(-1, 0, 1f))
        addView(bar, LinearLayout.LayoutParams(-1, ViewGroup.LayoutParams.WRAP_CONTENT))
    }
    ViewCompat.setOnApplyWindowInsetsListener(shell) { v, insets ->
        val b =
            insets.getInsets(
                WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout() or
                    WindowInsetsCompat.Type.ime()
            )
        val ime = insets.isVisible(WindowInsetsCompat.Type.ime())
        // hide the bottom tab bar while the soft keyboard is up; extend its surface under gesture nav otherwise
        bar.isVisible = !ime
        bar.setPadding(0, 0, 0, if (ime) 0 else b.bottom)
        onImeChanged(ime)
        v.setPadding(b.left, b.top, b.right, if (ime) b.bottom else 0)
        insets
    }
    return shell
}

/** The system's bars over [shell] get the icons that stand out in this look. */
fun Ui.matchBars(window: Window, shell: View) {
    WindowCompat.getInsetsController(window, shell).apply {
        isAppearanceLightStatusBars = !dark
        isAppearanceLightNavigationBars = !dark
    }
}
