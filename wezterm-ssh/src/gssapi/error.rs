use thiserror::Error;

#[derive(Debug, Error)]
pub enum GssapiError {
    #[error("GSSAPI not available on this platform")]
    NotAvailable,

    #[error("Kerberos libraries not found")]
    KerberosNotFound,

    #[error("Invalid credential cache: {0}")]
    InvalidCredentialCache(String),

    #[error("Invalid keytab file: {0}")]
    InvalidKeytab(String),

    #[error("GSSAPI authentication failed: {0}")]
    AuthenticationFailed(String),

    #[error("GSSAPI initialization failed: {0}")]
    InitializationFailed(String),

    #[error("GSSAPI credential not found")]
    CredentialsNotFound,
}
