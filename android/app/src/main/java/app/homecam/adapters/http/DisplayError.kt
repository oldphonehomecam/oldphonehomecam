/* What can go wrong with the server, in words the person reads. */
package app.homecam.adapters.http

import androidx.annotation.StringRes
import app.homecam.R

class DisplayError(@StringRes val text: Int, vararg val args: Any) : IllegalStateException()

/** The login needs the code from the authenticator app too. */
class CodeNeeded : IllegalStateException()

internal fun responseError(status: Int, body: String): IllegalStateException =
    if (body.isEmpty()) DisplayError(R.string.setup_server_status, status) else IllegalStateException(body)
