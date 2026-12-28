//! The Android app's calls for what the owner says.

use jni::objects::JClass;
use jni::sys::{jboolean, jlong, jshortArray, JNI_TRUE};
use jni::JNIEnv;
use protocol::Reason;

use crate::actions::android::camera::camera;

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

/// Whether it plays now.
#[no_mangle]
pub extern "system" fn Java_app_homecam_Native_voiced(_: JNIEnv<'_>, _: JClass<'_>, h: jlong, plays: jboolean) {
    // SAFETY: see camera
    unsafe { camera(h) }.voiced((plays != JNI_TRUE).then_some(Reason::SpeakerFailed));
}
