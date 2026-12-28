//! Precompressed web app embedded inside the `homecamd` binary (`embed-web` feature): ~950 KB
//! total (.br + PNG icons). Serves `.br` zero-copy to clients that accept Brotli (HTTPS /
//! localhost browsers) and inflates on the fly for plain-HTTP LAN clients without `br`.

pub mod encoding;
pub mod files;
pub mod serve;
#[cfg(test)]
mod serve_tests;
