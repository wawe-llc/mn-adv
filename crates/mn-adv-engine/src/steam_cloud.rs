//! Steam Remote Storage backend for the shared platform CloudMirror.
pub use crate::cloud_sync::{CloudMirror, RemoteFiles, STEAM_MAX_SAVE_BYTES};
use std::io::{Read, Write};

pub struct SteamFiles(pub steamworks::RemoteStorage);

impl RemoteFiles for SteamFiles {
    fn get(&self, name: &str) -> Result<Option<String>, String> {
        let file = self.0.file(name);
        if !file.exists() {
            return Ok(None);
        }
        let mut data = String::new();
        file.read()
            .take((STEAM_MAX_SAVE_BYTES * 2 + 4096) as u64)
            .read_to_string(&mut data)
            .map_err(|e| e.to_string())?;
        if data.len() > STEAM_MAX_SAVE_BYTES * 2 {
            return Err("cloud file too large".into());
        }
        Ok(Some(data))
    }

    fn put(&self, name: &str, data: &str) -> Result<(), String> {
        {
            let mut writer = self.0.file(name).write();
            writer
                .write_all(data.as_bytes())
                .map_err(|e| e.to_string())?;
        }
        // The wrapper's Drop closes the stream without exposing the return code.
        // Verify Steam's local cloud cache before recording a successful upload.
        if self.get(name)?.as_deref() != Some(data) {
            return Err("Steam Cloud write verification failed; local save retained".into());
        }
        Ok(())
    }
}
