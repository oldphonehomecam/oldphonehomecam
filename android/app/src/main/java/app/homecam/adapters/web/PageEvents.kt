/* What a web page does that its panel must know. */
package app.homecam.adapters.web

import android.view.View
import android.webkit.WebChromeClient

/** What happens on the page, for whoever shows it. */
interface PageEvents {
    /** the server whose pages are open now */
    val allowedHost: String

    fun loading(percent: Int)

    fun loaded(path: String?)

    fun notLoaded(why: CharSequence?)

    fun openCamera(homeId: String?)

    fun showFull(video: View, closed: WebChromeClient.CustomViewCallback)

    fun leaveFull(): Boolean
}
