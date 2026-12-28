//! One day in the home's timezone.

use domain::Ms;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::Timestamp;
use shared::Error;

/// One day in the home's timezone.
pub struct Day {
    pub date: Date,
    pub start: Ms,
    pub end: Ms,
    pub(crate) tz: TimeZone,
}

impl Day {
    pub fn of(date: Date, tz: &TimeZone) -> Result<Self, Error> {
        let at = |d: Date| -> Result<Ms, Error> { Ok(d.to_zoned(tz.clone())?.timestamp().as_millisecond()) };
        Ok(Self {
            date,
            start: at(date)?,
            end: at(date.tomorrow()?)?,
            tz: tz.clone(),
        })
    }

    pub(crate) fn clock(&self, ms: Ms) -> jiff::Zoned {
        Timestamp::from_millisecond(ms)
            .unwrap_or(Timestamp::UNIX_EPOCH)
            .to_zoned(self.tz.clone())
    }

    pub(crate) fn hhmm(&self, ms: Ms, hour12: bool) -> String {
        let t = self.clock(ms);
        domain::time_words(t.hour().unsigned_abs().into(), t.minute().unsigned_abs().into(), hour12)
    }
}
