//! Native Steamworks lifecycle. SDK calls run on Bevy's main thread.
use crate::{achievement::ACHIEVEMENTS, save::{Preferences, SaveStore}, steam_cloud::{CloudMirror, SteamFiles}};
use bevy::prelude::*;
use std::{collections::HashSet, path::PathBuf, sync::{Arc, Mutex}, time::{Duration, Instant}};
use steamworks::{CallbackHandle, Client, UserStatsStored};

pub const fn app_id() -> u32 { if cfg!(feature="demo") { 0 } else { 0 } }

fn should_check_restart(steam_disabled: bool, read_only: bool, screenshot_mode: bool) -> bool {
    !steam_disabled && !read_only && !screenshot_mode
}

/// Calls `SteamAPI_RestartAppIfNecessary` before engine initialization so
/// launching `mn_adv.exe` directly relaunches through Steam.
pub fn restart_app_if_necessary() -> bool {
    let steam_disabled = std::env::var_os("MN_ADV_STEAM_DISABLE").is_some();
    let read_only = std::env::var_os("MN_ADV_SAVE_ROOT").is_some()
        || std::env::var_os("MN_ADV_STEAM_READ_ONLY").is_some();
    let screenshot_mode = std::env::var_os("MN_ADV_EXIT_AFTER_SCREENSHOT").is_some();
    if !should_check_restart(steam_disabled, read_only, screenshot_mode) {
        return false;
    }
    if steamworks::restart_app_if_necessary(steamworks::AppId(app_id())) {
        eprintln!(
            "[mn-adv Steam] Relaunching through Steam for AppID {}; exiting current process.",
            app_id()
        );
        return true;
    }
    false
}

pub struct SteamIntegration {
    client: Option<Client>,
    _callbacks: Vec<CallbackHandle>,
    results: Arc<Mutex<Vec<bool>>>,
    confirmed: HashSet<String>,
    pending: HashSet<String>,
    in_flight: HashSet<String>,
    last_store: Instant,
    last_tick: Instant,
    last_cloud: Instant,
    mirror: CloudMirror,
    directory: PathBuf,
    account: u64,
    read_only: bool,
    cloud_started: bool,
    status: String,
}

impl SteamIntegration {
    pub fn ui_status(&self) -> crate::build_mode::SteamStatus {
        crate::build_mode::SteamStatus { initialized:self.client.is_some(), read_only:self.read_only }
    }

    /// Called before Bevy creates the graphics device so Steam can hook the overlay.
    pub fn initialize(store: &mut SaveStore) -> Self {
        let now=Instant::now();
        let read_only = std::env::var_os("MN_ADV_SAVE_ROOT").is_some()
            || std::env::var_os("MN_ADV_STEAM_READ_ONLY").is_some();
        let result = if std::env::var_os("MN_ADV_STEAM_DISABLE").is_some() {
            Err("Steam disabled for offline verification".to_string())
        } else { Client::init().map_err(|e|format!("{e:?}")) };
        let mut status;
        let client=match result {
            Ok(client) if client.utils().app_id().0 == app_id() => {
                status="Steam SDK initialized".to_string(); Some(client)
            }
            Ok(_) => { status="Steam AppID mismatch; using local-only mode".into(); None }
            Err(error) => { status=format!("Steam unavailable; using local-only mode: {error}"); None }
        };
        let account=client.as_ref().map(|c|c.user().steam_id().raw()).unwrap_or(0);
        // Never import development/unlocked progress into a Steam user's account.
        if account != 0 && !read_only {
            store.root=Some(store.directory().join("steam").join(account.to_string()));
        }
        let directory=store.directory();
        let results=Arc::new(Mutex::new(Vec::new()));
        let mut callbacks=Vec::new();
        if let Some(client)=&client {
            let results=results.clone();
            callbacks.push(client.register_callback(move |result: UserStatsStored| {
                if result.game_id.app_id().0 == app_id() {
                    if let Ok(mut queue)=results.lock() { queue.push(result.result.is_ok()); }
                }
            }));
            if read_only { status.push_str(" (isolated QA: cloud and achievement writes disabled)"); }
        }
        eprintln!("[mn-adv Steam] {status}");
        let mut integration=Self {
            client, _callbacks:callbacks, results, confirmed:HashSet::new(), pending:HashSet::new(),
            in_flight:HashSet::new(), last_store:now-Duration::from_secs(60), last_tick:now,
            last_cloud:now, mirror:CloudMirror::new(directory.clone()), directory, account,
            read_only, cloud_started:false, status,
        };
        integration.sync_cloud(true);
        // Cloud preferences (especially a manual language choice) take priority.
        // Seed before the title/UI loads preferences, without touching Steam settings.
        if let Some(client) = &integration.client {
            let language = client.apps().current_game_language();
            store.initialize_steam_locale(&language);
            eprintln!("[mn-adv Steam] Game language: {language}; first-launch preference checked");
        }
        integration.write_status();
        integration
    }

    fn write_status(&self) {
        let cloud=self.client.as_ref().map(|c|{
            let storage=c.remote_storage(); storage.is_cloud_enabled_for_app() && storage.is_cloud_enabled_for_account()
        }).unwrap_or(false);
        let _=std::fs::create_dir_all(&self.directory);
        let _=crate::save::write_atomic(&self.directory.join("steam-status.json"),
            &serde_json::json!({"app_id":app_id(),"initialized":self.client.is_some(),
                "read_only":self.read_only,"cloud_enabled":cloud,"message":self.status}).to_string());
    }

    fn sync_cloud(&mut self, startup: bool) {
        if self.read_only { return; }
        let Some(client)=&self.client else { return; };
        if client.user().steam_id().raw()!=self.account { return; }
        let storage=client.remote_storage();
        // Respect both of the user's cloud switches. Never turn either on ourselves.
        if !storage.is_cloud_enabled_for_app() || !storage.is_cloud_enabled_for_account() { return; }
        // Mid-session enabling must not overwrite an already loaded game state.
        let download=startup && !self.cloud_started;
        self.cloud_started=true;
        if let Err(error)=self.mirror.sync(&SteamFiles(storage),download) {
            eprintln!("[mn-adv Steam] Cloud sync deferred; local saves retained: {error}");
        }
    }

    fn achievements(&mut self, prefs: &mut Preferences, store: &SaveStore, force_store: bool) {
        let Some(client)=&self.client else { return; };
        if self.read_only { return; }
        let Ok(mut queue)=self.results.lock() else { return; };
        for success in queue.drain(..) {
            if success {
                for id in self.in_flight.drain() { self.pending.remove(&id); self.confirmed.insert(id); }
            } else {
                self.in_flight.clear(); // Pending IDs remain persisted in Preferences for retry.
            }
        }
        drop(queue);
        // Recover if a callback was lost/disconnected. Do not mark it successful.
        if !self.in_flight.is_empty() && self.last_store.elapsed()>Duration::from_secs(60) {
            self.in_flight.clear();
        }
        let stats=client.user_stats();
        // steamworks-rs 0.13.1 get_achievement_names() panics when Steam reports
        // zero achievements (unpublished Demo schema or stats not ready). Query
        // our stable IDs individually instead: GetAchievement returns Err for
        // unavailable IDs, which we skip and retry without aborting the game.
        let mut changed=false;
        for definition in &ACHIEVEMENTS {
            let id=definition.id;
            if self.confirmed.contains(id) || self.pending.contains(id) { continue; }
            let achievement=stats.achievement(id);
            match achievement.get() {
                Ok(true) => { self.confirmed.insert(id.into()); changed |= prefs.unlocked_achievements.insert(id.into()); }
                Ok(false) if prefs.unlocked_achievements.contains(id) => {
                    if achievement.set().is_ok() { self.pending.insert(id.into()); }
                }
                _ => {} // Stats/schema not ready: retry instead of fabricating success.
            }
        }
        if changed { store.save_preferences(prefs); }
        let ready = force_store || (self.in_flight.is_empty() && self.last_store.elapsed()>Duration::from_secs(15));
        if !self.pending.is_empty() && ready {
            for id in &self.pending { let _=stats.achievement(id).set(); }
            self.last_store=Instant::now();
            if stats.store_stats().is_ok() { self.in_flight=self.pending.clone(); }
        }
    }
}

pub fn tick(mut steam: NonSendMut<SteamIntegration>, mut prefs: ResMut<Preferences>, store: Res<SaveStore>) {
    let Some(client)=steam.client.as_ref() else { return; };
    client.run_callbacks();
    if client.user().steam_id().raw()!=steam.account {
        if !steam.read_only {
            steam.read_only=true;
            steam.status="Steam account changed; restart game to switch account. Remote writes stopped.".into();
            steam.write_status();
        }
        return;
    }
    if steam.last_tick.elapsed()>=Duration::from_secs(2) {
        steam.last_tick=Instant::now();
        steam.achievements(&mut prefs,&store,false);
    }
    if steam.last_cloud.elapsed()>=Duration::from_secs(15) {
        steam.last_cloud=Instant::now(); steam.sync_cloud(false);
    }
}

pub fn flush_on_exit(
    mut steam: NonSendMut<SteamIntegration>,
    mut prefs: ResMut<Preferences>,
    store: Res<SaveStore>,
    mut exits: MessageReader<AppExit>,
) {
    if exits.read().next().is_some() {
        steam.achievements(&mut prefs, &store, true);
        if let Some(client) = steam.client.as_ref() {
            client.run_callbacks();
        }
        steam.sync_cloud(false);
        // Client/CallbackHandle Drop performs SteamAPI_Shutdown when App is dropped.
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn demo_cannot_initialize_as_the_full_game() {
        assert_eq!(super::app_id(),if cfg!(feature="demo"){0}else{0});
    }

    #[test]
    fn restart_check_runs_only_for_normal_steam_launches() {
        assert!(super::should_check_restart(false, false, false));
        assert!(!super::should_check_restart(true, false, false));
        assert!(!super::should_check_restart(false, true, false));
        assert!(!super::should_check_restart(false, false, true));
    }
}
