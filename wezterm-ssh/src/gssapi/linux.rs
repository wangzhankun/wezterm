use super::{GssapiCredentials, GssapiError, GssapiManager};
use anyhow::{Context, Result};
use std::env;
use std::path::{Path, PathBuf};

pub struct LinuxGssapiManager {
    initialized: bool,
}

impl LinuxGssapiManager {
    pub fn new() -> Self {
        Self { initialized: false }
    }

    fn check_kerberos_available(&self) -> bool {
        std::path::Path::new("/usr/lib/x86_64-linux-gnu/libkrb5.so").exists()
            || std::path::Path::new("/usr/lib/libkrb5.so.3").exists()
            || std::path::Path::new("/usr/lib64/libkrb5.so.3").exists()
    }

    fn get_ccache_from_env(&self) -> Option<PathBuf> {
        env::var("KRB5CCNAME").ok().map(PathBuf::from)
    }

    fn get_default_ccache_path(&self) -> PathBuf {
        let uid = unsafe { libc::getuid() };
        PathBuf::from(format!("/tmp/krb5cc_{}", uid))
    }

    fn get_keytab_from_env(&self) -> Option<PathBuf> {
        env::var("KRB5_KTNAME").ok().map(PathBuf::from)
    }

    fn get_default_keytab_path(&self) -> PathBuf {
        PathBuf::from("/etc/krb5.keytab")
    }
}

impl GssapiManager for LinuxGssapiManager {
    fn initialize(&self) -> Result<()> {
        if !self.check_kerberos_available() {
            anyhow::bail!(GssapiError::KerberosNotFound);
        }
        Ok(())
    }

    fn get_credentials(&self) -> Result<GssapiCredentials> {
        let ccache = self
            .get_ccache_from_env()
            .or_else(|| Some(self.get_default_ccache_path()));

        let keytab = self
            .get_keytab_from_env()
            .or_else(|| Some(self.get_default_keytab_path()));

        Ok(GssapiCredentials {
            ccache,
            keytab,
            principal: None,
            realm: None,
        })
    }

    fn get_credentials_from_keytab(&self, keytab_path: &Path) -> Result<GssapiCredentials> {
        if !keytab_path.exists() {
            anyhow::bail!(GssapiError::InvalidKeytab(
                keytab_path.display().to_string()
            ));
        }

        Ok(GssapiCredentials {
            ccache: None,
            keytab: Some(keytab_path.to_path_buf()),
            principal: None,
            realm: None,
        })
    }

    fn is_available(&self) -> bool {
        self.check_kerberos_available()
    }

    fn get_default_ccache(&self) -> Result<Option<PathBuf>> {
        Ok(self
            .get_ccache_from_env()
            .or_else(|| Some(self.get_default_ccache_path())))
    }
}
