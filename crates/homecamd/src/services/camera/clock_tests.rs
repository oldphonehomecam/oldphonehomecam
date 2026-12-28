//! Times stay even, and never go back.

use crate::services::camera::clock::Clock;

#[test]
fn bursts_do_not_shake_the_times() {
    let mut c = Clock::default();
    // 15 a second for an hour, on a clock 100 ppm slow, arriving 5 at a time, 40 to 100 ms late
    let (mut last, mut worst) = (None::<i64>, 0i64);
    for n in 0..54_000i64 {
        let made = n * 66_667;
        let came = (n / 5 * 5 + 4) * 66_667 + made / 10_000 + 40_000 + (n / 5 * 7919) % 60_000;
        let t = c.ours(made + 123_456_789, came);
        if let Some(l) = last.filter(|_| n > 100) {
            worst = worst.max((t - l - 66_667).abs());
        }
        last = Some(t);
        if n > 100 {
            assert!(
                (-50_000..500_000).contains(&(came - t)),
                "frame {n}: {} µs behind",
                came - t
            );
        }
    }
    assert!(worst < 30_000, "{worst} µs uneven");
}

#[test]
fn a_camera_that_starts_over_goes_on_from_now() {
    let mut c = Clock::default();
    assert_eq!(c.ours(900_000_000, 1_000_000), 1_000_000);
    let t = c.ours(0, 1_066_000);
    assert_eq!(t, 1_066_000);
    // never back
    assert!(c.ours(1, 1_066_001) > t);
}
