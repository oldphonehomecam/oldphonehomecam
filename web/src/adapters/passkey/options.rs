//! The options a passkey ceremony gives the browser, and what the browser throws.

use crate::adapters::js;
use crate::adapters::js::{get, set};
use crate::adapters::page;
use crate::models::failure::Failure;
use js_sys::{Array, Uint8Array};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::DomException;

/// This browser can use passkeys.
pub(crate) fn can_use_passkeys() -> bool {
    get(&page::window(), "PublicKeyCredential").is_function()
}

/// What the browser threw.
pub(crate) struct Thrown(pub(crate) JsValue);

impl Thrown {
    /// Its name, if it is a `DOMException`.
    pub(crate) fn dom_name(&self) -> Option<String> {
        self.0.dyn_ref::<DomException>().map(DomException::name)
    }

    pub(crate) fn failure(self) -> Failure {
        js::failure(self.0)
    }
}

/// The options (or a part of them) as the browser reads them.
pub(crate) struct Options(pub(crate) JsValue);

impl Options {
    /// The server's options, read as JSON.
    pub(crate) fn parse(body: &str) -> Result<Self, Thrown> {
        js_sys::JSON::parse(body).map(Self).map_err(Thrown)
    }

    /// The text at `field`.
    pub(crate) fn text(&self, field: &str) -> Option<String> {
        get(&self.0, field).as_string()
    }

    /// Put bytes at `field`, as the browser wants them.
    pub(crate) fn set_bytes(&self, field: &str, bytes: &[u8]) {
        set(&self.0, field, Uint8Array::from(bytes));
    }

    /// The part at `field`.
    pub(crate) fn part(&self, field: &str) -> Self {
        Self(get(&self.0, field))
    }

    /// Each part of the list at `field`; none if it isn't a list.
    pub(crate) fn list(&self, field: &str) -> Vec<Self> {
        get(&self.0, field)
            .dyn_into::<Array>()
            .map_or_default(|all| all.iter().map(Self).collect())
    }
}
