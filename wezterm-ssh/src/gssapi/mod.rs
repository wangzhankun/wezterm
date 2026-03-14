use anyhow::Result;
use std::path::{Path, PathBuf};

/// Platform-independent GSSAPI/Kerberos credential manager
pub trait GssapiManager: Send + Sync {
    /// Initialize GSSAPI context
    fn initialize(&self) -> Result<()>;
    
    /// Get Kerberos credentials from ticket cache
    fn get_credentials(&self) -> Result<GssapiCredentials>;
    
    /// Get credentials from keytab file
    fn get_credentials_from_keytab(&self, keytab_path: &Path) -> Result<GssapiCredentials>;
    
    /// Check if GSSAPI is available on this platform
    fn is_available(&self) -> bool;
    
    /// Get default credential cache location
    fn get_default_ccache(&self) -> Result<Option<PathBuf>>;
}

/// GSSAPI credentials wrapper
#[derive(Debug, Clone)]
pub struct GssapiCredentials {
    pub ccache: Option<PathBuf>,
    pub keytab: Option<PathBuf>,
    pub principal: Option<String>,
    pub realm: Option<String>,
}

/// GSSAPI authentication result
#[derive(Debug)]
pub enum GssapiAuthResult {
    Success,
    Partial,
    Failed(String),
}

/// Platform-specific GSSAPI factory
pub fn create_gssapi_manager() -> Box<dyn GssapiManager> {
    #[cfg(target_os = "linux")]
    {
        Box::new(super::gssapi::linux::LinuxGssapiManager::new())
    }
    
    #[cfg(target_os = "macos")]
    {
        Box::new(super::gssapi::macos::MacosGssapiManager::new())
    }
    
    #[cfg(target_os = "windows")]
    {
        Box::new(super::gssapi::windows::WindowsGssapiManager::new())
    }
    
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        Box::new(super::gssapi::stub::StubGssapiManager::new())
    }
}

mod error;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;
#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
mod stub;

pub use error::*;