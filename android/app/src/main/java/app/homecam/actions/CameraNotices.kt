/* Orthogonal alerts for a running camera (Band already shows blind, refused, waiting, and away). */
package app.homecam.actions

import android.content.Context
import app.homecam.R
import app.homecam.models.Notice
import app.homecam.models.Outbox
import app.homecam.models.Power
import app.homecam.models.Tone

private const val OUTBOX_FULL_BYTES = 2_000_000_000L

/** Warns once waiting videos reach 2 GB and the oldest ones begin to be dropped (10-redesign §7). */
internal fun outboxNotice(ctx: Context, o: Outbox): Notice? = if (o.bytes >= OUTBOX_FULL_BYTES) {
    Notice(Tone.Warn, ctx.getString(R.string.outbox_full), ctx.getString(R.string.outbox_full_help))
} else {
    null
}

/** One power notice at a time: low battery, then heat, then on battery. */
internal fun powerNotice(ctx: Context, p: Power): Notice? {
    val pct = p.battery ?: -1
    return when {
        pct in 0..19 && p.charging != true -> Notice(
            Tone.Warn,
            ctx.getString(R.string.power_low_battery, pct),
            ctx.getString(R.string.power_low_battery_help)
        )

        p.hot -> Notice(
            Tone.Warn,
            ctx.getString(R.string.power_hot),
            ctx.getString(R.string.power_hot_help)
        )

        p.saver -> Notice(
            Tone.Info,
            ctx.getString(R.string.power_saver),
            ctx.getString(R.string.power_saver_help)
        )

        else -> null
    }
}
