//! The table's HTTP clients: `reqwest` over rustls with the `ring` provider and the system's
//! roots (design `docs/design/rust-table-design.md` §7.3: not `aws-lc`, whose OpenSSL licence is
//! off the list, and not `webpki-roots`, whose CDLA is). `reqwest` is built without a provider of
//! its own, so every client in the workspace starts from [`builder`].

/// A client builder, with `ring` installed as the process's rustls provider the first time (a
/// provider installed before is kept).
pub fn builder() -> reqwest::ClientBuilder {
    // rustls 0.23.48 marks ring's provider deprecated for its lack of post-quantum key exchange;
    // the provider that has it, aws-lc, carries a licence Rule 7 keeps out.
    #[allow(deprecated)]
    let ring = rustls::crypto::ring::default_provider();
    let _ = ring.install_default();
    reqwest::Client::builder()
}

/// A client for Langfuse and, from CON-50, the model; the shell's proxy settings hold.
pub fn client() -> Result<reqwest::Client, String> {
    builder()
        .build()
        .map_err(|e| format!("the HTTPS client did not start: {e}"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_client_starts_on_ring() {
        super::client().unwrap();
        assert!(rustls::crypto::CryptoProvider::get_default().is_some());
    }
}
