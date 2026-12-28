//! Which of a day's videos show, hour by hour.

use crate::models::day_list::{Group, Vid};
use std::collections::HashMap;

/// Pictures of an hour before "3 more".
pub(crate) const PICKS: usize = 3;

/// Today's newest are always shown, whatever their hour.
pub(crate) const NEWEST: usize = 6;

/// A day with no more than this shows them all, with no hours.
pub(crate) const FEW: usize = 12;

/// An hour opened whole shows this many at a time.
pub(crate) const WHOLE: usize = 60;

/// Which of an hour's videos stand for it: those that must, then each camera's best, then the best of
/// the rest; in order of time.
pub(crate) fn picks(hour: &[(usize, &Vid)], must: usize, most: usize) -> Vec<Vid> {
    if hour.len() <= most {
        return hour.iter().map(|(_, v)| (*v).clone()).collect();
    }
    let mut best: Vec<&(usize, &Vid)> = hour.iter().collect();
    best.sort_by(|a, b| {
        (b.1.p.open, b.1.p.worth())
            .partial_cmp(&(a.1.p.open, a.1.p.worth()))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut taken: Vec<usize> = hour.iter().filter(|(i, _)| *i < must).map(|(i, _)| *i).collect();
    for once in [true, false] {
        for (i, v) in &best {
            if taken.len() >= most {
                break;
            }
            let again = hour.iter().any(|(j, w)| taken.contains(j) && w.p.camera == v.p.camera);
            if !taken.contains(i) && (!once || !again) {
                taken.push(*i);
            }
        }
    }
    hour.iter()
        .filter(|(i, _)| taken.contains(i))
        .map(|(_, v)| (*v).clone())
        .collect()
}

/// The list as it shows: by hour, `picks` of each, the hours in `whole` whole. `newest`: this many of
/// the first are always there.
pub(crate) fn groups(v: &[Vid], whole: &HashMap<usize, usize>, newest: usize) -> Vec<Group> {
    if v.len() <= FEW {
        return if v.is_empty() {
            vec![]
        } else {
            vec![Group {
                hour: None,
                shown: v.to_vec(),
                more: 0,
            }]
        };
    }
    let mut out: Vec<Group> = vec![];
    let all: Vec<(usize, &Vid)> = v.iter().enumerate().collect();
    for hour in all.chunk_by(|a, b| a.1.hour == b.1.hour) {
        let h = hour[0].1.hour;
        let shown = match whole.get(&h) {
            Some(&n) => hour.iter().take(n).map(|(_, v)| (*v).clone()).collect(),
            None => picks(hour, newest, PICKS),
        };
        out.push(Group {
            hour: Some(h),
            more: hour.len() - shown.len(),
            shown,
        });
    }
    out
}
