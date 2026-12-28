/* What can go wrong with the server. */
package app.homecam.adapters.http

import androidx.annotation.StringRes
import app.homecam.R
import app.homecam.models.Reason

/** What the app itself found, in words the person reads. */
class DisplayError(@StringRes val text: Int, vararg val args: Any) : IllegalStateException()

/** The server said no. */
class Refused(val reason: Reason) : IllegalStateException(reason.code)

internal fun responseError(status: Int, body: String): IllegalStateException =
    Reason.of(body)?.let(::Refused) ?: DisplayError(R.string.setup_server_status, status)
