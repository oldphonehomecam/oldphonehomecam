//! The Android app's calls (Kotlin class `app.homecam.Native`). A running camera is a handle
//! (a pointer as a `long`); errors are thrown as `IllegalStateException`.

use jni::objects::{JByteArray, JByteBuffer, JClass, JString};
use jni::sys::{jboolean, jint, jlong, jlongArray, jstring, JNI_TRUE};
use jni::JNIEnv;

use crate::Camera;

fn text(env: &mut JNIEnv, s: &JString) -> String {
    env.get_string(s).map(|s| s.into()).unwrap_or_default()
}

fn throw(env: &mut JNIEnv, e: &str) {
    let _ = env.throw_new("java/lang/IllegalStateException", e);
}

fn out(env: &mut JNIEnv, s: &str) -> jstring {
    env.new_string(s).map(|s| s.into_raw()).unwrap_or(std::ptr::null_mut())
}

/// The camera behind a handle.
///
/// # Safety
/// `h` came from `start` and was not stopped.
unsafe fn cam<'a>(h: jlong) -> &'a Camera {
    &*(h as *const Camera)
}

/// A direct buffer's bytes.
fn direct<'a>(env: &JNIEnv, b: &JByteBuffer) -> &'a [u8] {
    match (env.get_direct_buffer_address(b), env.get_direct_buffer_capacity(b)) {
        // SAFETY: the buffer outlives the call that lent it
        (Ok(p), Ok(n)) if !p.is_null() => unsafe { std::slice::from_raw_parts(p, n) },
        _ => &[],
    }
}

/// `{"id": ..., "name": ...}` of the home the agent at `agent` serves.
#[no_mangle]
pub extern "system" fn Java_app_homecam_Native_discover(mut env: JNIEnv, _: JClass, agent: JString) -> jstring {
    let agent = text(&mut env, &agent);
    match crate::discover(&agent) {
        Ok((id, name)) => out(&mut env, &serde_json::json!({ "id": id, "name": name }).to_string()),
        Err(e) => {
            throw(&mut env, &e);
            std::ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_app_homecam_Native_cameraId(mut env: JNIEnv, _: JClass, dir: JString) -> jstring {
    let dir = text(&mut env, &dir);
    match crate::camera_id(dir.as_ref()) {
        Ok(id) => out(&mut env, &id),
        Err(e) => {
            throw(&mut env, &e);
            std::ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_app_homecam_Native_start(mut env: JNIEnv, _: JClass, dir: JString, agent: JString, site: JString, name: JString) -> jlong {
    let (dir, agent, site, name) = (text(&mut env, &dir), text(&mut env, &agent), text(&mut env, &site), text(&mut env, &name));
    match Camera::start(dir.as_ref(), &agent, &site, &name) {
        Ok(c) => Box::into_raw(Box::new(c)) as jlong,
        Err(e) => {
            throw(&mut env, &e);
            0
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_app_homecam_Native_stop(_: JNIEnv, _: JClass, h: jlong) {
    if h != 0 {
        // SAFETY: the handle came from start, and stop is its last use
        unsafe { drop(Box::from_raw(h as *mut Camera)) };
    }
}

/// The JPEG asks for this frame (see `jpeg`).
#[no_mangle]
pub extern "system" fn Java_app_homecam_Native_gray(env: JNIEnv, _: JClass, h: jlong, t_us: jlong, y: JByteBuffer, w: jint, ht: jint, stride: jint) -> jlongArray {
    let y = direct(&env, &y);
    // SAFETY: see cam
    let asks = unsafe { cam(h) }.gray(t_us, y, w as usize, ht as usize, stride as usize);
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
pub extern "system" fn Java_app_homecam_Native_jpeg(env: JNIEnv, _: JClass, h: jlong, ask: jlong, bytes: JByteArray) {
    let b = env.convert_byte_array(&bytes).unwrap_or_default();
    // SAFETY: see cam
    unsafe { cam(h) }.jpeg(ask as u64, b);
}

#[no_mangle]
pub extern "system" fn Java_app_homecam_Native_config(env: JNIEnv, _: JClass, h: jlong, config: JByteArray, w: jint, ht: jint) {
    let b = env.convert_byte_array(&config).unwrap_or_default();
    // SAFETY: see cam
    unsafe { cam(h) }.config(&b, w as u32, ht as u32);
}

#[no_mangle]
pub extern "system" fn Java_app_homecam_Native_sample(env: JNIEnv, _: JClass, h: jlong, t_us: jlong, data: JByteBuffer, off: jint, len: jint, key: jboolean) {
    let all = direct(&env, &data);
    let Some(d) = all.get(off as usize..(off + len) as usize) else { return };
    // SAFETY: see cam
    unsafe { cam(h) }.sample(t_us, d, key == JNI_TRUE);
}

/// `battery`: percent, or -1 if unknown; `charging`: 1, 0, or -1 if unknown.
#[no_mangle]
pub extern "system" fn Java_app_homecam_Native_power(_: JNIEnv, _: JClass, h: jlong, battery: jint, charging: jint, hot: jboolean) {
    let battery = (0..=100).contains(&battery).then_some(battery as u8);
    let charging = match charging {
        1 => Some(true),
        0 => Some(false),
        _ => None,
    };
    // SAFETY: see cam
    unsafe { cam(h) }.power(battery, charging, hot == JNI_TRUE);
}

#[no_mangle]
pub extern "system" fn Java_app_homecam_Native_status(mut env: JNIEnv, _: JClass, h: jlong) -> jstring {
    // SAFETY: see cam
    let s = unsafe { cam(h) }.status();
    out(&mut env, &s)
}
