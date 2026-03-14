use super::{GssapiCredentials, GssapiError, GssapiManager};
use anyhow::Result;
use std::path::{Path, PathBuf};

pub struct StubGgapiManager;

impl StubGgapiManager {
    pub fn new() -> Self {
        Self
    }
}

impl GssapiManager for StubGgapiManager {
    fn initialize(&self) -> Result<()> {
        anyhow::bail!(GssapiError::NotAvailable);
    }

    fn get_credentials(&self) -> Result<GssapiCredentials> {
        anyhow::bail!(GssapiError::NotAvailable);
    }

    fn get_credentials_from_keytab(&self, _keytab_path: &Path) -> Result<GssapiCredentials> {
        anyhow::bail!(GssapiError::NotAvailable);
    }

    fn is_available(&self) -> bool {
        false
    }

    fn get_default_ccache(&self) -> Result<Option<PathBuf>> {
        Ok(None)
    }
}
