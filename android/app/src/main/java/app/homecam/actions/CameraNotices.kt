/* What is wrong with a running camera, as notices for its screen. */
package app.homecam.actions

import android.content.Context
import app.homecam.R
import app.homecam.models.HomeLink
import app.homecam.models.Notice
import app.homecam.models.Tone
import org.json.JSONObject

internal fun blindNotice(ctx: Context) =
    Notice(Tone.Warn, ctx.getString(R.string.camera_in_use), ctx.getString(R.string.camera_in_use_help))

/** About the link to the home; null when it's there, or being made. */
internal fun linkNotice(ctx: Context, link: HomeLink, name: String): Notice? = when (link) {
    HomeLink.Waiting -> Notice(
        Tone.Warn,
        ctx.getString(R.string.camera_waiting_for_owner, name),
        ctx.getString(R.string.camera_waiting_help)
    )

    HomeLink.Away -> Notice(
        Tone.Warn,
        ctx.getString(R.string.camera_home_away),
        ctx.getString(R.string.camera_home_away_help)
    )

    is HomeLink.Refused -> Notice(
        Tone.Danger,
        ctx.getString(R.string.camera_home_refused),
        reasonWords(ctx, link.reason)
    )

    else -> null
}

/** One power notice at a time: low battery, then heat, then on battery. */
internal fun powerNotice(ctx: Context, p: JSONObject?): Notice? {
    p ?: return null
    val pct = if (p.isNull("battery")) -1 else p.optInt("battery", -1)
    val charging = p.optBoolean("charging")
    return when {
        pct in 0..19 && !charging -> Notice(
            Tone.Warn,
            ctx.getString(R.string.power_low_battery, pct),
            ctx.getString(R.string.power_low_battery_help)
        )

        p.optBoolean("hot") -> Notice(
            Tone.Warn,
            ctx.getString(R.string.power_hot),
            ctx.getString(R.string.power_hot_help)
        )

        p.optBoolean("saver") -> Notice(
            Tone.Info,
            ctx.getString(R.string.power_saver),
            ctx.getString(R.string.power_saver_help)
        )

        else -> null
    }
}
