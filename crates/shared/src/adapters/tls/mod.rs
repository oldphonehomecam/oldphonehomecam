//! Pages over TLS: a CA's certificate or the home computer's own.

mod certificates;
mod self_signed;
mod serve;

pub use certificates::Certs;
pub use self_signed::self_signed;
pub use serve::{provider, serve_tls, server_config};
