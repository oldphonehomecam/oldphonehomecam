/* Signing in with the owner's password, picking a home inline, and joining without losing input. */
package app.homecam.pages.setup

import android.content.Context
import androidx.annotation.StringRes
import app.homecam.R
import app.homecam.actions.joinHome
import app.homecam.actions.reasonWords
import app.homecam.actions.signIn
import app.homecam.adapters.http.DisplayError
import app.homecam.adapters.http.Refused
import app.homecam.config.DEFAULT_SERVER
import app.homecam.models.Home
import app.homecam.models.Reason
import app.homecam.models.SignedIn
import app.homecam.pages.Screen
import app.homecam.services.cloudEndpoint
import kotlin.concurrent.thread

/** Formats a pairing or sign-in failure into the plain warning string shown inline. */
internal fun formatCloudError(ctx: Context, error: Throwable, @StringRes fallback: Int): String {
    val message = when (error) {
        is DisplayError -> ctx.getString(error.text, *error.args)
        is Refused -> reasonWords(ctx, error.reason)
        else -> ctx.getString(fallback)
    }
    return ctx.getString(R.string.setup_error_warning, message)
}

/** Once the home accepts this phone, [paired] gets the origin, endpoint, home id and name. */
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
            cloud.showError(ctx.getString(R.string.setup_password_required), markPassword = true)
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
        // Keep password intact until /api/join returns 200 OK so retries or picker cancel never erase it
        val homes = login.homes
        val preferred = pendingHome?.let { want -> homes.firstOrNull { it.id == want } }
        if (preferred != null) {
            pendingHome = null
            join(login, preferred)
        } else if (homes.size == 1) {
            join(login, homes[0])
        } else {
            cloud.signInWaits(null)
            cloud.pickHome(
                homes,
                onPick = { home -> join(login, home) },
                onCancel = { cloud.signInWaits(null) }
            )
        }
    }

    private fun failed(err: Throwable) {
        cloud.signInWaits(null)
        if (err is Refused && err.reason.code == Reason.CODE_NEEDED) {
            // Calm neutral Info banner inside password drawer — never a red error
            cloud.needCode = true
            cloud.showError(null)
            screen.refresh()
            cloud.code.requestFocus()
        } else {
            val badCode = err is Refused && err.reason.code == "wrong_code"
            val badPass = err is Refused && err.reason.code == "wrong_password"
            cloud.showError(
                formatCloudError(ctx, err, R.string.setup_sign_in_failed),
                markPassword = badPass,
                markCode = badCode
            )
        }
    }

    private fun join(login: SignedIn, home: Home) {
        cloud.showError(null)
        cloud.signInWaits(R.string.setup_pairing)
        thread {
            val r = runCatching { joinHome(ctx, login.server, login.cookie, home) }
            ctx.runOnUiThread {
                cloud.signInWaits(null)
                r.onSuccess {
                    cloud.clearSecrets()
                    paired(login.server, cloudEndpoint(login.server, home.id), home.id, home.name)
                }.onFailure {
                    cloud.showError(formatCloudError(ctx, it, R.string.setup_pair_failed))
                }
            }
        }
    }
}
