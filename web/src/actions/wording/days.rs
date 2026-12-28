//! A day in words: "Today", "Yesterday", its date.

use crate::actions::wording::dates::day_words;
use crate::adapters::home_clock::{DAY, clock, midnight};
use crate::locales::w;
use domain::Ms;

/// "Tuesday 22 December": a day's title; "Today", "Yesterday".
pub(crate) fn page_day_title(day: Ms, tz: &str, now: Ms) -> String {
    day_title(day, tz, now, false)
}

pub(crate) enum RelativeDay {
    Today,
    Yesterday,
    Earlier,
}

pub(crate) fn relative_day(day: Ms, tz: &str, now: Ms) -> RelativeDay {
    let today = midnight(now, tz);
    if day >= today {
        RelativeDay::Today
    } else if day >= midnight(today - DAY / 2, tz) {
        RelativeDay::Yesterday
    } else {
        RelativeDay::Earlier
    }
}

/// A title uses long weekday and month names. Login copy uses its own relative-day forms.
pub(crate) fn day_title(day: Ms, tz: &str, now: Ms, in_sentence: bool) -> String {
    match relative_day(day, tz, now) {
        RelativeDay::Today => if in_sentence {
            w().dates.date_today_inline
        } else {
            w().dates.date_today
        }
        .into(),
        RelativeDay::Yesterday => if in_sentence {
            w().dates.date_yesterday_inline
        } else {
            w().dates.date_yesterday
        }
        .into(),
        RelativeDay::Earlier => {
            let c = clock(day, tz);
            day_words(c, true, c[0] != clock(now, tz)[0])
        }
    }
}

/// "Today", "Yesterday", "Sat 12 Dec", "Fri 12 Dec 2025" (the year when not this one).
pub(crate) fn day_label(day: Ms, tz: &str, now: Ms, dated: bool) -> String {
    if !dated {
        match relative_day(day, tz, now) {
            RelativeDay::Today => return w().dates.date_today.into(),
            RelativeDay::Yesterday => return w().dates.date_yesterday.into(),
            RelativeDay::Earlier => {}
        }
    }
    let c = clock(day, tz);
    day_words(c, false, c[0] != clock(now, tz)[0])
}
