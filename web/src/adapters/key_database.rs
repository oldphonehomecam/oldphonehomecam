//! Where the camera key is kept: an `IndexedDB` of its own.

use crate::adapters::js::{failure, wait_any};
use crate::adapters::{js, page};
use crate::models::failure::Failure;
use crate::models::res::Res;
use js_sys::Promise;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{IdbDatabase, IdbOpenDbRequest, IdbRequest};

/// A promise for an `IndexedDB` request's result.
pub(crate) fn done(r: &IdbRequest) -> Promise {
    let r = r.clone();
    Promise::new(&mut |resolve, reject| {
        let r2 = r.clone();
        let r3 = r.clone();
        let ok = Closure::once_into_js(move |_: JsValue| {
            let _ = resolve.call1(&JsValue::NULL, &r2.result().unwrap_or(JsValue::UNDEFINED));
        });
        let err = Closure::once_into_js(move |_: JsValue| {
            let _ = reject.call1(
                &JsValue::NULL,
                &r3.error().ok().flatten().map_or(JsValue::NULL, JsValue::from),
            );
        });
        r.set_onsuccess(Some(ok.unchecked_ref()));
        r.set_onerror(Some(err.unchecked_ref()));
    })
}

pub(crate) async fn db() -> Res<IdbDatabase> {
    let idb = page::window()
        .indexed_db()
        .map_err(failure)?
        .ok_or(Failure::NoKeyDatabase)?;
    let open: IdbOpenDbRequest = idb.open_with_u32("homecam", 1).map_err(failure)?;
    let up = Closure::once_into_js(move |e: JsValue| {
        let req: IdbOpenDbRequest = js::get(&e, "target").unchecked_into();
        if let Ok(r) = req.result() {
            let _ = r.unchecked_into::<IdbDatabase>().create_object_store("keys");
        }
    });
    open.set_onupgradeneeded(Some(up.unchecked_ref()));
    Ok(wait_any(done(&open)).await?.unchecked_into())
}
