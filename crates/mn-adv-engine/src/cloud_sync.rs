//! Local-first platform cloud mirror. Only a fixed allowlist of save keys is synced.
use crate::{
    model::Session,
    save::{Preferences, write_atomic},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs,
    path::PathBuf,
};

pub const STEAM_MAX_SAVE_BYTES: usize = 64 * 1024 * 1024;
pub const XBOX_MAX_BLOB_BYTES: usize = 16 * 1024 * 1024;
pub const XBOX_MAX_TOTAL_BYTES: usize = 256 * 1024 * 1024;

#[derive(Debug, Clone, Copy)]
pub struct CloudConfig {
    pub ledger_file: &'static str,
    pub remote_prefix: &'static str,
    pub remote_suffix: &'static str,
    pub max_blob_bytes: usize,
    pub max_total_bytes: Option<usize>,
}

impl CloudConfig {
    pub const fn steam() -> Self {
        Self {
            ledger_file: "steam-cloud-ledger.json",
            remote_prefix: "mn_adv-rust-v1/",
            remote_suffix: ".json",
            max_blob_bytes: STEAM_MAX_SAVE_BYTES,
            max_total_bytes: None,
        }
    }

    /// Xbox Connected Storage (XGameSave) uses container `"mn_adv-rust-v1"` with
    /// clean per-key blob names (`preferences`, `quick`, `quick1..18`, `slot1..99`).
    /// Individual blobs are capped at 16 MiB and total title storage at 256 MiB.
    pub const fn xbox() -> Self {
        Self {
            ledger_file: "xbox-cloud-ledger.json",
            remote_prefix: "",
            remote_suffix: "",
            max_blob_bytes: XBOX_MAX_BLOB_BYTES,
            max_total_bytes: Some(XBOX_MAX_TOTAL_BYTES),
        }
    }

    pub fn remote_name(&self, key: &str) -> String {
        format!("{}{key}{}", self.remote_prefix, self.remote_suffix)
    }
}

pub fn save_keys() -> Vec<String> {
    let mut keys = vec!["preferences".into(), "quick".into()];
    keys.extend((1..=18).map(|i| format!("quick{i}")));
    keys.extend((1..=99).map(|i| format!("slot{i}")));
    keys
}

#[derive(Serialize, Deserialize)]
struct Envelope {
    version: u32,
    // None is a tombstone: a deletion must not resurrect on a second device.
    data: Option<String>,
}

fn fingerprint(data: Option<&str>) -> String {
    data.map(|s| format!("{:x}", Sha256::digest(s.as_bytes())))
        .unwrap_or_else(|| "deleted".into())
}

fn validate(key: &str, data: &str, max_blob_bytes: usize) -> Result<(), String> {
    if data.len() > max_blob_bytes {
        return Err(format!("save exceeds {} MiB", max_blob_bytes / (1024 * 1024)));
    }
    if key == "preferences" {
        serde_json::from_str::<Preferences>(data)
            .map(|_| ())
            .map_err(|e| e.to_string())
    } else {
        serde_json::from_str::<Session>(data)
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
}

pub trait RemoteFiles {
    fn get(&self, name: &str) -> Result<Option<String>, String>;
    fn put(&self, name: &str, data: &str) -> Result<(), String>;
}

pub struct CloudMirror {
    directory: PathBuf,
    config: CloudConfig,
    baseline: HashMap<String, String>,
}

impl CloudMirror {
    pub fn new(directory: PathBuf) -> Self {
        Self::with_config(directory, CloudConfig::steam())
    }

    pub fn with_config(directory: PathBuf, config: CloudConfig) -> Self {
        let baseline = fs::read_to_string(directory.join(config.ledger_file))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        Self {
            directory,
            config,
            baseline,
        }
    }

    /// Downloads only before game state is loaded; later ticks only send local edits.
    /// A failed remote write leaves the baseline unchanged, so it retries after restart.
    pub fn sync(&mut self, remote: &impl RemoteFiles, startup: bool) -> Result<(), String> {
        fs::create_dir_all(&self.directory).map_err(|e| e.to_string())?;
        let mut errors = Vec::new();
        let mut tracked_bytes = 0usize;
        for key in save_keys() {
            match self.sync_key(remote, &key, startup, &mut tracked_bytes) {
                Ok(()) => {}
                Err(error) => errors.push(format!("{key}: {error}")),
            }
        }
        write_atomic(
            &self.directory.join(self.config.ledger_file),
            &serde_json::to_string(&self.baseline).map_err(|e| e.to_string())?,
        )?;
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors.join("; "))
        }
    }

    fn sync_key(
        &mut self,
        remote: &impl RemoteFiles,
        key: &str,
        startup: bool,
        tracked_bytes: &mut usize,
    ) -> Result<(), String> {
        let path = self.directory.join(format!("{key}.json"));
        let local = match fs::read_to_string(&path) {
            Ok(data) => {
                validate(key, &data, self.config.max_blob_bytes)?;
                *tracked_bytes = tracked_bytes.saturating_add(data.len());
                Some(data)
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(e.to_string()),
        };
        let hash = fingerprint(local.as_deref());
        let baseline = self.baseline.get(key);
        if !startup && (baseline == Some(&hash) || (baseline.is_none() && local.is_none())) {
            return Ok(());
        }
        let name = self.config.remote_name(key);
        let cloud = remote.get(&name)?;
        let envelope = cloud
            .as_deref()
            .map(serde_json::from_str::<Envelope>)
            .transpose()
            .map_err(|e| e.to_string())?;
        if let Some(envelope) = &envelope {
            if envelope.version != 1 {
                return Err("unsupported cloud save version".into());
            }
            if let Some(data) = &envelope.data {
                validate(key, data, self.config.max_blob_bytes)?;
            }
        }
        let remote_data = envelope.as_ref().and_then(|e| e.data.as_deref());
        let remote_hash = fingerprint(remote_data);
        if hash == remote_hash {
            if local.is_some() || envelope.is_some() || baseline.is_some() {
                self.baseline.insert(key.into(), hash);
            }
            return Ok(());
        }
        let pull = startup
            && envelope.is_some()
            && (baseline == Some(&hash) || (baseline.is_none() && local.is_none()));
        if pull {
            if let Some(data) = &local {
                self.backup(key, "local", data)?;
            }
            match remote_data {
                Some(data) => write_atomic(&path, data)?,
                None => {
                    if path.exists() {
                        fs::remove_file(&path).map_err(|e| e.to_string())?;
                    }
                }
            }
            self.baseline.insert(key.into(), remote_hash);
        } else {
            if let Some(max_total) = self.config.max_total_bytes {
                if *tracked_bytes > max_total {
                    return Err(format!(
                        "cloud storage quota exceeds {} MiB",
                        max_total / (1024 * 1024)
                    ));
                }
            }
            // Offline edits win conflicts, but the other version is never discarded.
            if remote_data.is_some() && baseline != Some(&remote_hash) {
                self.backup(key, "cloud", remote_data.unwrap())?;
            }
            let payload = serde_json::to_string(&Envelope {
                version: 1,
                data: local,
            })
            .map_err(|e| e.to_string())?;
            if payload.len() > self.config.max_blob_bytes {
                return Err(format!(
                    "encoded envelope exceeds {} MiB",
                    self.config.max_blob_bytes / (1024 * 1024)
                ));
            }
            remote.put(&name, &payload)?;
            self.baseline.insert(key.into(), hash);
        }
        Ok(())
    }

    fn backup(&self, key: &str, side: &str, data: &str) -> Result<(), String> {
        let dir = self.directory.join("cloud-conflicts");
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        write_atomic(
            &dir.join(format!("{key}-{side}-{}.json", fingerprint(Some(data)))),
            data,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        cell::RefCell,
        path::Path,
        sync::atomic::{AtomicUsize, Ordering},
    };

    #[derive(Default)]
    struct Fake {
        files: RefCell<HashMap<String, String>>,
        fail: bool,
    }

    impl RemoteFiles for Fake {
        fn get(&self, name: &str) -> Result<Option<String>, String> {
            Ok(self.files.borrow().get(name).cloned())
        }

        fn put(&self, name: &str, data: &str) -> Result<(), String> {
            if self.fail {
                return Err("offline".into());
            }
            self.files.borrow_mut().insert(name.into(), data.into());
            Ok(())
        }
    }

    fn directory() -> PathBuf {
        static ID: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "mn_adv-cloud-test-{}-{}",
            std::process::id(),
            ID.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn prefs(speed: f32) -> String {
        serde_json::to_string(&Preferences {
            text_speed: speed,
            ..Default::default()
        })
        .unwrap()
    }

    fn write(dir: &Path, speed: f32) {
        write_atomic(&dir.join("preferences.json"), &prefs(speed)).unwrap();
    }

    #[test]
    fn allowlist_excludes_secrets_test_saves_and_path_traversal() {
        let keys = save_keys();
        assert_eq!(keys.len(), 119);
        assert!(keys.iter().all(|s| s.bytes().all(|c| c.is_ascii_alphanumeric())));
        assert!(!keys.iter().any(|s| s.contains("steam") || s.contains("__mn_adv")));
    }

    #[test]
    fn new_machine_downloads_and_existing_machine_pulls_remote_changes() {
        let a = directory();
        let b = directory();
        let remote = Fake::default();
        write(&a, 55.0);
        let mut first = CloudMirror::new(a.clone());
        first.sync(&remote, true).unwrap();
        let mut second = CloudMirror::new(b.clone());
        second.sync(&remote, true).unwrap();
        assert_eq!(fs::read_to_string(b.join("preferences.json")).unwrap(), prefs(55.0));
        write(&b, 80.0);
        second.sync(&remote, false).unwrap();
        first.sync(&remote, true).unwrap();
        assert_eq!(fs::read_to_string(a.join("preferences.json")).unwrap(), prefs(80.0));
    }

    #[test]
    fn failed_upload_retries_after_restart_and_conflicts_are_backed_up() {
        let dir = directory();
        write(&dir, 70.0);
        let mut mirror = CloudMirror::new(dir.clone());
        assert!(mirror.sync(&Fake { fail: true, ..Default::default() }, true).is_err());
        let remote = Fake::default();
        let name = CloudConfig::steam().remote_name("preferences");
        remote
            .put(
                &name,
                &serde_json::to_string(&Envelope {
                    version: 1,
                    data: Some(prefs(99.0)),
                })
                .unwrap(),
            )
            .unwrap();
        CloudMirror::new(dir.clone()).sync(&remote, true).unwrap();
        assert!(dir.join("cloud-conflicts").exists());
        assert_eq!(fs::read_to_string(dir.join("preferences.json")).unwrap(), prefs(70.0));
    }

    #[test]
    fn deletion_propagates_as_tombstone_without_resurrection() {
        let a = directory();
        let b = directory();
        let remote = Fake::default();
        write(&a, 55.0);
        let mut first = CloudMirror::new(a.clone());
        first.sync(&remote, true).unwrap();
        let mut second = CloudMirror::new(b.clone());
        second.sync(&remote, true).unwrap();
        fs::remove_file(a.join("preferences.json")).unwrap();
        first.sync(&remote, false).unwrap();
        second.sync(&remote, true).unwrap();
        assert!(!b.join("preferences.json").exists());
        assert!(b.join("cloud-conflicts").exists());
    }

    #[test]
    fn corrupt_cloud_cannot_replace_valid_local_save() {
        let dir = directory();
        write(&dir, 55.0);
        let remote = Fake::default();
        let mut mirror = CloudMirror::new(dir.clone());
        mirror.sync(&remote, true).unwrap();
        remote
            .put(&CloudConfig::steam().remote_name("preferences"), "broken JSON")
            .unwrap();
        assert!(mirror.sync(&remote, true).is_err());
        assert_eq!(fs::read_to_string(dir.join("preferences.json")).unwrap(), prefs(55.0));
    }

    #[test]
    fn xbox_config_uses_valid_xgamesave_blob_names_and_16mib_limit() {
        let config = CloudConfig::xbox();
        assert_eq!(config.max_blob_bytes, 16 * 1024 * 1024);
        assert_eq!(config.max_total_bytes, Some(256 * 1024 * 1024));
        for key in save_keys() {
            let name = config.remote_name(&key);
            assert!(!name.is_empty() && name.len() <= 64);
            assert!(
                name.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-'),
                "invalid XGameSave blob name: {name}"
            );
        }
        let oversized = "x".repeat(config.max_blob_bytes + 1);
        assert!(validate("preferences", &oversized, config.max_blob_bytes).is_err());
    }

    #[test]
    fn xbox_cloud_mirror_round_trips_between_pc_and_console_profiles() {
        let pc_dir = directory();
        let console_dir = directory();
        let remote = Fake::default();
        write(&pc_dir, 65.0);

        let mut pc = CloudMirror::with_config(pc_dir.clone(), CloudConfig::xbox());
        pc.sync(&remote, true).unwrap();
        assert!(remote.get("preferences").unwrap().is_some());
        assert!(pc_dir.join("xbox-cloud-ledger.json").exists());

        let mut console = CloudMirror::with_config(console_dir.clone(), CloudConfig::xbox());
        console.sync(&remote, true).unwrap();
        assert_eq!(
            fs::read_to_string(console_dir.join("preferences.json")).unwrap(),
            prefs(65.0)
        );
    }
}
