use crate::{
    LockGuard, Result, invalid, lock, private_dir,
    project::{self, Device},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    env, fs,
    io::{ErrorKind, Read},
    os::unix::fs::{OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
};

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
/// Device registrations shared across projects.
pub struct Registry {
    /// Registered devices indexed by their local names.
    pub devices: BTreeMap<String, Device>,
}

/// Returns the shared settings path beneath the user's home directory.
pub fn root() -> Result<PathBuf> {
    let home = env::var_os("HOME").ok_or_else(|| invalid("HOME is not set"))?;
    let home = PathBuf::from(home);
    if !home.is_absolute() || !home.is_dir() {
        return Err(invalid("HOME must be an existing absolute directory"));
    }
    Ok(home.join(".yuge-hasi"))
}

/// Returns the shared directory for client SSH credentials.
pub fn auth_dir() -> Result<PathBuf> {
    Ok(root()?.join("devkit-client-rust"))
}

/// Creates or validates the owner-only shared settings directory.
pub fn prepare(root: &Path) -> Result<()> {
    private_dir(root)
}

/// Locks the shared device registry for a registration update.
pub fn operation_lock(root: &Path) -> Result<LockGuard> {
    prepare(root)?;
    lock(&root.join("devices.toml.lock"))
}

/// Loads the registry and its original bytes for conflict detection.
pub fn load(root: &Path) -> Result<(Registry, Option<Vec<u8>>)> {
    if fs::symlink_metadata(root).is_ok() {
        let meta = fs::symlink_metadata(root)?;
        if !meta.is_dir() || meta.permissions().mode() & 0o077 != 0 {
            return Err(invalid("Expected an owner-only directory (0700)"));
        }
    }
    let path = root.join("devices.toml");
    // O_NOFOLLOW rejects a linked registry; O_NONBLOCK avoids hanging on a FIFO.
    let mut file = match fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(&path)
    {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Ok((Registry::default(), None));
        }
        Err(error) => return Err(error),
    };
    let meta = file.metadata()?;
    if !meta.is_file() || meta.permissions().mode() & 0o077 != 0 {
        return Err(invalid(
            "Expected an owner-only regular device registry (0600)",
        ));
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    let text =
        std::str::from_utf8(&bytes).map_err(|_| invalid("Invalid device registry encoding"))?;
    let registry: Registry =
        toml::from_str(text).map_err(|e| invalid(format!("Invalid device registry TOML: {e}")))?;
    validate(&registry)?;
    Ok((registry, Some(bytes)))
}

/// Validates all registered device names and connection settings.
pub fn validate(registry: &Registry) -> Result<()> {
    for (name, device) in &registry.devices {
        project::validate_device_name(name)?;
        crate::validate_host(&device.host)?;
        crate::validate_login(&device.login)?;
        if let Some(value) = &device.fingerprint {
            crate::client::validate_fingerprint(value)?;
        }
    }
    Ok(())
}

/// Saves a registry only if its on-disk contents match `original`.
pub fn save(root: &Path, registry: &Registry, original: Option<&[u8]>) -> Result<()> {
    validate(registry)?;
    let current = load(root)?.1;
    if current.as_deref() != original {
        return Err(invalid("Device registry changed during registration"));
    }
    let content = toml::to_string_pretty(registry).map_err(|e| invalid(e.to_string()))?;
    crate::atomic_write(&root.join("devices.toml"), content.as_bytes())?;
    fs::File::open(root)?.sync_all()
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::{Engine, engine::general_purpose::STANDARD_NO_PAD};

    // Old registries omit the field; configured digests survive save and reload.
    #[test]
    fn optional_fingerprint_round_trips_without_changing_legacy_settings() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("shared");
        prepare(&root).unwrap();
        let old = "[devices.deck]\nhost = '192.168.1.2'\nlogin = 'deck'\n";
        crate::atomic_write(&root.join("devices.toml"), old.as_bytes()).unwrap();
        let (mut registry, original) = load(&root).unwrap();
        assert_eq!(registry.devices["deck"].fingerprint, None);
        assert!(!toml::to_string(&registry).unwrap().contains("fingerprint"));
        let fingerprint = format!("SHA256:{}", STANDARD_NO_PAD.encode([1u8; 32]));
        registry.devices.get_mut("deck").unwrap().fingerprint = Some(fingerprint.clone());
        save(&root, &registry, original.as_deref()).unwrap();
        assert_eq!(
            load(&root).unwrap().0.devices["deck"].fingerprint,
            Some(fingerprint)
        );
    }

    // Invalid user configuration fails on both read and write before replacement.
    #[test]
    fn rejects_invalid_fingerprints_on_load_and_save() {
        for value in ["", "SHA256:wrong", "MD5:aa:bb"] {
            let dir = tempfile::tempdir().unwrap();
            let root = dir.path().join("shared");
            prepare(&root).unwrap();
            let text = format!(
                "[devices.deck]\nhost = '192.168.1.2'\nlogin = 'deck'\nfingerprint = '{value}'\n"
            );
            crate::atomic_write(&root.join("devices.toml"), text.as_bytes()).unwrap();
            assert!(load(&root).is_err());
            let registry: Registry = toml::from_str(&text).unwrap();
            assert!(save(&root, &registry, Some(text.as_bytes())).is_err());
            assert_eq!(fs::read_to_string(root.join("devices.toml")).unwrap(), text);
        }
    }
}
