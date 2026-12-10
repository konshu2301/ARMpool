//! Identity layer (planned, not implemented).
//!
//! - Validate bearer tokens from several issuers (the local broker issuer and,
//!   optionally, an external issuer such as Auth0, Okta or Amazon Cognito)
//!   through OIDC discovery and JWKS.
//! - Stamp every message and audit entry with the agent id and session id.
//! - The broker (not MAS) performs any token exchange; see `docs/IDENTITY.md`.

#[cfg(test)]
#[allow(unused_imports)]
mod deps_smoke {
    //! Guards against a dependency or feature change breaking these imports.
    use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation};
    use moka::future::Cache;
    use oauth2::reqwest::Client;
    use openidconnect::core::CoreProviderMetadata;
    use secrecy::SecretString;
    use zeroize::Zeroize;
}
