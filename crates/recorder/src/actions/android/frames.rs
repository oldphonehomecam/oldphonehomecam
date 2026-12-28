//! The Android app's calls for each frame.

use jni::objects::{JByteArray, JByteBuffer, JClass};
use jni::sys::{jboolean, jint, jlong, jlongArray, JNI_TRUE};
use jni::JNIEnv;

use crate::actions::android::camera::camera;
use crate::adapters::jni::direct;

/// The JPEG asks for this frame (see `jpeg`).
#[no_mangle]
pub extern "system" fn Java_app_homecam_Native_gray(
    env: JNIEnv<'_>,
    _: JClass<'_>,
    h: jlong,
    t_us: jlong,
    y: JByteBuffer<'_>,
    w: jint,
    ht: jint,
    stride: jint,
) -> jlongArray {
    let y = direct(&env, &y);
    // SAFETY: see camera
    let asks = unsafe { camera(h) }.gray(t_us, y, w as usize, ht as usize, stride as usize);
    let asks: Vec<i64> = asks.into_iter().map(|a| a as i64).collect();
    match env.new_long_array(asks.len() as i32) {
        Ok(arr) => {
            let _ = env.set_long_array_region(&arr, 0, &asks);
            arr.into_raw()
        }
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_app_homecam_Native_jpeg(
    env: JNIEnv<'_>,
    _: JClass<'_>,
    h: jlong,
    ask: jlong,
    bytes: JByteArray<'_>,
) {
    let b = env.convert_byte_array(&bytes).unwrap_or_default();
    // SAFETY: see camera
    unsafe { camera(h) }.jpeg(ask as u64, b);
}

#[no_mangle]
pub extern "system" fn Java_app_homecam_Native_config(
    env: JNIEnv<'_>,
    _: JClass<'_>,
    h: jlong,
    config: JByteArray<'_>,
    w: jint,
    ht: jint,
) {
    let b = env.convert_byte_array(&config).unwrap_or_default();
    // SAFETY: see camera
    unsafe { camera(h) }.config(&b, w as u32, ht as u32);
}

#[no_mangle]
pub extern "system" fn Java_app_homecam_Native_sample(
    env: JNIEnv<'_>,
    _: JClass<'_>,
    h: jlong,
    t_us: jlong,
    data: JByteBuffer<'_>,
    off: jint,
    len: jint,
    key: jboolean,
) {
    let all = direct(&env, &data);
    let Some(d) = all.get(off as usize..(off + len) as usize) else {
        return;
    };
    // SAFETY: see camera
    unsafe { camera(h) }.sample(t_us, d, key == JNI_TRUE);
}
