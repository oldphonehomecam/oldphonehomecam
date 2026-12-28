//! Light changes are no movement.

use detect::W;

use crate::watch::{run, steady, FPS};

const STEP: usize = 100; // light changes happen at frame 100 (50 s), after the 15 s warm-up

fn no_motion(name: &str, light: &dyn Fn(usize, usize, usize) -> f32) {
    let s = run(300, light, &[], 2.0, 1.0);
    assert!(
        s.motion.is_empty(),
        "{name}: light change reported as motion: {:?}",
        s.motion
    );
}

#[test]
fn still_room_is_quiet() {
    no_motion("steady", &steady);
}

#[test]
fn lamp_on() {
    no_motion("lamp on x1.8", &|i, _, _| if i >= STEP { 1.8 } else { 1.0 });
}

#[test]
fn lamp_off() {
    no_motion("lamp off x0.35", &|i, _, _| if i >= STEP { 0.35 } else { 1.0 });
}

#[test]
fn sunset_fade() {
    no_motion("fade to 0.3", &|i, _, _| 1.0 - 0.7 * (i as f32 / 300.0));
}

#[test]
fn uneven_lamp() {
    no_motion("lamp lighting one side", &|i, x, _| {
        if i >= STEP {
            0.3 + 1.4 * x as f32 / W as f32
        } else {
            1.0
        }
    });
}

#[test]
fn exposure_pumping() {
    no_motion("gain +-25% every 7 s", &|i, _, _| {
        1.0 + 0.25 * (std::f32::consts::TAU * i as f32 / FPS as f32 / 7.0).sin()
    });
}

#[test]
fn light_blinking() {
    no_motion("x0.4 every other 15 s", &|i, _, _| {
        if (i / 30) % 2 == 1 {
            0.4
        } else {
            1.0
        }
    });
}
