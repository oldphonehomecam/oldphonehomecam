/* Signing in with the owner's password, choosing the home, and joining it. */
package app.homecam.pages.setup

import android.app.AlertDialog
import app.homecam.R
import app.homecam.actions.joinHome
import app.homecam.actions.signIn
import app.homecam.adapters.http.Refused
import app.homecam.config.DEFAULT_SERVER
import app.homecam.models.Home
import app.homecam.models.Reason
import app.homecam.models.SignedIn
import app.homecam.pages.Screen
import app.homecam.services.cloudEndpoint
import kotlin.concurrent.thread

/** Once the server let this phone in, [paired] gets the server, the camera's endpoint, and the home's id and name. */
class SignIn(
    private val screen: Screen,
    private val cloud: CloudBox,
    private val paired: (server: String, endpoint: String, homeId: String, homeName: String) -> Unit
) {
    private val ctx = screen.activity

    /** the home the person came from the web page for */
    var pendingHome: String? = null

    fun start() {
        val server = cloud.server.text.toString().ifBlank { DEFAULT_SERVER }
        val password = cloud.password.text.toString()
        val code = cloud.code.text.toString().trim()
        cloud.showError(null)
        if (password.isEmpty()) {
            cloud.showError(ctx.getString(R.string.setup_password_required))
            cloud.password.requestFocus()
            return
        }
        cloud.signInWaits(R.string.setup_signing_in)
        thread {
            val r = runCatching { signIn(server, password, code) }
            ctx.runOnUiThread { r.onSuccess { signedIn(it) }.onFailure { failed(it) } }
        }
    }

    private fun signedIn(login: SignedIn) {
        cloud.password.setText("")
        cloud.code.setText("")
        cloud.needCode = false
        val homes = login.homes
        val preferred = pendingHome?.let { want -> homes.firstOrNull { it.id == want } }
        if (preferred != null) {
            pendingHome = null
            join(login, preferred)
        } else if (homes.size == 1) {
            join(login, homes[0])
        } else {
            cloud.signInWaits(null)
            AlertDialog.Builder(ctx).setTitle(ctx.getString(R.string.setup_choose_home))
                .setItems(homes.map { it.name }.toTypedArray()) { _, i -> join(login, homes[i]) }
                .show()
        }
    }

    private fun failed(err: Throwable) {
        cloud.signInWaits(null)
        if (err is Refused && err.reason.code == Reason.CODE_NEEDED) {
            cloud.needCode = true
            screen.refresh()
            cloud.code.requestFocus()
            cloud.showError(ctx.getString(R.string.setup_code_required))
        } else {
            cloud.showError(err, R.string.setup_sign_in_failed)
        }
    }

    private fun join(login: SignedIn, home: Home) {
        cloud.signInWaits(R.string.setup_pairing)
        thread {
            val r = runCatching { joinHome(ctx, login.server, login.cookie, home) }
            ctx.runOnUiThread {
                cloud.signInWaits(null)
                r.onSuccess {
                    paired(login.server, cloudEndpoint(login.server, home.id), home.id, home.name)
                }.onFailure { cloud.showError(it, R.string.setup_pair_failed) }
            }
        }
    }
}
