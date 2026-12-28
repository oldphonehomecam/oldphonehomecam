//! The words the adapters say, for `main` to hand them.

use crate::adapters::texts::Texts;
use crate::locales::{fill, w};

pub(crate) const TEXTS: Texts = Texts {
    unexpected_value: |v| fill(w().errors.util_unexpected_value, &[("v", &v)]),
    http: |status| fill(w().errors.util_http, &[("status", &status)]),
    cannot_share: || w().errors.util_this_browser_cannot_share_files,
    connection_refused: || w().errors.net_the_server_refused_the_connection,
    no_answer: || w().errors.client_the_store_did_not_answer,
    refused: || w().errors.client_refused,
    no_key_database: || w().errors.key_this_browser_has_no_indexeddb,
    key_database_failed: || w().errors.key_indexeddb_request_failed,
};
