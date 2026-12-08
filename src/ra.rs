// the retroachievements api integration!!!

#[cfg(not(all(not(target_arch = "wasm32"), feature = "desktop")))]
pub fn compute_ra_hashes(_filepath: &str, _rom: &[u8]) {}

#[cfg(not(all(not(target_arch = "wasm32"), feature = "desktop")))]
pub fn is_logged_in() -> bool { false }

#[cfg(not(all(not(target_arch = "wasm32"), feature = "desktop")))]
pub fn hardcore_active() -> bool { false }

#[cfg(not(all(not(target_arch = "wasm32"), feature = "desktop")))]
pub fn serialize_progress() -> Vec<u8> { Vec::new() }

#[cfg(not(all(not(target_arch = "wasm32"), feature = "desktop")))]
pub fn deserialize_progress(_data: &[u8]) {}

#[cfg(all(not(target_arch = "wasm32"), feature = "desktop"))]
pub use desktop::*;

#[cfg(all(not(target_arch = "wasm32"), feature = "desktop"))]
mod desktop {
use std::collections::HashMap;
use std::ffi::{c_char, c_void, CStr, CString};
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex};

#[allow(dead_code)]
pub const RC_CONSOLE_NINTENDO: u32 = 7;

pub const RC_CLIENT_EVENT_ACHIEVEMENT_TRIGGERED: u32 = 1;
pub const RC_CLIENT_EVENT_LEADERBOARD_STARTED: u32 = 2;
pub const RC_CLIENT_EVENT_LEADERBOARD_FAILED: u32 = 3;
pub const RC_CLIENT_EVENT_LEADERBOARD_SUBMITTED: u32 = 4;
pub const RC_CLIENT_EVENT_ACHIEVEMENT_CHALLENGE_INDICATOR_SHOW: u32 = 5;
pub const RC_CLIENT_EVENT_ACHIEVEMENT_CHALLENGE_INDICATOR_HIDE: u32 = 6;
pub const RC_CLIENT_EVENT_ACHIEVEMENT_PROGRESS_INDICATOR_SHOW: u32 = 7;
pub const RC_CLIENT_EVENT_ACHIEVEMENT_PROGRESS_INDICATOR_HIDE: u32 = 8;
pub const RC_CLIENT_EVENT_ACHIEVEMENT_PROGRESS_INDICATOR_UPDATE: u32 = 9;
pub const RC_CLIENT_EVENT_LEADERBOARD_TRACKER_SHOW: u32 = 10;
pub const RC_CLIENT_EVENT_LEADERBOARD_TRACKER_HIDE: u32 = 11;
pub const RC_CLIENT_EVENT_LEADERBOARD_TRACKER_UPDATE: u32 = 12;
pub const RC_CLIENT_EVENT_LEADERBOARD_SCOREBOARD: u32 = 13;
pub const RC_CLIENT_EVENT_RESET: u32 = 14;
pub const RC_CLIENT_EVENT_GAME_COMPLETED: u32 = 15;

#[allow(dead_code)]
pub const RC_CLIENT_LOG_LEVEL_INFO: i32 = 3;
pub const RC_CLIENT_LOG_LEVEL_VERBOSE: i32 = 4;

const RC_CLIENT_CATEGORY_CORE: i32 = 1;
const RC_CLIENT_ACHIEVEMENT_LIST_GROUPING_LOCK_STATE: i32 = 0;
const RC_CLIENT_ACHIEVEMENT_STATE_UNLOCKED: u8 = 2;
const RC_CLIENT_ACHIEVEMENT_STATE_DISABLED: u8 = 3;

const HASH_BUF_SIZE: usize = 512;
const RC_API_SERVER_RESPONSE_RETRYABLE_CLIENT_ERROR: i32 = -2;

#[cfg_attr(not(target_arch = "wasm32"), link(name = "rcheevos", kind = "static"))]
unsafe extern "C" {
    fn rc_hash_initialize_iterator(
        iterator: *mut u8,
        path: *const c_char,
        buffer: *const u8,
        buffer_size: usize,
    );
    fn rc_hash_iterate(hash: *mut u8, iterator: *mut u8) -> i32;
    fn rc_hash_destroy_iterator(iterator: *mut u8);

    fn rc_client_create(
        read_memory_function: unsafe extern "C" fn(u32, *mut u8, u32, *mut rc_client_opaque) -> u32,
        server_call_function: unsafe extern "C" fn(*const rc_api_request_t, RcServerCallback, *mut c_void, *mut rc_client_opaque),
    ) -> *mut rc_client_opaque;
    fn rc_client_destroy(client: *mut rc_client_opaque);
    fn rc_client_set_hardcore_enabled(client: *mut rc_client_opaque, enabled: i32);
#[allow(dead_code)]
fn rc_client_get_hardcore_enabled(client: *const rc_client_opaque) -> i32;
    fn rc_client_set_event_handler(client: *mut rc_client_opaque, handler: RcEventHandler);
    fn rc_client_enable_logging(
        client: *mut rc_client_opaque,
        level: i32,
        callback: RcMessageCallback,
    );
    fn rc_client_begin_login_with_password(
        client: *mut rc_client_opaque,
        username: *const c_char,
        password: *const c_char,
        callback: RcClientCallback,
        callback_userdata: *mut c_void,
    ) -> *mut c_void;
    fn rc_client_begin_login_with_token(
        client: *mut rc_client_opaque,
        username: *const c_char,
        token: *const c_char,
        callback: RcClientCallback,
        callback_userdata: *mut c_void,
    ) -> *mut c_void;
    fn rc_client_logout(client: *mut rc_client_opaque);
    fn rc_client_begin_load_game(
        client: *mut rc_client_opaque,
        hash: *const c_char,
        callback: RcClientCallback,
        callback_userdata: *mut c_void,
    ) -> *mut c_void;
    fn rc_client_unload_game(client: *mut rc_client_opaque);
    fn rc_client_is_game_loaded(client: *const rc_client_opaque) -> i32;
    fn rc_client_reset(client: *mut rc_client_opaque);
    fn rc_client_do_frame(client: *mut rc_client_opaque);
    fn rc_client_idle(client: *mut rc_client_opaque);
    fn rc_client_get_user_info(client: *const rc_client_opaque) -> *const RcClientUser;
    fn rc_client_get_game_info(client: *const rc_client_opaque) -> *const RcClientGame;
    fn rc_client_get_leaderboard_info(client: *const rc_client_opaque, id: u32) -> *const RcClientLeaderboard;
    fn rc_client_has_rich_presence(client: *mut rc_client_opaque) -> i32;
    fn rc_client_get_rich_presence_message(client: *mut rc_client_opaque, buffer: *mut u8, buffer_size: usize) -> usize;
    fn rc_client_create_achievement_list(
        client: *mut rc_client_opaque,
        category: i32,
        grouping: i32,
    ) -> *mut RcClientAchievementList;
    fn rc_client_destroy_achievement_list(list: *mut RcClientAchievementList);
    fn rc_client_progress_size(client: *const rc_client_opaque) -> usize;
    fn rc_client_serialize_progress_sized(client: *mut rc_client_opaque, buffer: *mut u8, buffer_size: usize) -> i32;
    fn rc_client_deserialize_progress_sized(client: *mut rc_client_opaque, serialized: *const u8, serialized_size: usize) -> i32;
}

#[repr(C)]
pub struct rc_client_opaque {
    _private: [u8; 0],
}

#[repr(C)]
struct rc_api_request_t {
    url: *const c_char,
    post_data: *const c_char,
    content_type: *const c_char,
    buffer: [u8; 64],
}

type RcServerCallback = unsafe extern "C" fn(*const RcApiServerResponse, *mut c_void);
type RcClientCallback = unsafe extern "C" fn(i32, *const c_char, *mut rc_client_opaque, *mut c_void);
type RcEventHandler = unsafe extern "C" fn(*const RcClientEvent, *mut rc_client_opaque);
type RcMessageCallback = unsafe extern "C" fn(*const c_char, *const rc_client_opaque);

unsafe extern "C" fn log_callback(message: *const c_char, _client: *const rc_client_opaque) {
    if !message.is_null() {
        let msg = CStr::from_ptr(message).to_string_lossy();
        println!("[RA] log: {}", msg);
    }
}

#[repr(C)]
struct RcApiServerResponse {
    body: *const c_char,
    body_length: usize,
    http_status_code: i32,
}

#[repr(C)]
struct RcClientUser {
    display_name: *const c_char,
    username: *const c_char,
    token: *const c_char,
    score: u32,
    score_softcore: u32,
    num_unread_messages: u32,
    avatar_url: *const c_char,
    avatar_last_updated: i64,
}


#[repr(C)]
struct RcClientGame {
    id: u32,
    console_id: u32,
    title: *const c_char,
    hash: *const c_char,
    badge_name: *const c_char,
    badge_url: *const c_char,
}

#[repr(C)]
struct RcClientAchievementBucket {
    achievements: *const *const RcClientAchievement,
    num_achievements: u32,
    label: *const c_char,
    subset_id: u32,
    bucket_type: u8,
}

#[repr(C)]
struct RcClientAchievementList {
    buckets: *const RcClientAchievementBucket,
    num_buckets: u32,
}

#[repr(C)]
struct RcClientAchievement {
    title: *const c_char,
    description: *const c_char,
    badge_name: [u8; 8],
    measured_progress: [u8; 24],
    measured_percent: f32,
    id: u32,
    points: u32,
    unlock_time: i64,
    state: u8,
    category: u8,
    bucket: u8,
    unlocked: u8,
    rarity: f32,
    rarity_hardcore: f32,
    kind: u8,
    badge_url: *const c_char,
    badge_locked_url: *const c_char,
}

#[repr(C)]
struct RcClientLeaderboard {
    title: *const c_char,
    description: *const c_char,
    tracker_value: *const c_char,
    id: u32,
    state: u8,
    format: u8,
    lower_is_better: u8,
}

#[repr(C)]
struct RcClientLeaderboardTracker {
    display: [u8; 24],
    id: u32,
}

#[repr(C)]
struct RcClientLeaderboardScoreboardEntry {
    username: *const c_char,
    rank: u32,
    score: [u8; 24],
}

#[repr(C)]
struct RcClientLeaderboardScoreboard {
    leaderboard_id: u32,
    submitted_score: [u8; 24],
    best_score: [u8; 24],
    new_rank: u32,
    num_entries: u32,
    top_entries: *mut RcClientLeaderboardScoreboardEntry,
    num_top_entries: u32,
}

#[repr(C)]
struct RcClientEvent {
    kind: u32,
    achievement: *mut RcClientAchievement,
    leaderboard: *mut RcClientLeaderboard,
    leaderboard_tracker: *mut RcClientLeaderboardTracker,
    leaderboard_scoreboard: *mut RcClientLeaderboardScoreboard,
    server_error: *mut c_void,
    subset: *mut c_void,
}

static EMU_THREAD_PTR: AtomicU64 = AtomicU64::new(0);

pub fn set_emu_thread_ptr(ptr: u64) {
    EMU_THREAD_PTR.store(ptr, Ordering::Relaxed);
}

pub fn clear_emu_thread_ptr() {
    EMU_THREAD_PTR.store(0, Ordering::Relaxed);
}

unsafe extern "C" fn read_memory_callback(
    address: u32,
    buffer: *mut u8,
    num_bytes: u32,
    _client: *mut rc_client_opaque,
) -> u32 {
    let emu = EMU_THREAD_PTR.load(Ordering::Relaxed) as *const Emulator;
    if emu.is_null() || buffer.is_null() {
        return 0;
    }
    let emu = &*emu;

    let addr = address as usize;
    let num = num_bytes as usize;
    match addr {
        0x0000..=0x1FFF => {
            let base = addr & 0x7FF;
            let ram = &emu.ram;
            for i in 0..num {
                *buffer.add(i) = ram[(base + i) & 0x7FF];
            }
            num as u32
        }
        0x6000..=0x7FFF => {
            let cart = match emu.cart.as_ref() {
                Some(c) => c,
                None => return 0,
            };
            if cart.prg_ram.is_empty() {
                return 0;
            }
            let ram_len = cart.prg_ram.len();
            let offset = (addr - 0x6000) % ram_len;
            for i in 0..num {
                let idx = (offset + i) % ram_len;
                *buffer.add(i) = cart.prg_ram[idx];
            }
            num as u32
        }
        _ => 0,
    }
}

unsafe extern "C" fn server_call_callback(
    request: *const rc_api_request_t,
    callback: RcServerCallback,
    callback_data: *mut c_void,
    _client: *mut rc_client_opaque,
) {
    let req = &*request;
    let url = if req.url.is_null() {
        String::new()
    } else {
        CStr::from_ptr(req.url).to_string_lossy().into_owned()
    };
    let post_data = if req.post_data.is_null() {
        None
    } else {
        Some(CStr::from_ptr(req.post_data).to_string_lossy().into_owned())
    };

    let callback_data_addr = callback_data as usize;

    std::thread::spawn(move || {
        let callback_data = callback_data_addr as *mut c_void;
        let award_info = post_data
            .as_deref()
            .and_then(parse_award_achievement_params);

        let (status_code, body) = match perform_http(&url, post_data.as_deref()) {
            Ok((code, b)) => (code, b),
            Err(e) => {
                eprintln!("[RA] HTTP error for {}: {}", url, e);
                (RC_API_SERVER_RESPONSE_RETRYABLE_CLIENT_ERROR, Vec::new())
            }
        };

        if let Some((ref username, achievement_id, hardcore)) = award_info {
            let is_retryable_failure = status_code == RC_API_SERVER_RESPONSE_RETRYABLE_CLIENT_ERROR
                || status_code == 408
                || status_code == 429
                || (500..600).contains(&status_code);
            if is_retryable_failure {
                if let Some(ref data) = post_data {
                    enqueue_offline_unlock(username, achievement_id, hardcore, &url, data);
                }
            } else if status_code == 200 {
                remove_offline_unlock(username, achievement_id, hardcore);
                try_flush_offline_queue(false);
            }
        } else if status_code == 200 {
            try_flush_offline_queue(false);
        }

        let resp = RcApiServerResponse {
            body: body.as_ptr() as *const c_char,
            body_length: body.len(),
            http_status_code: status_code,
        };
        callback(&resp, callback_data);
    });
}

fn perform_http(url: &str, post_data: Option<&str>) -> Result<(i32, Vec<u8>), String> {
    let config = ureq::Agent::config_builder()
        .tls_config(
            ureq::tls::TlsConfig::builder()
                .provider(ureq::tls::TlsProvider::NativeTls)
                .build(),
        )
        .timeout_global(Some(std::time::Duration::from_secs(15)))
        .http_status_as_error(false)
        .build();
    let agent = ureq::Agent::new_with_config(config);
    const USER_AGENT: &str = concat!("AccuNES/v", env!("CARGO_PKG_VERSION"));
    let result = match post_data {
        Some(data) => agent
            .post(url)
            .header("Content-Type", "application/x-www-form-urlencoded")
            .header("User-Agent", USER_AGENT)
            .send(data),
        None => agent.get(url).header("User-Agent", USER_AGENT).call(),
    };

    match result {
        Ok(mut resp) => {
            use std::io::Read;
            let status = resp.status().as_u16() as i32;
            let mut bytes = Vec::new();
            resp.body_mut()
                .as_reader()
                .take(4 * 1024 * 1024)
                .read_to_end(&mut bytes)
                .map_err(|e| e.to_string())?;
            Ok((status, bytes))
        }
        Err(e) => Err(e.to_string()),
    }
}

unsafe extern "C" fn event_handler(event: *const RcClientEvent, client: *mut rc_client_opaque) {
    let event = &*event;
    match event.kind {
        RC_CLIENT_EVENT_ACHIEVEMENT_TRIGGERED => {
            if !event.achievement.is_null() {
                let a = &*event.achievement;
                let title = cstr_lossy(a.title);
                let desc = cstr_lossy(a.description);
                let points = a.points;
                let hardcore = HARDCORE_ACTIVE.load(Ordering::Relaxed);
                println!(
                    "[RA] Achievement unlocked: {} ({}) — {} points, {} mode",
                    title,
                    desc,
                    points,
                    if hardcore { "hardcore" } else { "softcore" }
                );
                TOASTS.lock().unwrap().push(RaToast {
                    title,
                    description: desc,
                    points,
                    hardcore,
                    badge_url: cstr_lossy(a.badge_url),
                    header_override: None,
                    footer_override: None,
                });
            }
        }
        RC_CLIENT_EVENT_LEADERBOARD_STARTED => {
            if !event.leaderboard.is_null() {
                let lb = &*event.leaderboard;
                let title = cstr_lossy(lb.title);
                let desc = cstr_lossy(lb.description);
                println!("[RA] Leaderboard started: {} ({})", title, desc);
                TOASTS.lock().unwrap().push(RaToast {
                    title,
                    description: desc.clone(),
                    points: 0,
                    hardcore: HARDCORE_ACTIVE.load(Ordering::Relaxed),
                    badge_url: game_badge_url(client),
                    header_override: Some("Leaderboard Attempt Started".to_string()),
                    footer_override: Some(desc),
                });
            }
        }
        RC_CLIENT_EVENT_LEADERBOARD_FAILED => {
            if !event.leaderboard.is_null() {
                let lb = &*event.leaderboard;
                let title = cstr_lossy(lb.title);
                println!("[RA] Leaderboard failed: {}", title);
                TOASTS.lock().unwrap().push(RaToast {
                    title,
                    description: String::new(),
                    points: 0,
                    hardcore: HARDCORE_ACTIVE.load(Ordering::Relaxed),
                    badge_url: game_badge_url(client),
                    header_override: Some("Leaderboard Attempt Failed".to_string()),
                    footer_override: Some("Attempt canceled or failed".to_string()),
                });
            }
        }
        RC_CLIENT_EVENT_LEADERBOARD_SUBMITTED => {
            if !event.leaderboard.is_null() {
                let lb = &*event.leaderboard;
                let title = cstr_lossy(lb.title);
                let val = cstr_lossy(lb.tracker_value);
                println!("[RA] Leaderboard submitted: {} ({})", title, val);
                TOASTS.lock().unwrap().push(RaToast {
                    title,
                    description: val.clone(),
                    points: 0,
                    hardcore: HARDCORE_ACTIVE.load(Ordering::Relaxed),
                    badge_url: game_badge_url(client),
                    header_override: Some("Leaderboard Score Submitted".to_string()),
                    footer_override: Some(if val.is_empty() {
                        "Score submitted".to_string()
                    } else {
                        format!("Score: {}", val)
                    }),
                });
            }
        }
        RC_CLIENT_EVENT_LEADERBOARD_SCOREBOARD => {
            if !event.leaderboard_scoreboard.is_null() {
                let sb = &*event.leaderboard_scoreboard;
                let submitted = cstr_fixed(&sb.submitted_score);
                let best = cstr_fixed(&sb.best_score);
                let lb_title = if !event.leaderboard.is_null() {
                    cstr_lossy((*event.leaderboard).title)
                } else if !client.is_null() {
                    let info = rc_client_get_leaderboard_info(client, sb.leaderboard_id);
                    if !info.is_null() {
                        cstr_lossy((*info).title)
                    } else {
                        format!("Leaderboard #{}", sb.leaderboard_id)
                    }
                } else {
                    format!("Leaderboard #{}", sb.leaderboard_id)
                };
                println!(
                    "[RA] Leaderboard scoreboard: {} — {} (Rank #{} of {}, Best: {})",
                    lb_title, submitted, sb.new_rank, sb.num_entries, best
                );
                TOASTS.lock().unwrap().push(RaToast {
                    title: lb_title,
                    description: submitted.clone(),
                    points: 0,
                    hardcore: HARDCORE_ACTIVE.load(Ordering::Relaxed),
                    badge_url: game_badge_url(client),
                    header_override: Some(format!("Rank #{} / {}", sb.new_rank, sb.num_entries)),
                    footer_override: Some(format!("Score: {} (Best: {})", submitted, best)),
                });
            }
        }
        RC_CLIENT_EVENT_LEADERBOARD_TRACKER_SHOW
        | RC_CLIENT_EVENT_LEADERBOARD_TRACKER_UPDATE => {
            if !event.leaderboard_tracker.is_null() {
                let tr = &*event.leaderboard_tracker;
                let display = cstr_fixed(&tr.display);
                let mut list = LEADERBOARD_TRACKERS.lock().unwrap();
                if let Some(existing) = list.iter_mut().find(|t| t.id == tr.id) {
                    existing.display = display;
                } else {
                    list.push(RaLeaderboardTracker {
                        id: tr.id,
                        display,
                    });
                }
            }
        }
        RC_CLIENT_EVENT_LEADERBOARD_TRACKER_HIDE => {
            if !event.leaderboard_tracker.is_null() {
                let id = (*event.leaderboard_tracker).id;
                LEADERBOARD_TRACKERS.lock().unwrap().retain(|t| t.id != id);
            }
        }
        RC_CLIENT_EVENT_GAME_COMPLETED => {
            let hardcore = HARDCORE_ACTIVE.load(Ordering::Relaxed);
            let title = if !client.is_null() {
                let g = rc_client_get_game_info(client);
                if !g.is_null() {
                    cstr_lossy((*g).title)
                } else {
                    "Game Completed".to_string()
                }
            } else {
                "Game Completed".to_string()
            };
            TOASTS.lock().unwrap().push(RaToast {
                title,
                description: String::new(),
                points: 0,
                hardcore,
                badge_url: game_badge_url(client),
                header_override: Some(if hardcore {
                    "Game Mastered!".to_string()
                } else {
                    "Game Completed!".to_string()
                }),
                footer_override: Some("All core achievements unlocked".to_string()),
            });
        }
        RC_CLIENT_EVENT_RESET => {
            RESET_REQUESTED.store(true, Ordering::Relaxed);
            println!("[RA] Reset requested (hardcore rules violated)");
        }
        RC_CLIENT_EVENT_ACHIEVEMENT_CHALLENGE_INDICATOR_SHOW => {
            if !event.achievement.is_null() {
                let a = &*event.achievement;
                let ind = RaChallengeIndicator {
                    id: a.id,
                    title: cstr_lossy(a.title),
                    badge_url: cstr_lossy(a.badge_url),
                    measured_progress: cstr_fixed(&a.measured_progress),
                };
                let mut list = CHALLENGE_INDICATORS.lock().unwrap();
                if !list.iter().any(|c| c.id == ind.id) {
                    list.push(ind);
                }
            }
        }
        RC_CLIENT_EVENT_ACHIEVEMENT_CHALLENGE_INDICATOR_HIDE => {
            if !event.achievement.is_null() {
                let id = (*event.achievement).id;
                CHALLENGE_INDICATORS.lock().unwrap().retain(|c| c.id != id);
            }
        }
        RC_CLIENT_EVENT_ACHIEVEMENT_PROGRESS_INDICATOR_SHOW
        | RC_CLIENT_EVENT_ACHIEVEMENT_PROGRESS_INDICATOR_UPDATE => {
            if !event.achievement.is_null() {
                let a = &*event.achievement;
                *PROGRESS_INDICATOR.lock().unwrap() = Some(RaProgressIndicator {
                    id: a.id,
                    title: cstr_lossy(a.title),
                    badge_url: cstr_lossy(a.badge_url),
                    measured_progress: cstr_fixed(&a.measured_progress),
                    measured_percent: a.measured_percent,
                });
            }
        }
        RC_CLIENT_EVENT_ACHIEVEMENT_PROGRESS_INDICATOR_HIDE => {
            *PROGRESS_INDICATOR.lock().unwrap() = None;
        }
        _ => {}
    }
}

unsafe fn game_badge_url(client: *mut rc_client_opaque) -> String {
    if client.is_null() {
        return String::new();
    }
    let g = rc_client_get_game_info(client);
    if g.is_null() {
        String::new()
    } else {
        cstr_lossy((*g).badge_url)
    }
}

pub struct RaToast {
    pub title: String,
    pub description: String,
    pub points: u32,
    pub hardcore: bool,
    pub badge_url: String,
    pub header_override: Option<String>,
    pub footer_override: Option<String>,
}

static TOASTS: Mutex<Vec<RaToast>> = Mutex::new(Vec::new());

pub fn take_toasts() -> Vec<RaToast> {
    std::mem::take(&mut TOASTS.lock().unwrap())
}

pub struct RaChallengeIndicator {
    pub id: u32,
    pub title: String,
    pub badge_url: String,
    pub measured_progress: String,
}

pub struct RaProgressIndicator {
    pub id: u32,
    pub title: String,
    pub badge_url: String,
    pub measured_progress: String,
    pub measured_percent: f32,
}

pub struct RaLeaderboardTracker {
    pub id: u32,
    pub display: String,
}

static CHALLENGE_INDICATORS: Mutex<Vec<RaChallengeIndicator>> = Mutex::new(Vec::new());
static PROGRESS_INDICATOR: Mutex<Option<RaProgressIndicator>> = Mutex::new(None);
static LEADERBOARD_TRACKERS: Mutex<Vec<RaLeaderboardTracker>> = Mutex::new(Vec::new());

pub fn get_challenge_indicators_snapshot() -> Vec<(u32, String, String, String)> {
    CHALLENGE_INDICATORS.lock().unwrap().iter().map(|c| (c.id, c.title.clone(), c.badge_url.clone(), c.measured_progress.clone())).collect()
}

pub fn get_progress_indicator_snapshot() -> Option<(u32, String, String, String, f32)> {
    PROGRESS_INDICATOR.lock().unwrap().as_ref().map(|p| (p.id, p.title.clone(), p.badge_url.clone(), p.measured_progress.clone(), p.measured_percent))
}

pub fn get_leaderboard_trackers_snapshot() -> Vec<(u32, String)> {
    LEADERBOARD_TRACKERS.lock().unwrap().iter().map(|t| (t.id, t.display.clone())).collect()
}

pub fn get_rich_presence() -> Option<String> {
    let client = client_ptr();
    if client.is_null() || !game_loaded() {
        return None;
    }
    unsafe {
        if rc_client_has_rich_presence(client) == 0 {
            return None;
        }
        let mut buf = [0u8; 256];
        let len = rc_client_get_rich_presence_message(client, buf.as_mut_ptr(), buf.len());
        if len == 0 {
            return None;
        }
        let msg = cstr_fixed(&buf[..len.min(buf.len())]);
        if msg.is_empty() {
            None
        } else {
            Some(msg)
        }
    }
}

pub fn serialize_progress() -> Vec<u8> {
    let client = client_ptr();
    if client.is_null() || !game_loaded() {
        return Vec::new();
    }
    unsafe {
        let size = rc_client_progress_size(client);
        if size == 0 {
            return Vec::new();
        }
        let mut buf = vec![0u8; size];
        let res = rc_client_serialize_progress_sized(client, buf.as_mut_ptr(), size);
        if res == 0 {
            buf
        } else {
            Vec::new()
        }
    }
}

pub fn deserialize_progress(data: &[u8]) {
    if data.is_empty() {
        return;
    }
    let client = client_ptr();
    if client.is_null() || !game_loaded() {
        return;
    }
    unsafe {
        rc_client_deserialize_progress_sized(client, data.as_ptr(), data.len());
    }
}

pub struct RaAchievement {
    pub id: u32,
    pub title: String,
    pub description: String,
    pub points: u32,
    pub unlocked: bool,
    pub disabled: bool,
    pub measured_progress: String,
    pub badge_url: String,
    pub badge_locked_url: String,
}

fn cstr_fixed(p: &[u8]) -> String {
    let end = p.iter().position(|&b| b == 0).unwrap_or(p.len());
    String::from_utf8_lossy(&p[..end]).into_owned()
}

pub fn get_achievements() -> Vec<RaAchievement> {
    let client = client_ptr();
    if client.is_null() || !game_loaded() {
        return Vec::new();
    }
    unsafe {
        let list = rc_client_create_achievement_list(
            client,
            RC_CLIENT_CATEGORY_CORE,
            RC_CLIENT_ACHIEVEMENT_LIST_GROUPING_LOCK_STATE,
        );
        if list.is_null() {
            return Vec::new();
        }
        let mut out = Vec::new();
        let l = &*list;
        for b in 0..l.num_buckets as usize {
            let bucket = &*l.buckets.add(b);
            for a in 0..bucket.num_achievements as usize {
                let ap = *bucket.achievements.add(a);
                if ap.is_null() {
                    continue;
                }
                let a = &*ap;
                out.push(RaAchievement {
                    id: a.id,
                    title: cstr_lossy(a.title),
                    description: cstr_lossy(a.description),
                    points: a.points,
                    unlocked: a.state == RC_CLIENT_ACHIEVEMENT_STATE_UNLOCKED,
                    disabled: a.state == RC_CLIENT_ACHIEVEMENT_STATE_DISABLED,
                    measured_progress: cstr_fixed(&a.measured_progress),
                    badge_url: cstr_lossy(a.badge_url),
                    badge_locked_url: cstr_lossy(a.badge_locked_url),
                });
            }
        }
        rc_client_destroy_achievement_list(list);
        out
    }
}

unsafe fn cstr_lossy(p: *const c_char) -> String {
    if p.is_null() {
        String::new()
    } else {
        CStr::from_ptr(p).to_string_lossy().into_owned()
    }
}

unsafe extern "C" fn login_callback(
    result: i32,
    error_message: *const c_char,
    _client: *mut rc_client_opaque,
    userdata: *mut c_void,
) {
    let slot = userdata as *const LoginResultSlot;
    if !slot.is_null() {
        (*slot).0.lock().unwrap().replace(LoginOutcome {
            result,
            error: if error_message.is_null() {
                None
            } else {
                Some(CStr::from_ptr(error_message).to_string_lossy().into_owned())
            },
        });
    }
}

pub struct LoginOutcome {
    pub result: i32,
    pub error: Option<String>,
}

pub struct LoginResultSlot(pub Mutex<Option<LoginOutcome>>);
pub struct LoadResultSlot(pub Mutex<Option<LoginOutcome>>);

unsafe extern "C" fn load_game_callback(
    result: i32,
    error_message: *const c_char,
    _client: *mut rc_client_opaque,
    userdata: *mut c_void,
) {
    let slot = userdata as *const LoadResultSlot;
    if !slot.is_null() {
        (*slot).0.lock().unwrap().replace(LoginOutcome {
            result,
            error: if error_message.is_null() {
                None
            } else {
                Some(CStr::from_ptr(error_message).to_string_lossy().into_owned())
            },
        });
    }
}

static CLIENT: AtomicPtr<rc_client_opaque> = AtomicPtr::new(std::ptr::null_mut());
static HARDCORE_ACTIVE: AtomicBool = AtomicBool::new(false);
static RESET_REQUESTED: AtomicBool = AtomicBool::new(false);

pub fn is_logged_in() -> bool {
    let client = client_ptr();
    if client.is_null() {
        return false;
    }
    unsafe {
        let user = rc_client_get_user_info(client);
        !user.is_null()
    }
}

pub fn hardcore_active() -> bool {
    HARDCORE_ACTIVE.load(Ordering::Relaxed) && is_logged_in()
}

pub fn hardcore_requested() -> bool {
    crate::config::load_ra_hardcore()
}

pub fn init_client() {
    if !CLIENT.load(Ordering::Acquire).is_null() {
        return;
    }
    unsafe {
        let client = rc_client_create(read_memory_callback, server_call_callback);
        if client.is_null() {
            eprintln!("[RA] failed to create rc_client");
            return;
        }
        rc_client_set_event_handler(client, event_handler);
        rc_client_enable_logging(client, RC_CLIENT_LOG_LEVEL_VERBOSE, log_callback);

        let hardcore = hardcore_requested();
        rc_client_set_hardcore_enabled(client, hardcore as i32);
        HARDCORE_ACTIVE.store(hardcore, Ordering::Relaxed);

        CLIENT.store(client, Ordering::Release);

        init_offline_queue_state();

        if let (Some(username), Some(token)) = (
            crate::config::load_ra_username(),
            crate::config::load_ra_token(),
        ) {
            if !username.is_empty() && !token.is_empty() {
                if let Ok(u) = CString::new(username.clone()) {
                    if let Ok(t) = CString::new(token) {
                        rc_client_begin_login_with_token(
                            client,
                            u.as_ptr(),
                            t.as_ptr(),
                            login_callback,
                            std::ptr::null_mut(),
                        );
                        println!("[RA] logging in as {} (token)", username);
                        try_flush_offline_queue(true);
                    }
                }
            }
        }
    }
}

pub fn client_ptr() -> *mut rc_client_opaque {
    CLIENT.load(Ordering::Acquire)
}

#[allow(dead_code)]
pub fn client_exists() -> bool {
    !client_ptr().is_null()
}

pub fn shutdown() {
    let client = CLIENT.swap(std::ptr::null_mut(), Ordering::AcqRel);
    if !client.is_null() {
        unsafe { rc_client_destroy(client) };
    }
}

pub fn login(username: &str, password: &str) -> Result<(), String> {
    let client = client_ptr();
    if client.is_null() {
        return Err("RetroAchievements client not initialized".to_string());
    }
    unsafe {
        let slot = LoginResultSlot(Mutex::new(None));
        let u = CString::new(username).map_err(|_| "invalid username")?;
        let p = CString::new(password).map_err(|_| "invalid password")?;
        rc_client_begin_login_with_password(
            client,
            u.as_ptr(),
            p.as_ptr(),
            login_callback,
            &slot as *const LoginResultSlot as *mut c_void,
        );
        loop {
            if let Some(outcome) = slot.0.lock().unwrap().take() {
                if outcome.result == 0 {
                    if let Some(user) = get_user() {
                        crate::config::save_ra_credentials(&user.username, &user.token);
                    }
                    try_flush_offline_queue(true);
                    return Ok(());
                }
                return Err(outcome
                    .error
                    .unwrap_or_else(|| format!("login failed (rc_error {})", outcome.result)));
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }
}

pub fn logout() {
    let client = client_ptr();
    if !client.is_null() {
        unsafe { rc_client_logout(client) };
        crate::config::clear_ra_credentials();
        println!("[RA] logged out");
    }
}

#[allow(dead_code)]
pub struct RaUser {
    pub username: String,
    pub token: String,
    pub display_name: String,
    pub score: u32,
    pub score_softcore: u32,
    pub avatar_url: String,
    pub num_unread_messages: u32,
}

pub fn get_user() -> Option<RaUser> {
    let client = client_ptr();
    if client.is_null() {
        return None;
    }
    unsafe {
        let user = rc_client_get_user_info(client);
        if user.is_null() {
            return None;
        }
        let u = &*user;
        Some(RaUser {
            username: cstr_lossy(u.username),
            token: cstr_lossy(u.token),
            display_name: cstr_lossy(u.display_name),
            score: u.score,
            score_softcore: u.score_softcore,
            avatar_url: cstr_lossy(u.avatar_url),
            num_unread_messages: u.num_unread_messages,
        })
    }
}

pub struct RaGame {
    pub id: u32,
    pub title: String,
}

pub fn get_game() -> Option<RaGame> {
    let client = client_ptr();
    if client.is_null() {
        return None;
    }
    unsafe {
        let game = rc_client_get_game_info(client);
        if game.is_null() {
            return None;
        }
        let g = &*game;
        Some(RaGame {
            id: g.id,
            title: cstr_lossy(g.title),
        })
    }
}

pub fn game_loaded() -> bool {
    let client = client_ptr();
    if client.is_null() {
        return false;
    }
    unsafe { rc_client_is_game_loaded(client) != 0 }
}

static PENDING_HASH: Mutex<Option<String>> = Mutex::new(None);
static CURRENT_ROM_HASH: Mutex<Option<String>> = Mutex::new(None);

pub fn compute_ra_hashes(path: &str, rom: &[u8]) -> Vec<String> {
    let mut hashes = Vec::new();
    if rom.is_empty() {
        return hashes;
    }
    let c_path = match CString::new(path) {
        Ok(p) => p,
        Err(_) => return hashes,
    };
    unsafe {
        let mut iter = [0u8; HASH_BUF_SIZE];
        rc_hash_initialize_iterator(
            iter.as_mut_ptr(),
            c_path.as_ptr(),
            rom.as_ptr(),
            rom.len(),
        );
        let mut hash_buf = [0u8; 33];
        for _ in 0..4 {
            let result = rc_hash_iterate(hash_buf.as_mut_ptr(), iter.as_mut_ptr());
            if result == 0 {
                break;
            }
            let hash = CStr::from_ptr(hash_buf.as_ptr() as *const c_char)
                .to_string_lossy()
                .into_owned();
            if hash.is_empty() {
                break;
            }
            println!("[RA] hash for {}: {}", path, hash);
            hashes.push(hash);
        }
        rc_hash_destroy_iterator(iter.as_mut_ptr());
    }

    if let Some(first) = hashes.first().cloned() {
        *PENDING_HASH.lock().unwrap() = Some(first.clone());
        *CURRENT_ROM_HASH.lock().unwrap() = Some(first);
    }
    hashes
}

pub fn take_pending_hash() -> Option<String> {
    PENDING_HASH.lock().unwrap().take()
}

pub fn load_current_rom_if_needed() {
    if game_loaded() || !is_logged_in() {
        return;
    }
    let hash = CURRENT_ROM_HASH.lock().unwrap().clone();
    if let Some(h) = hash {
        std::thread::spawn(move || {
            if let Err(err) = load_game(&h) {
                eprintln!("[RA] load_game (mid-session): {}", err);
            }
        });
    }
}

pub fn load_game(hash: &str) -> Result<String, String> {
    let client = client_ptr();
    if client.is_null() {
        return Err("RetroAchievements client not initialized".to_string());
    }
    unsafe {
        let slot = LoadResultSlot(Mutex::new(None));
        let h = CString::new(hash).map_err(|_| "invalid hash")?;
        rc_client_begin_load_game(
            client,
            h.as_ptr(),
            load_game_callback,
            &slot as *const LoadResultSlot as *mut c_void,
        );
        loop {
            if let Some(outcome) = slot.0.lock().unwrap().take() {
                if outcome.result == 0 {
                    if let Some(game) = get_game() {
                        println!(
                            "[RA] game loaded: {} (id {}) — {} mode",
                            game.title,
                            game.id,
                            if hardcore_active() { "hardcore" } else { "softcore" }
                        );
                        return Ok(game.title);
                    }
                    return Ok("unknown game".to_string());
                }
                return Err(outcome
                    .error
                    .unwrap_or_else(|| format!("load failed (rc_error {})", outcome.result)));
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }
}

pub fn unload_game() {
    let client = client_ptr();
    if !client.is_null() && game_loaded() {
        unsafe { rc_client_unload_game(client) };
        println!("[RA] game unloaded");
    }
    CHALLENGE_INDICATORS.lock().unwrap().clear();
    *PROGRESS_INDICATOR.lock().unwrap() = None;
    LEADERBOARD_TRACKERS.lock().unwrap().clear();
}

pub fn set_hardcore(enabled: bool) {
    let client = client_ptr();
    if !client.is_null() {
        unsafe { rc_client_set_hardcore_enabled(client, enabled as i32) };
        HARDCORE_ACTIVE.store(enabled, Ordering::Relaxed);
    }
    crate::config::save_ra_hardcore(enabled);
}

pub fn do_frame(emu: &Emulator) {
    let client = client_ptr();
    if client.is_null() {
        return;
    }
    set_emu_thread_ptr(emu as *const Emulator as u64);
    unsafe { rc_client_do_frame(client) };
    clear_emu_thread_ptr();
    if HAS_QUEUED_UNLOCKS.load(Ordering::Relaxed) {
        try_flush_offline_queue(false);
    }
}

pub fn idle() {
    let client = client_ptr();
    if !client.is_null() {
        unsafe { rc_client_idle(client) };
        if HAS_QUEUED_UNLOCKS.load(Ordering::Relaxed) {
            try_flush_offline_queue(false);
        }
    }
}

pub fn take_reset_requested() -> bool {
    RESET_REQUESTED.swap(false, Ordering::Relaxed)
}

pub fn acknowledge_reset() {
    let client = client_ptr();
    if !client.is_null() {
        unsafe { rc_client_reset(client) };
    }
}


pub struct RaIcon {
    pub data: Vec<u8>,
    pub w: u32,
    pub h: u32,
}

static ICON_CACHE: LazyLock<Mutex<HashMap<String, Arc<RaIcon>>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
static ICON_FETCHING: LazyLock<Mutex<Vec<String>>> = LazyLock::new(|| Mutex::new(Vec::new()));

pub fn get_icon(url: &str) -> Option<Arc<RaIcon>> {
    if url.is_empty() {
        return None;
    }
    ICON_CACHE.lock().unwrap().get(url).cloned()
}

pub fn request_icon(url: &str) {
    if url.is_empty() {
        return;
    }
    {
        let cache = ICON_CACHE.lock().unwrap();
        if cache.contains_key(url) {
            return;
        }
    }
    {
        let mut fetching = ICON_FETCHING.lock().unwrap();
        if fetching.iter().any(|u| u == url) {
            return;
        }
        fetching.push(url.to_string());
    }
    let url = url.to_string();
    std::thread::spawn(move || {
        let result = perform_http(&url, None);
        match result {
            Ok((200, bytes)) => {
                let decoded = image::load_from_memory(&bytes).ok().map(|img| img.to_rgba8());
                if let Some(img) = decoded {
                    let (w, h) = img.dimensions();
                    let icon = Arc::new(RaIcon { data: img.to_vec(), w, h });
                    ICON_CACHE.lock().unwrap().insert(url.clone(), icon);
                }
            }
            Ok((status, _)) => {
                eprintln!("[RA] icon fetch failed for {}: HTTP {}", url, status);
            }
            Err(e) => {
                eprintln!("[RA] icon fetch failed for {}: {}", url, e);
            }
        }
        ICON_FETCHING.lock().unwrap().retain(|u| u != &url);
    });
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct QueuedOfflineUnlock {
    username: String,
    achievement_id: u32,
    hardcore: bool,
    url: String,
    post_data: String,
    queued_at_unix: u64,
}

static OFFLINE_QUEUE_LOCK: Mutex<()> = Mutex::new(());
static HAS_QUEUED_UNLOCKS: AtomicBool = AtomicBool::new(false);
static FLUSH_IN_PROGRESS: AtomicBool = AtomicBool::new(false);
static LAST_FLUSH_ATTEMPT: LazyLock<Mutex<Option<std::time::Instant>>> =
    LazyLock::new(|| Mutex::new(None));

fn offline_queue_path() -> std::path::PathBuf {
    let exe = std::env::current_exe().unwrap_or_default();
    let dir = exe.parent().unwrap_or(std::path::Path::new("."));
    dir.join("ra_offline_queue.json")
}

fn load_offline_queue_unlocked() -> Vec<QueuedOfflineUnlock> {
    let path = offline_queue_path();
    match std::fs::read_to_string(&path) {
        Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
        Err(_) => Vec::new(),
    }
}

fn save_offline_queue_unlocked(queue: &[QueuedOfflineUnlock]) {
    let path = offline_queue_path();
    HAS_QUEUED_UNLOCKS.store(!queue.is_empty(), Ordering::Relaxed);
    if queue.is_empty() {
        let _ = std::fs::remove_file(&path);
        return;
    }
    if let Ok(json) = serde_json::to_string_pretty(queue) {
        let tmp = path.with_extension("json.tmp");
        if std::fs::write(&tmp, &json).is_ok() {
            if std::fs::rename(&tmp, &path).is_err() {
                let _ = std::fs::write(&path, &json);
                let _ = std::fs::remove_file(&tmp);
            }
        }
    }
}

fn init_offline_queue_state() {
    let _guard = OFFLINE_QUEUE_LOCK.lock().unwrap();
    let queue = load_offline_queue_unlocked();
    HAS_QUEUED_UNLOCKS.store(!queue.is_empty(), Ordering::Relaxed);
}

fn parse_award_achievement_params(post_data: &str) -> Option<(String, u32, bool)> {
    let mut is_award = false;
    let mut username: Option<String> = None;
    let mut achievement_id: Option<u32> = None;
    let mut hardcore = false;

    for pair in post_data.split('&') {
        let Some((k, v)) = pair.split_once('=') else {
            continue;
        };
        match k {
            "r" if v == "awardachievement" => is_award = true,
            "u" => username = Some(v.to_string()),
            "a" => achievement_id = v.parse::<u32>().ok(),
            "h" => hardcore = v == "1",
            _ => {}
        }
    }

    if is_award {
        Some((username?, achievement_id?, hardcore))
    } else {
        None
    }
}

fn refresh_token_in_post_data(post_data: &str, username: &str) -> String {
    let active_creds = get_user()
        .map(|u| (u.username, u.token))
        .or_else(|| {
            Some((
                crate::config::load_ra_username()?,
                crate::config::load_ra_token()?,
            ))
        });

    let Some((cur_user, cur_token)) = active_creds else {
        return post_data.to_string();
    };
    if !cur_user.eq_ignore_ascii_case(username) || cur_token.is_empty() {
        return post_data.to_string();
    }

    post_data
        .split('&')
        .map(|pair| {
            if pair.starts_with("t=") {
                format!("t={}", cur_token)
            } else {
                pair.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("&")
}

fn enqueue_offline_unlock(
    username: &str,
    achievement_id: u32,
    hardcore: bool,
    url: &str,
    post_data: &str,
) {
    let now_unix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let _guard = OFFLINE_QUEUE_LOCK.lock().unwrap();
    let mut queue = load_offline_queue_unlocked();
    if let Some(existing) = queue.iter_mut().find(|q| {
        q.username.eq_ignore_ascii_case(username)
            && q.achievement_id == achievement_id
            && q.hardcore == hardcore
    }) {
        existing.url = url.to_string();
        existing.post_data = post_data.to_string();
    } else {
        queue.push(QueuedOfflineUnlock {
            username: username.to_string(),
            achievement_id,
            hardcore,
            url: url.to_string(),
            post_data: post_data.to_string(),
            queued_at_unix: now_unix,
        });
        println!(
            "[RA] queued offline unlock for achievement {} ({})",
            achievement_id,
            if hardcore { "hardcore" } else { "softcore" }
        );
    }
    save_offline_queue_unlocked(&queue);
}

fn remove_offline_unlock(username: &str, achievement_id: u32, hardcore: bool) {
    if !HAS_QUEUED_UNLOCKS.load(Ordering::Relaxed) {
        return;
    }
    let _guard = OFFLINE_QUEUE_LOCK.lock().unwrap();
    let mut queue = load_offline_queue_unlocked();
    let prev_len = queue.len();
    queue.retain(|q| {
        !(q.username.eq_ignore_ascii_case(username)
            && q.achievement_id == achievement_id
            && q.hardcore == hardcore)
    });
    if queue.len() != prev_len {
        save_offline_queue_unlocked(&queue);
    }
}

fn try_flush_offline_queue(force: bool) {
    if !HAS_QUEUED_UNLOCKS.load(Ordering::Relaxed) {
        return;
    }
    if !force {
        let mut last = LAST_FLUSH_ATTEMPT.lock().unwrap();
        if let Some(t) = *last {
            if t.elapsed() < std::time::Duration::from_secs(30) {
                return;
            }
        }
        *last = Some(std::time::Instant::now());
    } else {
        *LAST_FLUSH_ATTEMPT.lock().unwrap() = Some(std::time::Instant::now());
    }

    if FLUSH_IN_PROGRESS
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return;
    }

    std::thread::spawn(|| {
        let snapshot = {
            let _guard = OFFLINE_QUEUE_LOCK.lock().unwrap();
            load_offline_queue_unlocked()
        };

        let mut completed: Vec<(String, u32, bool)> = Vec::new();
        for item in &snapshot {
            let body_with_token = refresh_token_in_post_data(&item.post_data, &item.username);
            match perform_http(&item.url, Some(&body_with_token)) {
                Ok((200, _)) => {
                    println!(
                        "[RA] synced queued offline unlock for achievement {}",
                        item.achievement_id
                    );
                    completed.push((
                        item.username.clone(),
                        item.achievement_id,
                        item.hardcore,
                    ));
                }
                Ok((status, _))
                    if status != 408 && status != 429 && !(500..600).contains(&status) =>
                {
                    eprintln!(
                        "[RA] dropping non-retryable queued unlock {} (HTTP {})",
                        item.achievement_id, status
                    );
                    completed.push((
                        item.username.clone(),
                        item.achievement_id,
                        item.hardcore,
                    ));
                }
                Ok((status, _)) => {
                    eprintln!(
                        "[RA] offline sync paused at achievement {} (HTTP {})",
                        item.achievement_id, status
                    );
                    break;
                }
                Err(e) => {
                    eprintln!(
                        "[RA] offline sync paused at achievement {} ({})",
                        item.achievement_id, e
                    );
                    break;
                }
            }
        }

        if !completed.is_empty() {
            let _guard = OFFLINE_QUEUE_LOCK.lock().unwrap();
            let mut queue = load_offline_queue_unlocked();
            queue.retain(|q| {
                !completed.iter().any(|(u, a, h)| {
                    q.username.eq_ignore_ascii_case(u)
                        && q.achievement_id == *a
                        && q.hardcore == *h
                })
            });
            save_offline_queue_unlocked(&queue);
        }

        FLUSH_IN_PROGRESS.store(false, Ordering::Release);
    });
}

use crate::emulator::Emulator;
}
