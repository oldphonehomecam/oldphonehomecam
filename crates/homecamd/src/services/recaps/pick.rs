//! Which recordings a recap shows.

use domain::Recording;

/// a recording close to one already chosen counts less, within this
pub(crate) const SPREAD_MS: f64 = 15.0 * 60_000.0;

/// The `n` best recordings, spread over the day, in time order.
pub(crate) fn pick(moving: &[Recording], n: usize) -> Vec<Recording> {
    let mut left: Vec<&Recording> = moving.iter().collect();
    let mut chosen: Vec<&Recording> = vec![];
    while !left.is_empty() && chosen.len() < n {
        let value = |p: &Recording| {
            let near = chosen
                .iter()
                .map(|c| (p.start - c.start).abs() as f64)
                .fold(SPREAD_MS, f64::min);
            p.worth() * (0.25 + 0.75 * (near / SPREAD_MS).min(1.0))
        };
        let best = (0..left.len())
            .max_by(|&a, &b| value(left[a]).total_cmp(&value(left[b])))
            .expect("left is not empty");
        chosen.push(left.remove(best));
    }
    let mut out: Vec<Recording> = chosen.into_iter().cloned().collect();
    out.sort_by_key(|p| p.start);
    out
}

/// `n` items spread evenly over `v` (all if fewer).
pub(crate) fn spread<T: Clone>(v: &[T], n: usize) -> Vec<T> {
    if v.len() <= n {
        return v.to_vec();
    }
    (0..n).map(|i| v[i * (v.len() - 1) / (n - 1).max(1)].clone()).collect()
}
