pub mod device;
pub mod files;
pub mod http;
#[cfg(target_os = "android")]
pub mod jni;
pub mod socket;
pub mod speaker;
#[cfg(test)]
mod speaker_tests;
