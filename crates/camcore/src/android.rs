//! The Android app's calls (Kotlin class `app.homecam.Native`). A running camera is a handle
//! (a pointer as a `long`); errors are thrown as `IllegalStateException`.

use jni::objects::{JByteArray, JByteBuffer, JClass, JString};
use jni::sys::{jboolean, jint, jlong, jlongArray, jshortArray, jstring, JNI_TRUE};
use jni::JNIEnv;

use crate::Camera;

fn text(env: &mut JNIEnv<'_>, s: &JString<'_>) -> String {
    env.get_string(s).map_or_else(|_| String::new(), Into::into)
}

fn throw(env: &mut JNIEnv<'_>, e: &str) {
    let _ = env.throw_new("java/lang/IllegalStateException", e);
}

fn out(env: &JNIEnv<'_>, s: &str) -> jstring {
    env.new_string(s).map_or(std::ptr::null_mut(), JString::into_raw)
}

/// The camera behind a handle.
///
/// # Safety
/// `h` came from `start` and was not stopped.
const unsafe fn camera<'a>(h: jlong) -> &'a Camera {
    // SAFETY: the caller's promise
    unsafe { &*(h as *const Camera) }
}

/// A direct buffer's bytes.
fn direct<'a>(env: &JNIEnv<'_>, b: &JByteBuffer<'_>) -> &'a [u8] {
    match (env.get_direct_buffer_address(b), env.get_direct_buffer_capacity(b)) {
        // SAFETY: the buffer outlives the call that lent it
        (Ok(p), Ok(n)) if !p.is_null() => unsafe { std::slice::from_raw_parts(p, n) },
        _ => &[],
    }
}

/// `{"id", "name", "secure"}` of the home the home computer at `computer` serves (`secure`: its address by
/// name over HTTPS, or null).
#[no_mangle]
pub extern "system" fn Java_app_homecam_Native_discover(mut env: JNIEnv<'_>, _: JClass<'_>, computer: JString<'_>) -> jstring {
    let computer = text(&mut env, &computer);
    match crate::discover(&computer) {
        Ok(f) => out(&env, &serde_json::json!({ "id": f.home_id, "name": f.name, "secure": f.secure }).to_string()),
        Err(e) => {
            throw(&mut env, &e);
            std::ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_app_homecam_Native_cameraId(mut env: JNIEnv<'_>, _: JClass<'_>, dir: JString<'_>) -> jstring {
    let dir = text(&mut env, &dir);
    match crate::camera_id(dir.as_ref()) {
        Ok(id) => out(&env, &id),
        Err(e) => {
            throw(&mut env, &e);
            std::ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_app_homecam_Native_start(mut env: JNIEnv<'_>, _: JClass<'_>, dir: JString<'_>, computer: JString<'_>, home_id: JString<'_>, name: JString<'_>) -> jlong {
    let (dir, computer, home_id, name) = (text(&mut env, &dir), text(&mut env, &computer), text(&mut env, &home_id), text(&mut env, &name));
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

/// The JPEG asks for this frame (see `jpeg`).
#[no_mangle]
pub extern "system" fn Java_app_homecam_Native_gray(env: JNIEnv<'_>, _: JClass<'_>, h: jlong, t_us: jlong, y: JByteBuffer<'_>, w: jint, ht: jint, stride: jint) -> jlongArray {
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
pub extern "system" fn Java_app_homecam_Native_jpeg(env: JNIEnv<'_>, _: JClass<'_>, h: jlong, ask: jlong, bytes: JByteArray<'_>) {
    let b = env.convert_byte_array(&bytes).unwrap_or_default();
    // SAFETY: see camera
    unsafe { camera(h) }.jpeg(ask as u64, b);
}

#[no_mangle]
pub extern "system" fn Java_app_homecam_Native_config(env: JNIEnv<'_>, _: JClass<'_>, h: jlong, config: JByteArray<'_>, w: jint, ht: jint) {
    let b = env.convert_byte_array(&config).unwrap_or_default();
    // SAFETY: see camera
    unsafe { camera(h) }.config(&b, w as u32, ht as u32);
}

#[no_mangle]
pub extern "system" fn Java_app_homecam_Native_sample(env: JNIEnv<'_>, _: JClass<'_>, h: jlong, t_us: jlong, data: JByteBuffer<'_>, off: jint, len: jint, key: jboolean) {
    let all = direct(&env, &data);
    let Some(d) = all.get(off as usize..(off + len) as usize) else { return };
    // SAFETY: see camera
    unsafe { camera(h) }.sample(t_us, d, key == JNI_TRUE);
}

/// `battery`: percent, or -1 if unknown; `charging`: 1, 0, or -1 if unknown.
#[no_mangle]
pub extern "system" fn Java_app_homecam_Native_power(_: JNIEnv<'_>, _: JClass<'_>, h: jlong, battery: jint, charging: jint, hot: jboolean) {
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
pub extern "system" fn Java_app_homecam_Native_computers(mut env: JNIEnv<'_>, _: JClass<'_>, h: jlong, computer: JString<'_>) {
    let computer = text(&mut env, &computer);
    // SAFETY: see camera
    unsafe { camera(h) }.set_computer(&computer);
}

#[no_mangle]
pub extern "system" fn Java_app_homecam_Native_turned(_: JNIEnv<'_>, _: JClass<'_>, h: jlong) {
    // SAFETY: see camera
    unsafe { camera(h) }.turned();
}

/// The next thing the owner says (see `Camera::voice`): the volume in percent, then the samples;
/// null when nothing came for half a second.
#[no_mangle]
pub extern "system" fn Java_app_homecam_Native_voice(env: JNIEnv<'_>, _: JClass<'_>, h: jlong) -> jshortArray {
    // SAFETY: see camera
    let Some(v) = unsafe { camera(h) }.voice() else { return std::ptr::null_mut() };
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
pub extern "system" fn Java_app_homecam_Native_voiced(mut env: JNIEnv<'_>, _: JClass<'_>, h: jlong, error: JString<'_>) {
    let error = text(&mut env, &error);
    // SAFETY: see camera
    unsafe { camera(h) }.voiced(Some(error).filter(|e| !e.is_empty()));
}

#[no_mangle]
pub extern "system" fn Java_app_homecam_Native_status(env: JNIEnv<'_>, _: JClass<'_>, h: jlong) -> jstring {
    // SAFETY: see camera
    let s = unsafe { camera(h) }.status();
    out(&env, &s)
}
