use crate::data;
use crate::theme::ThemeMode;
use crate::types::{
    BoostMode, CleanUpSubTab, DiskDriveInfo, DiskJunkGroup, DiskMapFolder, DuplicateGroup,
    EmptyFolderItem, InstalledApp, InternetParam, OptimizeSubTab, PrivacyTraceItem, ProtectSubTab,
    RegistryIssue, RescuePoint, Screen, ServiceItem, SpeedUpSubTab, StartupItem, TelemetryItem,
    WindowsTweak,
};

#[derive(Debug, Clone)]
pub enum Message {
    Navigate(Screen),
    NavigateSub(Screen, &'static str),
    ToggleTheme,
    ToggleSettings(bool),
    DismissToast,
    RunQuickScan,
    FixAllIssues,
    SetBoostMode(BoostMode),

    // CleanUp
    SetCleanUpSub(CleanUpSubTab),
    ToggleDiskJunk(usize),
    CleanSelectedDiskJunk,
    ToggleRegistryIssue(usize),
    FixSelectedRegistry,
    ToggleDuplicate(usize),
    CleanSelectedDuplicates,
    UninstallApp(usize),
    ToggleEmptyFolder(usize),
    CleanEmptyFolders,

    // DiskMap
    SelectDiskMapDrive(usize),

    // Optimize
    SetOptimizeSub(OptimizeSubTab),
    OptimizeDrive(usize),
    ToggleInternetParam(usize),
    ApplyInternetOptimization,
    ToggleTweak(usize),

    // SpeedUp
    SetSpeedUpSub(SpeedUpSubTab),
    ToggleStartupItem(usize),
    OptimizeService(usize),

    // Protect
    SetProtectSub(ProtectSubTab),
    TogglePrivacyTrace(usize),
    CleanPrivacyTraces,
    ToggleTelemetry(usize),
    ShredSampleFiles,

    // AllTools
    ToolsSearchChanged(String),

    // RescueCenter
    CreateRescuePoint,
    RestorePoint(usize),
    DeleteRescuePoint(usize),
}

pub struct AppState {
    pub screen: Screen,
    pub theme_mode: ThemeMode,
    pub settings_open: bool,
    pub toast: Option<String>,

    // Dashboard
    pub health_score: u32,
    pub last_scan: String,
    pub boost_mode: BoostMode,

    // Subtabs
    pub cleanup_sub: CleanUpSubTab,
    pub optimize_sub: OptimizeSubTab,
    pub speedup_sub: SpeedUpSubTab,
    pub protect_sub: ProtectSubTab,

    // Data
    pub disk_junk: Vec<DiskJunkGroup>,
    pub registry_issues: Vec<RegistryIssue>,
    pub duplicates: Vec<DuplicateGroup>,
    pub installed_apps: Vec<InstalledApp>,
    pub empty_folders: Vec<EmptyFolderItem>,
    pub drives: Vec<DiskDriveInfo>,
    pub selected_disk_map_drive: usize,
    pub disk_map_folders: Vec<DiskMapFolder>,
    pub internet_params: Vec<InternetParam>,
    pub tweaks: Vec<WindowsTweak>,
    pub startup_items: Vec<StartupItem>,
    pub services: Vec<ServiceItem>,
    pub privacy_traces: Vec<PrivacyTraceItem>,
    pub telemetry_items: Vec<TelemetryItem>,
    pub rescue_points: Vec<RescuePoint>,
    pub tools_search: String,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            screen: Screen::Dashboard,
            theme_mode: ThemeMode::Light,
            settings_open: false,
            toast: None,
            health_score: 74,
            last_scan: "Chưa quét hôm nay".to_string(),
            boost_mode: BoostMode::Off,
            cleanup_sub: CleanUpSubTab::Disk,
            optimize_sub: OptimizeSubTab::Defrag,
            speedup_sub: SpeedUpSubTab::Startup,
            protect_sub: ProtectSubTab::Privacy,
            disk_junk: data::initial_disk_junk(),
            registry_issues: data::initial_registry_issues(),
            duplicates: data::initial_duplicates(),
            installed_apps: data::initial_apps(),
            empty_folders: data::initial_empty_folders(),
            drives: data::initial_drives(),
            selected_disk_map_drive: 0,
            disk_map_folders: data::initial_disk_map(),
            internet_params: data::initial_internet_params(),
            tweaks: data::initial_tweaks(),
            startup_items: data::initial_startup_items(),
            services: data::initial_services(),
            privacy_traces: data::initial_privacy_traces(),
            telemetry_items: data::initial_telemetry(),
            rescue_points: data::initial_rescue_points(),
            tools_search: String::new(),
        }
    }
}

impl AppState {
    pub fn total_junk_mb(&self) -> f32 {
        self.disk_junk
            .iter()
            .filter(|g| !g.cleaned)
            .map(|g| g.size_mb)
            .sum()
    }

    pub fn active_registry_count(&self) -> usize {
        self.registry_issues.iter().filter(|r| !r.fixed).count()
    }

    pub fn active_privacy_count(&self) -> u32 {
        self.privacy_traces
            .iter()
            .filter(|p| !p.cleaned)
            .map(|p| p.items_count)
            .sum()
    }

    pub fn update(&mut self, msg: Message) {
        match msg {
            Message::Navigate(s) => self.screen = s,
            Message::NavigateSub(s, sub) => {
                self.screen = s;
                match s {
                    Screen::CleanUp => {
                        self.cleanup_sub = match sub {
                            "registry" => CleanUpSubTab::Registry,
                            "duplicates" => CleanUpSubTab::Duplicates,
                            "uninstall" => CleanUpSubTab::Uninstall,
                            "empty" => CleanUpSubTab::Empty,
                            _ => CleanUpSubTab::Disk,
                        };
                    }
                    Screen::Optimize => {
                        self.optimize_sub = match sub {
                            "internet" => OptimizeSubTab::Internet,
                            "tweaks" => OptimizeSubTab::Tweaks,
                            _ => OptimizeSubTab::Defrag,
                        };
                    }
                    Screen::SpeedUp => {
                        self.speedup_sub = match sub {
                            "services" => SpeedUpSubTab::Services,
                            "tasks" => SpeedUpSubTab::Tasks,
                            "live" => SpeedUpSubTab::Live,
                            _ => SpeedUpSubTab::Startup,
                        };
                    }
                    Screen::Protect => {
                        self.protect_sub = match sub {
                            "telemetry" => ProtectSubTab::Telemetry,
                            "shredder" => ProtectSubTab::Shredder,
                            "recovery" => ProtectSubTab::Recovery,
                            _ => ProtectSubTab::Privacy,
                        };
                    }
                    _ => {}
                }
            }
            Message::ToggleTheme => self.theme_mode = self.theme_mode.toggle(),
            Message::ToggleSettings(open) => self.settings_open = open,
            Message::DismissToast => self.toast = None,
            Message::RunQuickScan => {
                self.last_scan = "Vừa quét xong".to_string();
                self.toast = Some("Đã hoàn tất quét chẩn đoán hệ thống.".to_string());
            }
            Message::FixAllIssues => {
                for g in &mut self.disk_junk {
                    g.cleaned = true;
                }
                for r in &mut self.registry_issues {
                    r.fixed = true;
                }
                for p in &mut self.privacy_traces {
                    p.cleaned = true;
                }
                self.health_score = 96;
                self.last_scan = "Vừa tối ưu xong".to_string();
                self.toast = Some("Đã khắc phục toàn bộ sự cố và nâng điểm sức khỏe lên 96/100!".to_string());
            }
            Message::SetBoostMode(mode) => {
                self.boost_mode = mode;
                self.toast = Some(format!("Đã chuyển chế độ tăng tốc: {}", mode.label()));
            }
            Message::SetCleanUpSub(sub) => self.cleanup_sub = sub,
            Message::ToggleDiskJunk(i) => {
                if let Some(item) = self.disk_junk.get_mut(i) {
                    item.selected = !item.selected;
                }
            }
            Message::CleanSelectedDiskJunk => {
                let mut freed = 0.0;
                for g in &mut self.disk_junk {
                    if g.selected && !g.cleaned {
                        g.cleaned = true;
                        freed += g.size_mb;
                    }
                }
                self.health_score = (self.health_score + 6).min(100);
                self.toast = Some(format!("Đã dọn {:.1} MB tệp rác.", freed));
            }
            Message::ToggleRegistryIssue(i) => {
                if let Some(item) = self.registry_issues.get_mut(i) {
                    item.selected = !item.selected;
                }
            }
            Message::FixSelectedRegistry => {
                let mut count = 0;
                for r in &mut self.registry_issues {
                    if r.selected && !r.fixed {
                        r.fixed = true;
                        count += 1;
                    }
                }
                self.health_score = (self.health_score + 4).min(100);
                self.toast = Some(format!("Đã sửa {} lỗi Registry.", count));
            }
            Message::ToggleDuplicate(i) => {
                if let Some(item) = self.duplicates.get_mut(i) {
                    item.selected = !item.selected;
                }
            }
            Message::CleanSelectedDuplicates => {
                let mut count = 0;
                for d in &mut self.duplicates {
                    if d.selected && !d.cleaned {
                        d.cleaned = true;
                        count += 1;
                    }
                }
                self.toast = Some(format!("Đã xóa {} nhóm file trùng lặp.", count));
            }
            Message::UninstallApp(i) => {
                if i < self.installed_apps.len() {
                    let app = self.installed_apps.remove(i);
                    self.toast = Some(format!("Đã gỡ cài đặt {} và dọn tệp dư.", app.name));
                }
            }
            Message::ToggleEmptyFolder(i) => {
                if let Some(item) = self.empty_folders.get_mut(i) {
                    item.selected = !item.selected;
                }
            }
            Message::CleanEmptyFolders => {
                let before = self.empty_folders.len();
                self.empty_folders.retain(|f| !f.selected);
                let removed = before - self.empty_folders.len();
                self.toast = Some(format!("Đã xóa {} thư mục rỗng.", removed));
            }
            Message::SelectDiskMapDrive(i) => self.selected_disk_map_drive = i,
            Message::SetOptimizeSub(sub) => self.optimize_sub = sub,
            Message::OptimizeDrive(i) => {
                if let Some(d) = self.drives.get_mut(i) {
                    d.fragmentation_pct = 0;
                    self.toast = Some(format!("Đã tối ưu ổ đĩa {} ({}).", d.letter, d.drive_type));
                }
            }
            Message::ToggleInternetParam(i) => {
                if let Some(p) = self.internet_params.get_mut(i) {
                    p.enabled = !p.enabled;
                }
            }
            Message::ApplyInternetOptimization => {
                for p in &mut self.internet_params {
                    if p.enabled {
                        p.applied = true;
                    }
                }
                self.toast = Some("Đã áp dụng tối ưu kết nối Internet.".to_string());
            }
            Message::ToggleTweak(i) => {
                if let Some(t) = self.tweaks.get_mut(i) {
                    t.enabled = !t.enabled;
                }
            }
            Message::SetSpeedUpSub(sub) => self.speedup_sub = sub,
            Message::ToggleStartupItem(i) => {
                if let Some(s) = self.startup_items.get_mut(i) {
                    s.enabled = !s.enabled;
                }
            }
            Message::OptimizeService(i) => {
                if let Some(s) = self.services.get_mut(i) {
                    s.optimized = true;
                    self.toast = Some(format!("Đã tối ưu dịch vụ {}.", s.name));
                }
            }
            Message::SetProtectSub(sub) => self.protect_sub = sub,
            Message::TogglePrivacyTrace(i) => {
                if let Some(p) = self.privacy_traces.get_mut(i) {
                    p.selected = !p.selected;
                }
            }
            Message::CleanPrivacyTraces => {
                for p in &mut self.privacy_traces {
                    if p.selected {
                        p.cleaned = true;
                    }
                }
                self.health_score = (self.health_score + 4).min(100);
                self.toast = Some("Đã xóa dấu vết riêng tư đã chọn.".to_string());
            }
            Message::ToggleTelemetry(i) => {
                if let Some(t) = self.telemetry_items.get_mut(i) {
                    t.blocked = !t.blocked;
                }
            }
            Message::ShredSampleFiles => {
                self.toast = Some("Đã hủy an toàn 3 tệp nhạy cảm (chuẩn DoD 5220.22-M).".to_string());
            }
            Message::ToolsSearchChanged(q) => self.tools_search = q,
            Message::CreateRescuePoint => {
                let id = format!("rp-{}", self.rescue_points.len() + 1);
                self.rescue_points.insert(
                    0,
                    RescuePoint {
                        id,
                        title: "Điểm khôi phục thủ công".to_string(),
                        created_at: "2026-12-26 21:36".to_string(),
                        size_mb: 156,
                    },
                );
                self.toast = Some("Đã tạo điểm khôi phục mới.".to_string());
            }
            Message::RestorePoint(i) => {
                if let Some(rp) = self.rescue_points.get(i) {
                    self.toast = Some(format!("Đã khôi phục trạng thái: {}", rp.title));
                }
            }
            Message::DeleteRescuePoint(i) => {
                if i < self.rescue_points.len() {
                    self.rescue_points.remove(i);
                    self.toast = Some("Đã xóa điểm khôi phục.".to_string());
                }
            }
        }
    }
}
