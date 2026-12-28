//! The Android app's calls for what the owner says.

use jni::objects::{JClass, JString};
use jni::sys::{jlong, jshortArray};
use jni::JNIEnv;

use crate::actions::android::camera::camera;
use crate::adapters::jni::text;

/// The next thing the owner says (see `Camera::voice`): the volume in percent, then the samples;
/// null when nothing came for half a second.
#[no_mangle]
pub extern "system" fn Java_app_homecam_Native_voice(env: JNIEnv<'_>, _: JClass<'_>, h: jlong) -> jshortArray {
    // SAFETY: see camera
    let Some(v) = unsafe { camera(h) }.voice() else {
        return std::ptr::null_mut();
    };
    let all: Vec<i16> = std::iter::once(i16::from(v.volume)).chain(v.pcm).collect();
    match env.new_short_array(all.len() as i32) {
        Ok(arr) => {
            let _ = env.set_short_array_region(&arr, 0, &all);
            arr.into_raw()
        }
        Err(_) => std::ptr::null_mut(),
    }
}

/// It plays now, or (`error` not empty) why it can't.
#[no_mangle]
pub extern "system" fn Java_app_homecam_Native_voiced(
    mut env: JNIEnv<'_>,
    _: JClass<'_>,
    h: jlong,
    error: JString<'_>,
) {
    let error = text(&mut env, &error);
    // SAFETY: see camera
    unsafe { camera(h) }.voiced(Some(error).filter(|e| !e.is_empty()));
}
