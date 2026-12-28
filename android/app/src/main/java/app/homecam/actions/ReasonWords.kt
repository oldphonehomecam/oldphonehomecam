/* Why a home or its server refused this phone, as a sentence. */
package app.homecam.actions

import android.content.Context
import app.homecam.R
import app.homecam.models.Reason

/** Those a phone can get; any other says that it failed. */
private val words = mapOf(
    "other_version" to R.string.reason_other_version,
    "login_needed" to R.string.setup_login_again,
    "fresh_login_needed" to R.string.setup_login_again,
    "own_password_needed" to R.string.reason_own_password_needed,
    "suspended" to R.string.reason_suspended,
    "email_needed" to R.string.reason_email_needed,
    "wrong_password" to R.string.reason_wrong_password,
    Reason.CODE_NEEDED to R.string.setup_code_required,
    "wrong_code" to R.string.reason_wrong_code,
    "link_expired" to R.string.reason_link_expired,
    "no_such_home" to R.string.reason_no_such_home,
    "plan_needed" to R.string.reason_plan_needed,
    "home_offline" to R.string.reason_home_offline,
    "not_at_home" to R.string.reason_not_at_home,
    "camera_unproven" to R.string.reason_camera_unproven
)

fun reasonWords(ctx: Context, reason: Reason): String {
    val known = words[reason.code]
    return when {
        known != null -> ctx.getString(known)
        reason.code == "wait" -> ctx.resources.getQuantityString(R.plurals.reason_wait, reason.seconds, reason.seconds)
        reason.detail.isEmpty() -> ctx.getString(R.string.reason_failed)
        else -> ctx.getString(R.string.reason_failed_because, reason.detail)
    }
}
