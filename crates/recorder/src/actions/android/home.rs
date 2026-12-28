//! The Android app's calls before a camera runs: which home, which camera.

use jni::objects::{JClass, JString};
use jni::sys::jstring;
use jni::JNIEnv;

use crate::adapters::jni::{out, text, throw};

/// `{"id", "name", "secure"}` of the home the home computer at `computer` serves (`secure`: its address by
/// name over HTTPS, or null).
#[no_mangle]
pub extern "system" fn Java_app_homecam_Native_discover(
    mut env: JNIEnv<'_>,
    _: JClass<'_>,
    computer: JString<'_>,
) -> jstring {
    let computer = text(&mut env, &computer);
    match crate::discover(&computer) {
        Ok(f) => out(
            &env,
            &serde_json::json!({ "id": f.home_id, "name": f.name, "secure": f.secure }).to_string(),
        ),
        Err(e) => {
            throw(&mut env, &e);
            std::ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_app_homecam_Native_cameraId(
    mut env: JNIEnv<'_>,
    _: JClass<'_>,
    dir: JString<'_>,
) -> jstring {
    let dir = text(&mut env, &dir);
    match crate::camera_id(dir.as_ref()) {
        Ok(id) => out(&env, &id),
        Err(e) => {
            throw(&mut env, &e);
            std::ptr::null_mut()
        }
    }
}
