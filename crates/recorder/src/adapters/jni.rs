//! Kotlin's texts and buffers, for Rust, and back.

use jni::objects::{JByteBuffer, JString};
use jni::sys::jstring;
use jni::JNIEnv;

pub(crate) fn text(env: &mut JNIEnv<'_>, s: &JString<'_>) -> String {
    env.get_string(s).map_or_else(|_| String::new(), Into::into)
}

pub(crate) fn throw(env: &mut JNIEnv<'_>, e: &str) {
    let _ = env.throw_new("java/lang/IllegalStateException", e);
}

pub(crate) fn out(env: &JNIEnv<'_>, s: &str) -> jstring {
    env.new_string(s).map_or(std::ptr::null_mut(), JString::into_raw)
}

/// A direct buffer's bytes.
pub(crate) fn direct<'a>(env: &JNIEnv<'_>, b: &JByteBuffer<'_>) -> &'a [u8] {
    match (env.get_direct_buffer_address(b), env.get_direct_buffer_capacity(b)) {
        // SAFETY: the buffer outlives the call that lent it
        (Ok(p), Ok(n)) if !p.is_null() => unsafe { std::slice::from_raw_parts(p, n) },
        _ => &[],
    }
}
