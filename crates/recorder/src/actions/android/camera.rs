//! The Android app's calls that start and stop a camera, and tell it about the device.

use jni::objects::{JClass, JString};
use jni::sys::{jboolean, jint, jlong, jstring, JNI_TRUE};
use jni::JNIEnv;

use crate::actions::camera::Camera;
use crate::adapters::jni::{out, text, throw};

/// The camera behind a handle.
///
/// # Safety
/// `h` came from `start` and was not stopped.
pub(crate) const unsafe fn camera<'a>(h: jlong) -> &'a Camera {
    // SAFETY: the caller's promise
    unsafe { &*(h as *const Camera) }
}

#[no_mangle]
pub extern "system" fn Java_app_homecam_Native_start(
    mut env: JNIEnv<'_>,
    _: JClass<'_>,
    dir: JString<'_>,
    computer: JString<'_>,
    home_id: JString<'_>,
    name: JString<'_>,
) -> jlong {
    let (dir, computer, home_id, name) = (
        text(&mut env, &dir),
        text(&mut env, &computer),
        text(&mut env, &home_id),
        text(&mut env, &name),
    );
    match Camera::start(dir.as_ref(), &computer, &home_id, &name, true) {
        Ok(c) => Box::into_raw(Box::new(c)) as jlong,
        Err(e) => {
            throw(&mut env, &e);
            0
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_app_homecam_Native_stop(_: JNIEnv<'_>, _: JClass<'_>, h: jlong) {
    if h != 0 {
        // SAFETY: the handle came from start, and stop is its last use
        unsafe { drop(Box::from_raw(h as *mut Camera)) };
    }
}

/// `battery`: percent, or -1 if unknown; `charging`: 1, 0, or -1 if unknown.
#[no_mangle]
pub extern "system" fn Java_app_homecam_Native_power(
    _: JNIEnv<'_>,
    _: JClass<'_>,
    h: jlong,
    battery: jint,
    charging: jint,
    hot: jboolean,
) {
    let battery = (0..=100).contains(&battery).then_some(battery as u8);
    let charging = match charging {
        1 => Some(true),
        0 => Some(false),
        _ => None,
    };
    // SAFETY: see camera
    unsafe { camera(h) }.power(battery, charging, hot == JNI_TRUE);
}

#[no_mangle]
pub extern "system" fn Java_app_homecam_Native_computers(
    mut env: JNIEnv<'_>,
    _: JClass<'_>,
    h: jlong,
    computer: JString<'_>,
) {
    let computer = text(&mut env, &computer);
    // SAFETY: see camera
    unsafe { camera(h) }.set_computer(&computer);
}

#[no_mangle]
pub extern "system" fn Java_app_homecam_Native_turned(_: JNIEnv<'_>, _: JClass<'_>, h: jlong) {
    // SAFETY: see camera
    unsafe { camera(h) }.turned();
}

#[no_mangle]
pub extern "system" fn Java_app_homecam_Native_status(env: JNIEnv<'_>, _: JClass<'_>, h: jlong) -> jstring {
    // SAFETY: see camera
    let s = unsafe { camera(h) }.status();
    out(&env, &serde_json::to_string(&s).expect("a status serializes"))
}
