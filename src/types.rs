#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Screen {
    #[default]
    Dashboard,
    CleanUp,
    DiskMap,
    Optimize,
    SpeedUp,
    Protect,
    AllTools,
    RescueCenter,
}

impl Screen {
    pub const ALL: [Screen; 8] = [
        Screen::Dashboard,
        Screen::CleanUp,
        Screen::DiskMap,
        Screen::Optimize,
        Screen::SpeedUp,
        Screen::Protect,
        Screen::AllTools,
        Screen::RescueCenter,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Screen::Dashboard => "Chẩn đoán",
            Screen::CleanUp => "Dọn dẹp",
            Screen::DiskMap => "DiskMap",
            Screen::Optimize => "Tối ưu hóa",
            Screen::SpeedUp => "Tăng tốc",
            Screen::Protect => "Bảo vệ",
            Screen::AllTools => "Tất cả công cụ",
            Screen::RescueCenter => "Cứu hộ",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CleanUpSubTab {
    #[default]
    Disk,
    Registry,
    Duplicates,
    Uninstall,
    Empty,
}

impl CleanUpSubTab {
    pub const ALL: [CleanUpSubTab; 5] = [
        CleanUpSubTab::Disk,
        CleanUpSubTab::Registry,
        CleanUpSubTab::Duplicates,
        CleanUpSubTab::Uninstall,
        CleanUpSubTab::Empty,
    ];

    pub fn label(self) -> &'static str {
        match self {
            CleanUpSubTab::Disk => "Dọn rác ổ đĩa",
            CleanUpSubTab::Registry => "Sửa Registry",
            CleanUpSubTab::Duplicates => "Tìm file trùng",
            CleanUpSubTab::Uninstall => "Gỡ cài đặt",
            CleanUpSubTab::Empty => "Thư mục rỗng",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OptimizeSubTab {
    #[default]
    Defrag,
    Internet,
    Tweaks,
}

impl OptimizeSubTab {
    pub const ALL: [OptimizeSubTab; 3] = [
        OptimizeSubTab::Defrag,
        OptimizeSubTab::Internet,
        OptimizeSubTab::Tweaks,
    ];

    pub fn label(self) -> &'static str {
        match self {
            OptimizeSubTab::Defrag => "Chống phân mảnh & SSD",
            OptimizeSubTab::Internet => "Tối ưu Internet",
            OptimizeSubTab::Tweaks => "Tinh chỉnh Windows",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SpeedUpSubTab {
    #[default]
    Startup,
    Services,
    Tasks,
    Live,
}

impl SpeedUpSubTab {
    pub const ALL: [SpeedUpSubTab; 4] = [
        SpeedUpSubTab::Startup,
        SpeedUpSubTab::Services,
        SpeedUpSubTab::Tasks,
        SpeedUpSubTab::Live,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SpeedUpSubTab::Startup => "Khởi động",
            SpeedUpSubTab::Services => "Dịch vụ",
            SpeedUpSubTab::Tasks => "Tác vụ định kỳ",
            SpeedUpSubTab::Live => "Live Boost",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ProtectSubTab {
    #[default]
    Privacy,
    Telemetry,
    Shredder,
    Recovery,
}

impl ProtectSubTab {
    pub const ALL: [ProtectSubTab; 4] = [
        ProtectSubTab::Privacy,
        ProtectSubTab::Telemetry,
        ProtectSubTab::Shredder,
        ProtectSubTab::Recovery,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ProtectSubTab::Privacy => "Dấu vết riêng tư",
            ProtectSubTab::Telemetry => "Chặn Telemetry",
            ProtectSubTab::Shredder => "Hủy file an toàn",
            ProtectSubTab::Recovery => "Khôi phục file",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BoostMode {
    #[default]
    Off,
    Game,
    Work,
    Eco,
}

impl BoostMode {
    pub fn label(self) -> &'static str {
        match self {
            BoostMode::Off => "Tắt",
            BoostMode::Game => "Chơi game",
            BoostMode::Work => "Làm việc",
            BoostMode::Eco => "Tiết kiệm pin",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Low,
    Medium,
    High,
}

impl Severity {
    pub fn label(self) -> &'static str {
        match self {
            Severity::Low => "Thấp",
            Severity::Medium => "Trung bình",
            Severity::High => "Cao",
        }
    }
}

#[derive(Debug, Clone)]
pub struct DiskJunkGroup {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub size_mb: f32,
    pub files: u32,
    pub selected: bool,
    pub cleaned: bool,
}

#[derive(Debug, Clone)]
pub struct RegistryIssue {
    pub id: &'static str,
    pub category: &'static str,
    pub key_path: &'static str,
    pub reason: &'static str,
    pub severity: Severity,
    pub selected: bool,
    pub fixed: bool,
}

#[derive(Debug, Clone)]
pub struct DuplicateGroup {
    pub id: &'static str,
    pub file_name: &'static str,
    pub size_mb: f32,
    pub count: u32,
    pub selected: bool,
    pub cleaned: bool,
}

#[derive(Debug, Clone)]
pub struct InstalledApp {
    pub id: &'static str,
    pub name: &'static str,
    pub publisher: &'static str,
    pub version: &'static str,
    pub size_mb: f32,
    pub rarely_used: bool,
}

#[derive(Debug, Clone)]
pub struct EmptyFolderItem {
    pub id: &'static str,
    pub path: &'static str,
    pub selected: bool,
}

#[derive(Debug, Clone)]
pub struct DiskDriveInfo {
    pub letter: &'static str,
    pub label: &'static str,
    pub drive_type: &'static str,
    pub total_gb: f32,
    pub used_gb: f32,
    pub fragmentation_pct: u32,
    pub health_pct: u32,
    pub temp_c: u32,
}

#[derive(Debug, Clone)]
pub struct InternetParam {
    pub id: &'static str,
    pub name: &'static str,
    pub current: &'static str,
    pub recommended: &'static str,
    pub enabled: bool,
    pub applied: bool,
}

#[derive(Debug, Clone)]
pub struct WindowsTweak {
    pub id: &'static str,
    pub category: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub enabled: bool,
}

#[derive(Debug, Clone)]
pub struct StartupItem {
    pub id: &'static str,
    pub name: &'static str,
    pub publisher: &'static str,
    pub impact: &'static str,
    pub delay_sec: f32,
    pub enabled: bool,
}

#[derive(Debug, Clone)]
pub struct ServiceItem {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub status: &'static str,
    pub recommended: &'static str,
    pub optimized: bool,
}

#[derive(Debug, Clone)]
pub struct PrivacyTraceItem {
    pub id: &'static str,
    pub app: &'static str,
    pub category: &'static str,
    pub items_count: u32,
    pub size_mb: f32,
    pub selected: bool,
    pub cleaned: bool,
}

#[derive(Debug, Clone)]
pub struct TelemetryItem {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub blocked: bool,
}

#[derive(Debug, Clone)]
pub struct RescuePoint {
    pub id: String,
    pub title: String,
    pub created_at: String,
    pub size_mb: u32,
}

#[derive(Debug, Clone)]
pub struct DiskMapFolder {
    pub name: &'static str,
    pub path: &'static str,
    pub size_gb: f32,
    pub pct: f32,
    pub color_hex: u32,
}
