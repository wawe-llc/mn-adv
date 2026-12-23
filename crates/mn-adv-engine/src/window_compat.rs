//! Release inactive camera swap-chain owners before a Windows surface is resized.
//!
//! Bevy 0.18.1 removes `ExtractedCamera` when the camera's target becomes 0x0
//! (for example, while minimizing). Its resize cleanup queries only cameras
//! which still have `ExtractedCamera`, so an orphaned `ViewTarget` can keep the
//! old DX12 back buffer alive. Do not change graphics backends or vendor Bevy:
//! release just those orphaned targets before the next surface configuration.
use bevy::{
    ecs::system::NonSendMarker,
    prelude::*,
    render::{
        camera::ExtractedCamera,
        view::{ViewTarget, window::create_surfaces},
        Render, RenderApp, RenderSystems,
    },
    window::PrimaryWindow,
};
use std::ffi::c_void;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(name: *const u16) -> *mut c_void;
    fn GetCurrentProcessId() -> u32;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn LoadImageW(
        hinst: *mut c_void,
        name: *const u16,
        img_type: u32,
        cx: i32,
        cy: i32,
        flags: u32,
    ) -> *mut c_void;
    fn GetSystemMetrics(index: i32) -> i32;
    fn SendMessageW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> isize;
    fn EnumWindows(
        callback: unsafe extern "system" fn(isize, isize) -> i32,
        lparam: isize,
    ) -> i32;
    fn GetWindowThreadProcessId(hwnd: isize, process_id: *mut u32) -> u32;
    fn GetWindow(hwnd: isize, cmd: u32) -> isize;
    fn IsWindowVisible(hwnd: isize) -> i32;
    #[cfg(target_pointer_width = "64")]
    fn SetClassLongPtrW(hwnd: isize, index: i32, new_long: isize) -> usize;
    #[cfg(target_pointer_width = "32")]
    fn SetClassLongW(hwnd: isize, index: i32, new_long: isize) -> u32;
}

unsafe fn set_class_icon(hwnd: isize, index: i32, icon: isize) {
    #[cfg(target_pointer_width = "64")]
    unsafe {
        SetClassLongPtrW(hwnd, index, icon);
    }
    #[cfg(target_pointer_width = "32")]
    unsafe {
        SetClassLongW(hwnd, index, icon);
    }
}

pub struct WindowSurfaceCompatPlugin;

impl Plugin for WindowSurfaceCompatPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, apply_exe_window_icon);
        if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
            render_app.add_systems(
                Render,
                release_orphaned_view_targets
                    .in_set(RenderSystems::ManageViews)
                    .before(create_surfaces),
            );
        }
    }
}

struct IconApplyCtx {
    pid: u32,
    small: isize,
    big: isize,
    applied_count: usize,
    last_hwnd: isize,
}

unsafe extern "system" fn set_icon_on_window(hwnd: isize, lparam: isize) -> i32 {
    unsafe {
        const GW_OWNER: u32 = 4;
        const WM_SETICON: u32 = 0x0080;
        const ICON_SMALL: usize = 0;
        const ICON_BIG: usize = 1;
        const GCLP_HICON: i32 = -14;
        const GCLP_HICONSM: i32 = -34;
        let ctx = &mut *(lparam as *mut IconApplyCtx);
        let mut win_pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut win_pid);
        if win_pid != ctx.pid || IsWindowVisible(hwnd) == 0 || GetWindow(hwnd, GW_OWNER) != 0 {
            return 1;
        }
        if ctx.small != 0 {
            SendMessageW(hwnd, WM_SETICON, ICON_SMALL, ctx.small);
            set_class_icon(hwnd, GCLP_HICONSM, ctx.small);
        }
        if ctx.big != 0 {
            SendMessageW(hwnd, WM_SETICON, ICON_BIG, ctx.big);
            set_class_icon(hwnd, GCLP_HICON, ctx.big);
        }
        ctx.applied_count += 1;
        ctx.last_hwnd = hwnd;
    }
    1
}

fn apply_exe_window_icon(
    mut applied: Local<bool>,
    mut retries: Local<u32>,
    windows: Query<Entity, With<PrimaryWindow>>,
    // Keep this on the main UI thread that owns the winit HWND so synchronous
    // SendMessageW(WM_SETICON) cannot deadlock against the Update schedule.
    _main_thread: NonSendMarker,
) {
    if *applied || windows.is_empty() {
        return;
    }
    const IMAGE_ICON: u32 = 1;
    const LR_SHARED: u32 = 0x8000;
    const SM_CXICON: i32 = 11;
    const SM_CYICON: i32 = 12;
    const SM_CXSMICON: i32 = 49;
    const SM_CYSMICON: i32 = 50;
    unsafe {
        let hinst = GetModuleHandleW(std::ptr::null());
        // Resource ID 1 matches `1 ICON "mn_adv.ico"` in crates/game/mn_adv.rc.
        let res_id = 1usize as *const u16;
        let cx_sm = GetSystemMetrics(SM_CXSMICON).max(16);
        let cy_sm = GetSystemMetrics(SM_CYSMICON).max(16);
        let cx_big = GetSystemMetrics(SM_CXICON).max(32);
        let cy_big = GetSystemMetrics(SM_CYICON).max(32);
        let small = LoadImageW(hinst, res_id, IMAGE_ICON, cx_sm, cy_sm, LR_SHARED) as isize;
        let big = LoadImageW(hinst, res_id, IMAGE_ICON, cx_big, cy_big, LR_SHARED) as isize;
        if small == 0 && big == 0 {
            warn!("Embedded EXE icon resource #1 could not be loaded");
            *applied = true;
            return;
        }
        let mut ctx = IconApplyCtx {
            pid: GetCurrentProcessId(),
            small,
            big,
            applied_count: 0,
            last_hwnd: 0,
        };
        EnumWindows(set_icon_on_window, (&mut ctx as *mut IconApplyCtx) as isize);
        if ctx.applied_count > 0 {
            *applied = true;
            info!(
                "Applied EXE window icon to {} window(s) (hwnd=0x{:x}, small=0x{:x}, big=0x{:x})",
                ctx.applied_count, ctx.last_hwnd, small, big
            );
        } else {
            *retries += 1;
            if *retries >= 120 {
                warn!("Timed out waiting for visible top-level window to apply EXE icon");
                *applied = true;
            }
        }
    }
}

fn release_orphaned_view_targets(world: &mut World) {
    // An exclusive system removes components immediately; no deferred command
    // or texture owner is allowed to survive into `create_surfaces`.
    let released = release_orphaned_components::<ViewTarget, ExtractedCamera>(world);
    if released > 0 {
        info!("Released {released} inactive render view target(s) before surface preparation");
    }
}

fn release_orphaned_components<Target: Component, Camera: Component>(world: &mut World) -> usize {
    let mut query = world.query_filtered::<Entity, (With<Target>, Without<Camera>)>();
    let orphaned: Vec<_> = query.iter(world).collect();
    for &entity in &orphaned {
        world.entity_mut(entity).remove::<Target>();
    }
    orphaned.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};

    #[derive(Component)]
    struct ActiveCamera;

    #[derive(Component)]
    struct TargetOwner(Arc<AtomicUsize>);

    impl Drop for TargetOwner {
        fn drop(&mut self) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    #[test]
    fn orphaned_back_buffer_owner_is_dropped_immediately() {
        let mut world = World::new();
        let dropped = Arc::new(AtomicUsize::new(0));
        let orphan = world.spawn(TargetOwner(dropped.clone())).id();
        assert_eq!(release_orphaned_components::<TargetOwner, ActiveCamera>(&mut world), 1);
        assert!(world.get::<TargetOwner>(orphan).is_none());
        assert_eq!(dropped.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn active_camera_targets_are_not_released() {
        let mut world = World::new();
        let dropped = Arc::new(AtomicUsize::new(0));
        let active = world.spawn((ActiveCamera, TargetOwner(dropped.clone()))).id();
        world.spawn_empty();
        assert_eq!(release_orphaned_components::<TargetOwner, ActiveCamera>(&mut world), 0);
        assert!(world.get::<TargetOwner>(active).is_some());
        assert_eq!(dropped.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn restored_camera_keeps_its_new_target_across_following_frames() {
        let mut world = World::new();
        let dropped = Arc::new(AtomicUsize::new(0));
        let camera = world.spawn((ActiveCamera, TargetOwner(dropped.clone()))).id();
        world.entity_mut(camera).remove::<ActiveCamera>();
        assert_eq!(release_orphaned_components::<TargetOwner, ActiveCamera>(&mut world), 1);
        world.entity_mut(camera).insert((ActiveCamera, TargetOwner(dropped.clone())));
        for _ in 0..3 {
            assert_eq!(release_orphaned_components::<TargetOwner, ActiveCamera>(&mut world), 0);
        }
        assert_eq!(dropped.load(Ordering::SeqCst), 1);
        assert!(world.get::<TargetOwner>(camera).is_some());
    }
}
