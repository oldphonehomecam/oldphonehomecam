//! Bytes as an address the page can show.

use crate::models::failure::Failure;
use crate::models::res::Res;

pub(crate) fn blob_url(bytes: &[u8], mime: &str) -> Res<String> {
    let arr = js_sys::Array::of1(&js_sys::Uint8Array::from(bytes));
    let o = web_sys::BlobPropertyBag::new();
    o.set_type(mime);
    let b = web_sys::Blob::new_with_u8_array_sequence_and_options(&arr, &o).map_err(|_| Failure::NoFile)?;
    web_sys::Url::create_object_url_with_blob(&b).map_err(|_| Failure::NoFile)
}

/// Let go of an address from [`blob_url`]: the bytes behind it can go.
pub(crate) fn revoke(url: &str) {
    let _ = web_sys::Url::revoke_object_url(url);
}
