//! Application settings, stored as one JSON document under kv key `settings`.
//! Every field has a default so older/partial documents always deserialize.

use serde::{Deserialize, Serialize};

use super::db::Db;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PreMeetingRule {
    pub enabled: bool,
    pub minutes: u32,
}
impl Default for PreMeetingRule {
    fn default() -> Self {
        Self { enabled: true, minutes: 2 }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AiLimitRule {
    pub enabled: bool,
    pub threshold_percent: f64,
    /// Second, louder warning (once per reset window as well).
    pub critical_percent: f64,
    pub horizon_hours: f64,
}
impl Default for AiLimitRule {
    fn default() -> Self {
        Self { enabled: true, threshold_percent: 85.0, critical_percent: 95.0, horizon_hours: 24.0 }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RevenueRule {
    pub enabled: bool,
    pub milestones: Vec<f64>,
}
impl Default for RevenueRule {
    fn default() -> Self {
        Self { enabled: true, milestones: vec![1000.0, 3000.0, 5000.0, 10000.0] }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RenewalRule {
    pub enabled: bool,
    pub hours: f64,
    pub keywords: Vec<String>,
}
impl Default for RenewalRule {
    fn default() -> Self {
        Self {
            enabled: true,
            hours: 24.0,
            keywords: ["renewal", "subscription", "billing", "renews"].iter().map(|s| s.to_string()).collect(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Automations {
    pub pre_meeting_pause: PreMeetingRule,
    pub ai_limit_warning: AiLimitRule,
    pub revenue_milestone: RevenueRule,
    pub renewal_reminder: RenewalRule,
    pub quake_alert: QuakeRule,
    pub weather_warning: WeatherWarningRule,
    pub eye_break: EyeBreakRule,
}

/// BMKG latest earthquake: a toast when it is strong enough and close enough to the weather place.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct QuakeRule {
    pub enabled: bool,
    pub min_magnitude: f64,
    pub radius_km: f64,
}
impl Default for QuakeRule {
    fn default() -> Self {
        Self { enabled: true, min_magnitude: 5.0, radius_km: 300.0 }
    }
}

/// BMKG nowcast (heavy rain, thunder, wind) whose area covers the weather place.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct WeatherWarningRule {
    pub enabled: bool,
}
impl Default for WeatherWarningRule {
    fn default() -> Self {
        Self { enabled: true }
    }
}

/// 20-20-20: every minutes of active use, look 6 m away for 20 s. Off by default.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct EyeBreakRule {
    pub enabled: bool,
    pub minutes: u32,
}
impl Default for EyeBreakRule {
    fn default() -> Self {
        Self { enabled: false, minutes: 20 }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct WorldClock {
    pub label: String,
    pub time_zone: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ProviderConfig {
    pub leetcode_username: String,
    pub github_username: String,
    pub x_username: String,
    pub youtube_channel_id: String,
    pub instagram_user_id: String,
    pub tiktok_username: String,
    pub gmail_address: String,
    pub api_counter_url: String,
    pub api_counter_json_path: String,
    pub api_counter_label: String,
    pub weather_latitude: f64,
    pub weather_longitude: f64,
    pub weather_city: String,
    pub weather_fahrenheit: bool,
    /// BMKG kelurahan / desa code (adm4, e.g. "32.73.01.1001"): set = forecast from BMKG; empty = Open-Meteo.
    pub weather_bmkg_code: String,
    /// Rupiah widget: ISO codes shown as "1 USD = Rp …" (3 letters, at most 6).
    pub rates_currencies: Vec<String>,
    pub revenue_goal: f64,
    pub deepseek_budget: f64,
    pub grok_budget: f64,
    /// Read Gemini CLI / Codex CLI credentials from the user's profile when no token is set.
    pub use_local_cli_credentials: bool,
    pub poll_minutes: u32,
}
impl Default for ProviderConfig {
    fn default() -> Self {
        Self {
            leetcode_username: String::new(),
            github_username: String::new(),
            x_username: String::new(),
            youtube_channel_id: String::new(),
            instagram_user_id: String::new(),
            tiktok_username: String::new(),
            gmail_address: String::new(),
            api_counter_url: String::new(),
            api_counter_json_path: String::new(),
            api_counter_label: "API calls".into(),
            weather_latitude: -6.2088,
            weather_longitude: 106.8456,
            weather_city: "Jakarta".into(),
            weather_fahrenheit: false,
            weather_bmkg_code: String::new(),
            rates_currencies: ["USD", "SGD", "SAR"].iter().map(|s| s.to_string()).collect(),
            revenue_goal: 15000.0,
            deepseek_budget: 50.0,
            grok_budget: 50.0,
            use_local_cli_credentials: false,
            poll_minutes: 5,
        }
    }
}

/// « Heures de prière »: where the timetable comes from and which prayers ring.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct PrayerConfig {
    /// "mawaqit" (a mosque's own timetable) | "city" (Aladhan astronomical calculation).
    pub source: String,
    pub mosque_slug: String,
    pub mosque_name: String,
    pub city: String,
    pub latitude: f64,
    pub longitude: f64,
    /// Aladhan method id: 3 MWL (default), 12 UOIF France, 2 ISNA, 4 Umm al-Qura, 17 JAKIM Malaysia.
    pub method: u32,
    /// Reminder before the adhan: 0 (off), 5, 10 or 15 minutes.
    pub reminder_minutes: u32,
    /// Prayers that notify: fajr, sunrise, dhuhr, asr, maghrib, isha.
    pub alerts: Vec<String>,
    pub chime: bool,
    pub native_toasts: bool,
}
impl Default for PrayerConfig {
    fn default() -> Self {
        Self {
            source: "city".into(),
            mosque_slug: String::new(),
            mosque_name: String::new(),
            city: String::new(),
            latitude: 0.0,
            longitude: 0.0,
            method: 3,
            reminder_minutes: 10,
            alerts: ["fajr", "dhuhr", "asr", "maghrib", "isha"].map(String::from).to_vec(),
            chime: true,
            native_toasts: true,
        }
    }
}

/// Default « Clair ↔ Givré » level: clear enough for the desktop to read through the glass.
pub const DEFAULT_FROST_LEVEL: f64 = 0.2;
/// The dock's distance from its screen edge until the user moves it (`window_manager::EDGE_MARGIN`).
pub const DEFAULT_DOCK_OFFSET: f64 = 10.0;
pub const MAX_DOCK_OFFSET: f64 = 48.0;

/// Largest « CSS personnalisé » kept (bytes).
pub const MAX_CUSTOM_CSS: usize = 32 * 1024;

/// Current settings document revision.
pub const SCHEMA: u32 = 10;

/// Start button crop: `x` / `y` = focal point in % of the picture (0 .. 100), `zoom` 1 .. 5 around it.
/// "32.73.01.1001": four dot-separated digit groups (Kemendagri village code, BMKG dm4).
pub fn is_adm4(code: &str) -> bool {
    let parts: Vec<&str> = code.split('.').collect();
    parts.len() == 4 && parts.iter().all(|p| !p.is_empty() && p.len() <= 4 && p.chars().all(|c| c.is_ascii_digit()))
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct StartCrop {
    pub x: f64,
    pub y: f64,
    pub zoom: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub theme: String,
    pub size: String,
    pub position: String,
    pub monitor: Option<String>,
    /// The screen was picked in Settings › Dock: the dock stays there instead of following the cursor to another
    /// screen's edge (auto-hide then reacts on that screen only). Off: it follows, as before.
    pub monitor_pinned: bool,
    pub taskbar_mode: String,
    pub hide_on_fullscreen: bool,
    /// « Seulement sur le bureau »: the dock shows only while the desktop (or Jevallene itself) is in front, hidden over
    /// every app window (Discord user request: « I want it showing with the wallpaper, not all times »). Off by default.
    pub desktop_only: bool,
    /// While a fullscreen app has the dock hidden, a cursor resting still at the docked edge (no
    /// button held) for 650 ms peeks the dock. Off by default: aim flicks must never reveal it.
    pub fullscreen_dwell_reveal: bool,
    /// « Masquer automatiquement le dock »: slide away when the cursor leaves, reveal at the screen edge. Off by default.
    pub auto_hide_dock: bool,
    /// « Dock sur tous les écrans »: an extra dock on every other monitor. On by default.
    pub dock_all_monitors: bool,
    /// « Verre liquide sur tous les écrans »: extra docks get their own live capture (one more desktop
    /// duplication and thread per extra screen, so more CPU / RAM). On by default so every screen's dock looks the same.
    pub glass_all_monitors: bool,
    /// macOS genie on dock minimize / restore; off = Windows' own window animation.
    pub macos_window_animation: bool,
    /// Motion used while `macos_window_animation` is on: "genie" | "pop" | "glide" | "windows" | "none" (old "warp" = genie).
    pub window_animation_style: String,
    /// Genie length preset: "fast" (190 ms) | "normal" (260 ms) | "smooth" (340 ms).
    pub window_animation_speed: String,
    /// Dock glass tint swatch: "clear" | "azure" | "violet" | "mint" | "smoke" | "rose" | "amber" | "ocean".
    pub glass_tint: String,
    /// The first-launch Setup Wizard was finished (false only for a fresh install).
    pub has_completed_setup: bool,
    pub simulation: bool,
    pub do_not_disturb: bool,
    pub launch_at_login: bool,
    /// « Mode économie (PC peu puissant) »: live glass at 15 fps, slower hardware sampling. A missing
    /// value (fresh install or an older settings document) starts on when the PC is low-end.
    pub eco_mode: bool,
    pub accent: String,
    /// UI language: "fr" (default) | "en" | "es" | "de" | "pt" | "it" | "ru" | "tr" | "ar" | "ja" | "ko" | "zh" | "nl" | "fa" | "id".
    pub language: String,
    /// « Clair ↔ Givré »: 0.0 ultra-clear optical glass .. 1.0 deep matte frost (0.2 default).
    pub glass_frost_level: f64,
    /// « Mode Clear »: no bar background, every widget floats in its own capsule.
    pub clear_mode: bool,
    /// « Ambiance Musique »: soft glow tinted by the playing track's cover art.
    pub music_ambiance: bool,
    /// « Effet de bulle »: the capsule swells under the cursor (shader droplet + icon room).
    pub glass_bulge: bool,
    /// « Visible dans les captures »: liquid glass refracts a still snapshot of the desktop so the dock
    /// can drop WDA_EXCLUDEFROMCAPTURE and show up in screenshots / streams.
    pub capture_visible: bool,
    /// Module Manager: widget modules switched off (their tiles leave the dock and the picker, layout kept).
    pub disabled_modules: Vec<String>,
    /// "all" = every app window on the dock; "monitor" = only windows on the dock's monitor.
    pub apps_scope: String,
    /// Dock app icons in this order (app ids); apps not listed follow in their usual order.
    pub app_order: Vec<String>,
    /// How many app icons the dock shows (0 = all).
    pub apps_max: u32,
    /// Percent per wheel notch over a dock app icon (that app's mixer volume): 1, 2 or 5.
    pub app_volume_step: u32,
    /// A lone Windows key press opens Jevallene search instead of Start (off by default).
    pub win_key_search: bool,
    /// A lone Windows key press opens Jevallene's Start menu instead of Windows' (on by default, Windows Start stays one more press away; wins over search).
    pub win_key_menu: bool,
    /// Alt+Space opens Jevallene search (off by default: it is Windows' window menu and PowerToys Run's shortcut).
    pub search_hotkey: bool,
    /// "float": windows go under the dock (full-height work area); "reserve": the dock's band is taken off the
    /// work area so maximized windows stop above it (only while the dock does not auto-hide).
    pub window_overlap: String,
    /// Distance between the dock and its screen edge, logical px (0 .. 48).
    pub dock_offset: f64,
    /// « Style de la barre : Pleine largeur »: a top / bottom dock spans its whole screen edge, flush with it (no offset),
    /// square corners, like the Windows taskbar. Side docks ignore it.
    pub full_width: bool,
    /// « Contour » (every theme): the bar border, its inner lip, the tile rings and the glass rim. Off = no line at all.
    pub bar_outline: bool,
    /// Clock format: "auto" (the language decides) | "12h" | "24h" (any language).
    pub time_format: String,
    /// The dock's Start button picture: a `storage::media` file name (GIF / PNG / JPG / WebP in `widget_media`),
    /// `None` = the default mark.
    pub start_button_image_path: Option<String>,
    /// Start button width in square tiles (1 .. 4), set by dragging its edge.
    pub start_button_width: f64,
    /// Settings › Avancé « CSS personnalisé »: the user's own stylesheet, applied to the docks only (#15).
    /// Capped at `MAX_CUSTOM_CSS` bytes.
    pub custom_css: String,
    /// How the picture fills the Start button: "cover" | "contain".
    pub start_button_fit: String,
    /// Crop chosen in the Start button picture's preview (applies to "cover"); `None` = centred, no zoom.
    pub start_button_crop: Option<StartCrop>,
    /// Spotify tile in the bar: at rest it shows only the lyrics, the pointer brings the controls back.
    pub media_lyrics_at_rest: bool,
    /// Mini player lyrics: the whole song scrolling with the sung line lit (click a line to seek), or 3 lines.
    pub mini_lyrics_karaoke: bool,
    /// Dock corner radius in px (cards follow concentrically).
    pub dock_radius: f64,
    /// Liquid-glass refraction strength multiplier (0.5 .. 2, 1 = calibrated default).
    pub glass_refraction: f64,
    /// Settings document revision, see `Settings::parse`.
    pub schema: u32,
    pub pomodoro_focus_minutes: u32,
    pub pomodoro_break_minutes: u32,
    pub world_clocks: Vec<WorldClock>,
    pub automations: Automations,
    pub providers: ProviderConfig,
    pub prayer: PrayerConfig,
}

impl Default for WorldClock {
    fn default() -> Self {
        Self { label: "NYC".into(), time_zone: "America/New_York".into() }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "beige".into(), // the Jevallene icon colour
            size: "medium".into(),
            position: "bottom".into(),
            monitor: None,
            monitor_pinned: false,
            taskbar_mode: "completely_hidden".into(),
            hide_on_fullscreen: true,
            desktop_only: false,
            fullscreen_dwell_reveal: false,
            auto_hide_dock: false,
            dock_all_monitors: true,
            glass_all_monitors: true,
            macos_window_animation: true,
            window_animation_style: "genie".into(),
            window_animation_speed: "normal".into(),
            glass_tint: "clear".into(),
            has_completed_setup: false,
            simulation: false,
            do_not_disturb: false,
            // « Lancer au démarrage de Windows » is on for a fresh install.
            launch_at_login: true,
            eco_mode: crate::win32::os::low_end_pc(),
            accent: "#0A84FF".into(),
            language: "fr".into(),
            glass_frost_level: DEFAULT_FROST_LEVEL,
            clear_mode: false,
            music_ambiance: false,
            glass_bulge: true,
            capture_visible: false,
            disabled_modules: Vec::new(),
            apps_scope: "all".into(),
            app_order: Vec::new(),
            apps_max: 0,
            app_volume_step: 5,
            win_key_search: false,
            win_key_menu: true, // on by default
            search_hotkey: false,
            window_overlap: "reserve".into(),
            dock_offset: DEFAULT_DOCK_OFFSET,
            full_width: true,
            bar_outline: true,
            time_format: "auto".into(),
            start_button_image_path: None,
            start_button_width: 1.0,
            custom_css: String::new(),
            start_button_fit: "cover".into(),
            start_button_crop: None,
            media_lyrics_at_rest: false,
            mini_lyrics_karaoke: true,
            dock_radius: 22.0,
            glass_refraction: 1.0,
            schema: SCHEMA,
            pomodoro_focus_minutes: 25,
            pomodoro_break_minutes: 5,
            world_clocks: vec![
                WorldClock { label: "NYC".into(), time_zone: "America/New_York".into() },
                WorldClock { label: "LDN".into(), time_zone: "Europe/London".into() },
                WorldClock { label: "TYO".into(), time_zone: "Asia/Tokyo".into() },
            ],
            automations: Automations::default(),
            providers: ProviderConfig::default(),
            prayer: PrayerConfig::default(),
        }
    }
}

impl Settings {
    pub fn load(db: &Db) -> Settings {
        let Some(json) = db.kv_get("settings") else { return Settings::default() };
        let (settings, migrated) = Settings::parse(&json);
        if migrated {
            let _ = settings.save(db);
        }
        settings
    }

    /// Parse a stored document, upgrading older revisions. Returns `(settings, changed)`.
    /// Cut an oversized custom stylesheet at a character boundary.
    pub fn cap_custom_css(&mut self) {
        if self.custom_css.len() > MAX_CUSTOM_CSS {
            let mut end = MAX_CUSTOM_CSS;
            while !self.custom_css.is_char_boundary(end) {
                end -= 1;
            }
            self.custom_css.truncate(end);
        }
    }

    pub fn parse(json: &str) -> (Settings, bool) {
        let Ok(mut settings) = serde_json::from_str::<Settings>(json) else { return (Settings::default(), false) };
        // `#[serde(default)]` fills a missing `schema` with the current one, so read it raw.
        let raw = serde_json::from_str::<serde_json::Value>(json).ok();
        let stored = raw.as_ref().and_then(|v| v.get("schema").and_then(|s| s.as_u64())).unwrap_or(1) as u32;
        let migrated = stored < SCHEMA;
        // The old « Bannière large » flag became a free width; it showed at about 2.5 tiles.
        if raw.as_ref().is_some_and(|v| v.get("startButtonWide") == Some(&serde_json::Value::Bool(true)) && v.get("startButtonWidth").is_none()) {
            settings.start_button_width = 2.5;
        }
        settings.start_button_width = if settings.start_button_width.is_finite() { settings.start_button_width.clamp(1.0, 4.0) } else { 1.0 };
        if stored < 2 && settings.taskbar_mode == "auto_hide" {
            // Revision 2: an auto-hidden Windows 11 taskbar still pops up over the dock when the
            // cursor touches the screen edge, so the old default becomes "completely hidden".
            // "native" (explicit choice, or set by the emergency hotkey) is left alone.
            settings.taskbar_mode = "completely_hidden".into();
        }
        if stored < 3 && settings.automations.pre_meeting_pause.minutes == 5 {
            // Revision 3: media pauses 2 minutes before a meeting (the old default was 5). A value
            // the user picked themselves is kept.
            settings.automations.pre_meeting_pause.minutes = 2;
        }
        if stored < 4 {
            // Revision 4: the 3-stop frost picker became the continuous « Clair ↔ Givré » slider, and
            // the CSS-only "ios-glass" theme gave way to the shader's Matte Liquid Glass.
            let frost = raw.as_ref().and_then(|v| v.get("glassFrost").and_then(|f| f.as_str()));
            settings.glass_frost_level = match frost {
                Some("subtle") => 0.25,
                Some("deep") => 0.9,
                _ => 0.5,
            };
            if settings.theme == "ios-glass" {
                settings.theme = "matte-glass".into();
            }
        }
        if stored < 5 && settings.glass_frost_level == 0.5 {
            // Revision 5: the default glass got clearer (0.5 -> 0.32). A level the user picked is kept.
            settings.glass_frost_level = 0.32;
        }
        if stored < 6 && settings.glass_frost_level == 0.32 {
            // Revision 6: crystal-clear default (0.32 -> 0.2). A level the user picked is kept.
            settings.glass_frost_level = DEFAULT_FROST_LEVEL;
        }
        if stored < 7 {
            // Revision 7: the first-launch Setup Wizard. An existing install has been set up already.
            settings.has_completed_setup = true;
        }
        if stored < 8 {
            // Revision 8: the Windows taskbar is hidden for everyone once (Jevallene 2.0.2), whatever was picked before.
            // A choice made after that, the emergency hotkey included, is kept.
            settings.taskbar_mode = "completely_hidden".into();
        }
        if stored < 9 {
            // Revision 9 (Jevallene 1.0): behave like the Windows taskbar. A full-width bar that stays on screen and
            // keeps maximized windows above it; only a fullscreen game or video in front hides it (`hide_on_fullscreen`).
            settings.auto_hide_dock = false;
            settings.window_overlap = "reserve".into();
            settings.full_width = true;
            settings.hide_on_fullscreen = true;
        }
        if stored < 10 {
            // Revision 10: every monitor's dock matches the main one, live liquid glass included.
            settings.glass_all_monitors = true;
        }
        settings.glass_frost_level = if settings.glass_frost_level.is_finite() { settings.glass_frost_level.clamp(0.0, 1.0) } else { DEFAULT_FROST_LEVEL };
        settings.dock_radius = if settings.dock_radius.is_finite() { settings.dock_radius.clamp(8.0, 34.0) } else { 22.0 };
        settings.glass_refraction = if settings.glass_refraction.is_finite() { settings.glass_refraction.clamp(0.5, 2.0) } else { 1.0 };
        settings.cap_custom_css();
        settings.dock_offset = if settings.dock_offset.is_finite() { settings.dock_offset.clamp(0.0, MAX_DOCK_OFFSET) } else { DEFAULT_DOCK_OFFSET };
        if !matches!(settings.time_format.as_str(), "12h" | "24h") {
            settings.time_format = "auto".into();
        }
        if settings.window_overlap != "reserve" {
            settings.window_overlap = "float".into();
        }
        // Only a file this app stored itself (never a path) is shown as the Start button.
        settings.start_button_image_path.take_if(|name| !crate::storage::media::valid_name(name));
        if settings.start_button_fit != "contain" {
            settings.start_button_fit = "cover".into();
        }
        let a = &mut settings.automations;
        a.quake_alert.min_magnitude = if a.quake_alert.min_magnitude.is_finite() { a.quake_alert.min_magnitude.clamp(3.0, 9.0) } else { 5.0 };
        a.quake_alert.radius_km = if a.quake_alert.radius_km.is_finite() { a.quake_alert.radius_km.clamp(50.0, 3000.0) } else { 300.0 };
        a.eye_break.minutes = a.eye_break.minutes.clamp(5, 120);
        let codes = &mut settings.providers.rates_currencies;
        codes.iter_mut().for_each(|c| *c = c.trim().to_ascii_uppercase());
        codes.retain(|c| c.len() == 3 && c.chars().all(|ch| ch.is_ascii_uppercase()) && c != "IDR");
        codes.dedup();
        codes.truncate(6);
        if !is_adm4(&settings.providers.weather_bmkg_code) {
            settings.providers.weather_bmkg_code.clear();
        }
        settings.start_button_crop = settings.start_button_crop.filter(|c| c.x.is_finite() && c.y.is_finite() && c.zoom.is_finite()).map(|c| StartCrop {
            x: c.x.clamp(0.0, 100.0),
            y: c.y.clamp(0.0, 100.0),
            zoom: c.zoom.clamp(1.0, 5.0),
        });
        // Midnight Obsidian was removed (Jevallene 2.0.5): its users get the matte Obsidian Black.
        if settings.theme == "midnight" {
            settings.theme = "obsidian".into();
        }
        settings.schema = SCHEMA;
        (settings, migrated)
    }

    pub fn save(&self, db: &Db) -> Result<(), String> {
        let json = serde_json::to_string(self).map_err(|e| e.to_string())?;
        db.kv_set("settings", &json).map_err(|e| e.to_string())
    }

    /// The liquid-glass backdrop is captured only while the bar itself is drawn: Mode Clear removes it.
    pub fn uses_glass_capture(&self) -> bool {
        matches!(self.theme.as_str(), "liquid-glass" | "matte-glass") && !self.clear_mode
    }

    /// The dock's band comes off the work area: « Réserver l'espace » with a dock that stays on screen.
    pub fn reserves_space(&self) -> bool {
        self.window_overlap == "reserve" && !self.auto_hide_dock
    }

    /// A full-width bar: the setting on a top / bottom dock (side docks stay columns).
    pub fn full_bar(&self) -> bool {
        self.full_width && !matches!(self.position.as_str(), "left" | "right")
    }

    /// The dock's distance from its screen edge, logical px: a full-width bar sits flush with it.
    pub fn edge_offset(&self) -> f64 {
        if self.full_bar() { 0.0 } else { self.dock_offset }
    }

    /// Dock bar height in logical pixels for the size preset.
    pub fn dock_height(&self) -> f64 {
        match self.size.as_str() {
            "xs" => 34.0,
            "compact" => 40.0,
            "large" => 58.0,
            _ => 48.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{DEFAULT_FROST_LEVEL, MAX_CUSTOM_CSS, Settings};

    #[test]
    fn the_start_button_picture_is_only_ever_one_of_our_media_files() {
        let (s, _) = Settings::parse(r#"{"schema":7,"startButtonImagePath":"frame-17.gif","startButtonWide":true,"startButtonFit":"contain"}"#);
        assert_eq!(s.start_button_image_path.as_deref(), Some("frame-17.gif"));
        assert_eq!(s.start_button_width, 2.5);
        assert_eq!(s.start_button_fit, "contain");
        let (s, _) = Settings::parse(r#"{"schema":7,"startButtonWidth":9}"#);
        assert_eq!(s.start_button_width, 4.0);
        let (s, _) = Settings::parse(r#"{"schema":7,"startButtonImagePath":"..\jevallene.db","startButtonFit":"stretch"}"#);
        assert_eq!(s.start_button_image_path, None);
        assert_eq!(s.start_button_fit, "cover");
        let d = Settings::default();
        assert_eq!((d.start_button_image_path, d.start_button_width, d.start_button_fit.as_str()), (None, 1.0, "cover"));
    }

    #[test]
    fn only_a_village_code_selects_bmkg() {
        assert!(super::is_adm4("32.73.01.1001"));
        assert!(!super::is_adm4("32.73.01"));
        assert!(!super::is_adm4("../x/y/z"));
        assert!(!super::is_adm4(""));
        let (s, _) = Settings::parse(r#"{"providers":{"weatherBmkgCode":"32/../1"}}"#);
        assert_eq!(s.providers.weather_bmkg_code, "");
        let (s, _) = Settings::parse(r#"{"providers":{"weatherBmkgCode":"32.73.01.1001"}}"#);
        assert_eq!(s.providers.weather_bmkg_code, "32.73.01.1001");
    }

    #[test]
    fn the_start_button_crop_is_kept_in_range() {
        let (s, _) = Settings::parse(r#"{"schema":10,"startButtonCrop":{"x":140,"y":-5,"zoom":9}}"#);
        assert_eq!(s.start_button_crop, Some(super::StartCrop { x: 100.0, y: 0.0, zoom: 5.0 }));
        let (s, _) = Settings::parse(r#"{"schema":10,"startButtonCrop":{"x":30,"y":60,"zoom":1.5}}"#);
        assert_eq!(s.start_button_crop, Some(super::StartCrop { x: 30.0, y: 60.0, zoom: 1.5 }));
        assert_eq!(Settings::default().start_button_crop, None);
    }

    #[test]
    fn custom_css_is_capped_on_a_character_boundary() {
        let mut s = Settings { custom_css: "é".repeat(MAX_CUSTOM_CSS), ..Settings::default() };
        s.cap_custom_css();
        assert!(s.custom_css.len() <= MAX_CUSTOM_CSS && s.custom_css.chars().all(|c| c == 'é'));
        let (loaded, _) = Settings::parse(&format!(r#"{{"customCss":"{}"}}"#, "a".repeat(MAX_CUSTOM_CSS + 10)));
        assert_eq!(loaded.custom_css.len(), MAX_CUSTOM_CSS);
        assert!(!Settings::default().monitor_pinned, "the dock keeps following the cursor until a screen is picked");
    }

    #[test]
    fn dock_offset_and_overlap_are_clamped_and_reserve_needs_a_dock_that_stays() {
        let d = Settings::default();
        assert_eq!((d.dock_offset, d.window_overlap.as_str(), d.search_hotkey), (10.0, "reserve", false));
        assert!(d.reserves_space() && d.full_bar() && d.hide_on_fullscreen, "a taskbar-like dock by default");
        let (s, _) = Settings::parse(r#"{"schema":9,"dockOffset":99,"windowOverlap":"half","autoHideDock":false}"#);
        assert_eq!((s.dock_offset, s.window_overlap.as_str()), (48.0, "float"));
        assert!(!s.reserves_space());
        let (s, _) = Settings::parse(r#"{"schema":9,"dockOffset":-3,"windowOverlap":"reserve","autoHideDock":false}"#);
        assert_eq!(s.dock_offset, 0.0);
        assert!(s.reserves_space());
        let (s, _) = Settings::parse(r#"{"schema":9,"windowOverlap":"reserve","autoHideDock":true}"#);
        assert!(!s.reserves_space(), "an auto-hiding dock never keeps a band of the screen");
        let (s, _) = Settings::parse(r#"{"schema":9,"timeFormat":"24h"}"#);
        assert_eq!(s.time_format, "24h");
        let (s, _) = Settings::parse(r#"{"schema":9,"timeFormat":"25h"}"#);
        assert_eq!((s.time_format.as_str(), d.time_format.as_str()), ("auto", "auto"));
    }

    #[test]
    fn older_documents_become_taskbar_like_once() {
        let (s, changed) = Settings::parse(r#"{"schema":8,"autoHideDock":true,"windowOverlap":"float","fullWidth":false,"hideOnFullscreen":false}"#);
        assert!(changed);
        assert!(!s.auto_hide_dock && s.reserves_space() && s.full_bar() && s.hide_on_fullscreen);
        // A choice made after revision 9 is kept.
        let (s, changed) = Settings::parse(r#"{"schema":9,"autoHideDock":true,"windowOverlap":"float","fullWidth":false}"#);
        assert!(s.auto_hide_dock && !s.full_bar());
        assert!(changed && s.glass_all_monitors, "revision 10 turns live glass on for every screen");
        let (s, changed) = Settings::parse(r#"{"schema":10,"glassAllMonitors":false}"#);
        assert!(!changed && !s.glass_all_monitors, "a later choice is kept");
    }

    #[test]
    fn first_launch_is_french_jevallene_beige_with_hidden_taskbar() {
        let s = Settings::default();
        assert_eq!(s.language, "fr");
        assert_eq!(s.theme, "beige");
        assert!(s.win_key_menu);
        assert!(Settings::parse(r#"{"theme":"black"}"#).0.win_key_menu, "a settings file without the key gets it on");
        assert_eq!(s.glass_frost_level, DEFAULT_FROST_LEVEL);
        assert!(s.launch_at_login);
        assert_eq!(s.taskbar_mode, "completely_hidden");
        assert_eq!(s.position, "bottom");
    }

    #[test]
    fn documents_from_v1_gain_the_new_defaults() {
        let v1 = r#"{"theme":"midnight","size":"large","position":"top","taskbarMode":"native"}"#;
        let s: Settings = serde_json::from_str(v1).expect("v1 settings parse");
        assert_eq!(s.theme, "midnight");
        assert_eq!(s.dock_height(), 58.0);
        assert_eq!(s.language, "fr");
        assert_eq!(s.glass_frost_level, DEFAULT_FROST_LEVEL);
    }

    #[test]
    fn old_auto_hide_default_migrates_to_completely_hidden_once() {
        let (s, changed) = Settings::parse(r#"{"theme":"liquid-glass","taskbarMode":"auto_hide"}"#);
        assert!(changed);
        assert_eq!(s.taskbar_mode, "completely_hidden");
        // Revision 8 hides it for everyone once, an older "native" included.
        let (s, _) = Settings::parse(r#"{"schema":7,"taskbarMode":"native"}"#);
        assert_eq!(s.taskbar_mode, "completely_hidden");
        // A current document keeps whatever the user picked, auto-hide and native (emergency hotkey) included.
        for mode in ["auto_hide", "native"] {
            let current = serde_json::to_string(&Settings { taskbar_mode: mode.into(), ..Settings::default() }).unwrap();
            let (s, changed) = Settings::parse(&current);
            assert!(!changed);
            assert_eq!(s.taskbar_mode, mode);
        }
    }

    #[test]
    fn meeting_pause_moves_to_two_minutes_and_ai_warnings_gain_a_critical_level() {
        let (s, changed) = Settings::parse(r#"{"schema":2,"automations":{"preMeetingPause":{"enabled":true,"minutes":5}}}"#);
        assert!(changed);
        assert_eq!(s.automations.pre_meeting_pause.minutes, 2);
        assert_eq!(s.automations.ai_limit_warning.threshold_percent, 85.0);
        assert_eq!(s.automations.ai_limit_warning.critical_percent, 95.0);
        // A custom lead time survives.
        let (s, _) = Settings::parse(r#"{"schema":2,"automations":{"preMeetingPause":{"enabled":true,"minutes":10}}}"#);
        assert_eq!(s.automations.pre_meeting_pause.minutes, 10);
        assert_eq!(Settings::default().automations.pre_meeting_pause.minutes, 2);
    }

    #[test]
    fn size_presets_map_to_dock_heights() {
        let mut s = Settings::default();
        for (size, height) in [("xs", 34.0), ("compact", 40.0), ("medium", 48.0), ("large", 58.0)] {
            s.size = size.into();
            assert_eq!(s.dock_height(), height);
        }
    }

    #[test]
    fn language_round_trips_in_camel_case() {
        let mut s = Settings::default();
        s.language = "en".into();
        s.glass_frost_level = 0.75;
        let json = serde_json::to_string(&s).expect("serialize");
        assert!(json.contains(r#""language":"en""#) && json.contains(r#""glassFrostLevel":0.75"#));
        let back: Settings = serde_json::from_str(&json).expect("parse");
        assert_eq!((back.language.as_str(), back.glass_frost_level), ("en", 0.75));
    }

    #[test]
    fn frost_presets_become_slider_levels_and_ios_glass_becomes_matte() {
        for (frost, level) in [("subtle", 0.25), ("balanced", DEFAULT_FROST_LEVEL), ("deep", 0.9)] {
            let (s, changed) = Settings::parse(&format!(r#"{{"schema":3,"theme":"ios-glass","glassFrost":"{frost}"}}"#));
            assert!(changed);
            assert_eq!((s.theme.as_str(), s.glass_frost_level), ("matte-glass", level));
            assert!(s.uses_glass_capture());
        }
        // v0.4.0's untouched 0.5 default becomes the current clear default; a picked level stays.
        let (s, changed) = Settings::parse(r#"{"schema":4,"glassFrostLevel":0.5,"launchAtLogin":false}"#);
        assert!(changed);
        assert_eq!(s.glass_frost_level, DEFAULT_FROST_LEVEL);
        assert!(!s.launch_at_login, "an existing install keeps its autostart choice");
        let (s, _) = Settings::parse(r#"{"schema":4,"glassFrostLevel":0.7}"#);
        assert_eq!(s.glass_frost_level, 0.7);
        // Schema 5's untouched 0.32 default becomes 0.2; a picked level stays.
        let (s, changed) = Settings::parse(r#"{"schema":5,"glassFrostLevel":0.32}"#);
        assert!(changed);
        assert_eq!(s.glass_frost_level, DEFAULT_FROST_LEVEL);
        let (s, _) = Settings::parse(r#"{"schema":5,"glassFrostLevel":0.45}"#);
        assert_eq!(s.glass_frost_level, 0.45);
        // A current document keeps its level (clamped) and theme.
        let (s, changed) = Settings::parse(r#"{"schema":10,"theme":"white","glassFrostLevel":3.0}"#);
        assert!(!changed);
        assert_eq!((s.theme.as_str(), s.glass_frost_level), ("white", 1.0));
        // The removed Midnight Obsidian theme loads as Obsidian Black.
        assert_eq!(Settings::parse(r#"{"schema":9,"theme":"midnight"}"#).0.theme, "obsidian");
        assert!(!s.uses_glass_capture());
    }

    #[test]
    fn only_a_fresh_install_runs_the_setup_wizard() {
        assert!(!Settings::default().has_completed_setup);
        let (s, changed) = Settings::parse(r#"{"schema":6,"theme":"midnight"}"#);
        assert!(changed && s.has_completed_setup, "an existing install skips the wizard");
        assert_eq!((s.window_animation_style.as_str(), s.glass_tint.as_str()), ("genie", "clear"));
        let (s, _) = Settings::parse(r#"{"schema":7,"hasCompletedSetup":false}"#);
        assert!(!s.has_completed_setup, "a wizard left unfinished comes back");
    }
}
