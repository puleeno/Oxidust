use crate::types::{
    DiskDriveInfo, DiskJunkGroup, DiskMapFolder, DuplicateGroup, EmptyFolderItem, InstalledApp,
    InternetParam, PrivacyTraceItem, RegistryIssue, RescuePoint, ServiceItem, Severity,
    StartupItem, TelemetryItem, WindowsTweak,
};

pub fn initial_disk_junk() -> Vec<DiskJunkGroup> {
    vec![
        DiskJunkGroup {
            id: "win_temp",
            name: "Tệp tạm Windows (Temp)",
            description: "Các tệp tạm do hệ thống và trình cài đặt tạo ra",
            size_mb: 1420.5,
            files: 1842,
            selected: true,
            cleaned: false,
        },
        DiskJunkGroup {
            id: "browser_cache",
            name: "Bộ nhớ đệm trình duyệt",
            description: "Chrome, Edge, Firefox cache và dữ liệu web cũ",
            size_mb: 890.2,
            files: 4310,
            selected: true,
            cleaned: false,
        },
        DiskJunkGroup {
            id: "win_update",
            name: "Windows Update Cache",
            description: "Gói cập nhật cũ đã cài đặt xong",
            size_mb: 2150.0,
            files: 312,
            selected: true,
            cleaned: false,
        },
        DiskJunkGroup {
            id: "recycle_bin",
            name: "Thùng rác (Recycle Bin)",
            description: "Các tệp đã xóa nhưng chưa dọn sạch",
            size_mb: 640.8,
            files: 128,
            selected: false,
            cleaned: false,
        },
        DiskJunkGroup {
            id: "crash_dumps",
            name: "Báo cáo lỗi & Memory Dumps",
            description: "Nhật ký sự cố ứng dụng và BSOD dump",
            size_mb: 310.4,
            files: 24,
            selected: true,
            cleaned: false,
        },
    ]
}

pub fn initial_registry_issues() -> Vec<RegistryIssue> {
    vec![
        RegistryIssue {
            id: "reg1",
            category: "Đường dẫn ứng dụng",
            key_path: r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\oldapp.exe",
            reason: "Đường dẫn thực thi không còn tồn tại",
            severity: Severity::Medium,
            selected: true,
            fixed: false,
        },
        RegistryIssue {
            id: "reg2",
            category: "Phần mở rộng tệp",
            key_path: r"HKCR\.tmp_bak\OpenWithProgids",
            reason: "Liên kết định dạng tệp mồ côi",
            severity: Severity::Low,
            selected: true,
            fixed: false,
        },
        RegistryIssue {
            id: "reg3",
            category: "Shared DLLs",
            key_path: r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\SharedDLLs",
            reason: "Tham chiếu DLL bị thiếu (legacy_codec.dll)",
            severity: Severity::High,
            selected: true,
            fixed: false,
        },
        RegistryIssue {
            id: "reg4",
            category: "Startup Entries",
            key_path: r"HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Run\UpdaterGhost",
            reason: "Mục khởi động trỏ tới tệp đã bị gỡ bỏ",
            severity: Severity::Medium,
            selected: true,
            fixed: false,
        },
    ]
}

pub fn initial_duplicates() -> Vec<DuplicateGroup> {
    vec![
        DuplicateGroup {
            id: "dup1",
            file_name: "project_backup_2025.zip",
            size_mb: 485.0,
            count: 3,
            selected: true,
            cleaned: false,
        },
        DuplicateGroup {
            id: "dup2",
            file_name: "IMG_20251104_142210.jpg",
            size_mb: 12.4,
            count: 4,
            selected: true,
            cleaned: false,
        },
        DuplicateGroup {
            id: "dup3",
            file_name: "installer_v2.4.exe",
            size_mb: 164.0,
            count: 2,
            selected: false,
            cleaned: false,
        },
    ]
}

pub fn initial_apps() -> Vec<InstalledApp> {
    vec![
        InstalledApp {
            id: "app1",
            name: "Adobe Creative Cloud",
            publisher: "Adobe Inc.",
            version: "6.2.0.554",
            size_mb: 1840.0,
            rarely_used: false,
        },
        InstalledApp {
            id: "app2",
            name: "Old Video Converter Pro",
            publisher: "MediaSoft",
            version: "3.1.4",
            size_mb: 420.0,
            rarely_used: true,
        },
        InstalledApp {
            id: "app3",
            name: "Visual Studio Code",
            publisher: "Microsoft Corporation",
            version: "1.95.2",
            size_mb: 380.0,
            rarely_used: false,
        },
        InstalledApp {
            id: "app4",
            name: "Legacy PDF Reader 2021",
            publisher: "DocTools Ltd.",
            version: "2.0.1",
            size_mb: 215.0,
            rarely_used: true,
        },
    ]
}

pub fn initial_empty_folders() -> Vec<EmptyFolderItem> {
    vec![
        EmptyFolderItem {
            id: "ef1",
            path: r"C:\Users\Admin\AppData\Local\Temp\OldInstaller_01",
            selected: true,
        },
        EmptyFolderItem {
            id: "ef2",
            path: r"C:\ProgramData\LegacySoft\Cache",
            selected: true,
        },
        EmptyFolderItem {
            id: "ef3",
            path: r"D:\Downloads\Extracted_Temp",
            selected: true,
        },
    ]
}

pub fn initial_drives() -> Vec<DiskDriveInfo> {
    vec![
        DiskDriveInfo {
            letter: "C:",
            label: "Windows System",
            drive_type: "SSD NVMe",
            total_gb: 512.0,
            used_gb: 318.4,
            fragmentation_pct: 3,
            health_pct: 98,
            temp_c: 41,
        },
        DiskDriveInfo {
            letter: "D:",
            label: "Data & Games",
            drive_type: "HDD SATA",
            total_gb: 2000.0,
            used_gb: 1240.0,
            fragmentation_pct: 14,
            health_pct: 94,
            temp_c: 36,
        },
    ]
}

pub fn initial_internet_params() -> Vec<InternetParam> {
    vec![
        InternetParam {
            id: "net1",
            name: "TCP Window Auto-Tuning",
            current: "normal",
            recommended: "experimental / high",
            enabled: true,
            applied: false,
        },
        InternetParam {
            id: "net2",
            name: "MTU Size (Ethernet)",
            current: "1480",
            recommended: "1500",
            enabled: true,
            applied: false,
        },
        InternetParam {
            id: "net3",
            name: "DNS Cache TTL",
            current: "86400s",
            recommended: "43200s",
            enabled: true,
            applied: false,
        },
    ]
}

pub fn initial_tweaks() -> Vec<WindowsTweak> {
    vec![
        WindowsTweak {
            id: "tw1",
            category: "Hiệu suất",
            title: "Tắt hiệu ứng mờ trong suốt không cần thiết",
            description: "Giảm tải GPU khi chuyển đổi cửa sổ",
            enabled: true,
        },
        WindowsTweak {
            id: "tw2",
            category: "File Explorer",
            title: "Hiển thị đuôi tệp mở rộng mặc định",
            description: "Giúp nhận diện nhanh loại tệp và tránh giả mạo",
            enabled: true,
        },
        WindowsTweak {
            id: "tw3",
            category: "Hệ thống",
            title: "Giảm thời gian chờ tắt ứng dụng khi Shutdown",
            description: "Đặt WaitToKillAppTimeout xuống 2000ms",
            enabled: false,
        },
        WindowsTweak {
            id: "tw4",
            category: "Mạng",
            title: "Tắt giới hạn băng thông QoS dự phòng",
            description: "Giải phóng 20% băng thông mặc định của Windows",
            enabled: false,
        },
    ]
}

pub fn initial_startup_items() -> Vec<StartupItem> {
    vec![
        StartupItem {
            id: "st1",
            name: "Discord",
            publisher: "Discord Inc.",
            impact: "Cao",
            delay_sec: 4.2,
            enabled: true,
        },
        StartupItem {
            id: "st2",
            name: "Steam Client Bootstrapper",
            publisher: "Valve Corporation",
            impact: "Cao",
            delay_sec: 5.8,
            enabled: false,
        },
        StartupItem {
            id: "st3",
            name: "OneDrive",
            publisher: "Microsoft Corporation",
            impact: "Trung bình",
            delay_sec: 2.6,
            enabled: true,
        },
        StartupItem {
            id: "st4",
            name: "Windows Security Notification",
            publisher: "Microsoft Corporation",
            impact: "Thấp",
            delay_sec: 0.4,
            enabled: true,
        },
    ]
}

pub fn initial_services() -> Vec<ServiceItem> {
    vec![
        ServiceItem {
            id: "sv1",
            name: "Print Spooler",
            description: "Quản lý hàng đợi in ấn",
            status: "Đang chạy",
            recommended: "Thủ công (nếu không dùng máy in)",
            optimized: false,
        },
        ServiceItem {
            id: "sv2",
            name: "Connected User Experiences and Telemetry",
            description: "Thu thập dữ liệu chẩn đoán gửi về Microsoft",
            status: "Đang chạy",
            recommended: "Tắt",
            optimized: false,
        },
        ServiceItem {
            id: "sv3",
            name: "SysMain (Superfetch)",
            description: "Tải trước ứng dụng thường dùng vào RAM",
            status: "Đang chạy",
            recommended: "Tối ưu cho SSD",
            optimized: true,
        },
    ]
}

pub fn initial_privacy_traces() -> Vec<PrivacyTraceItem> {
    vec![
        PrivacyTraceItem {
            id: "pr1",
            app: "Google Chrome",
            category: "Lịch sử duyệt web & Cookies",
            items_count: 1240,
            size_mb: 142.0,
            selected: true,
            cleaned: false,
        },
        PrivacyTraceItem {
            id: "pr2",
            app: "Microsoft Edge",
            category: "Cache & Form Autofill",
            items_count: 580,
            size_mb: 68.5,
            selected: true,
            cleaned: false,
        },
        PrivacyTraceItem {
            id: "pr3",
            app: "Windows Explorer",
            category: "Lịch sử tệp mở gần đây",
            items_count: 95,
            size_mb: 2.1,
            selected: true,
            cleaned: false,
        },
    ]
}

pub fn initial_telemetry() -> Vec<TelemetryItem> {
    vec![
        TelemetryItem {
            id: "tel1",
            name: "Windows Diagnostic Data",
            description: "Ngăn gửi nhật ký sử dụng hệ thống",
            blocked: true,
        },
        TelemetryItem {
            id: "tel2",
            name: "Advertising ID",
            description: "Tắt mã định danh quảng cáo theo dõi ứng dụng",
            blocked: true,
        },
        TelemetryItem {
            id: "tel3",
            name: "Cortana & Search Telemetry",
            description: "Chặn đồng bộ lịch sử tìm kiếm lên cloud",
            blocked: false,
        },
    ]
}

pub fn initial_rescue_points() -> Vec<RescuePoint> {
    vec![
        RescuePoint {
            id: "rp-1".to_string(),
            title: "Trước khi dọn Registry & Tối ưu mạng".to_string(),
            created_at: "2026-12-26 09:15".to_string(),
            size_mb: 128,
        },
        RescuePoint {
            id: "rp-2".to_string(),
            title: "Điểm khôi phục tự động hàng tuần".to_string(),
            created_at: "2026-12-20 18:30".to_string(),
            size_mb: 245,
        },
    ]
}

pub fn initial_disk_map() -> Vec<DiskMapFolder> {
    vec![
        DiskMapFolder {
            name: "Windows",
            path: r"C:\Windows",
            size_gb: 34.2,
            pct: 10.7,
            color_hex: 0x0072c6,
        },
        DiskMapFolder {
            name: "Program Files",
            path: r"C:\Program Files",
            size_gb: 82.6,
            pct: 25.9,
            color_hex: 0x2fa849,
        },
        DiskMapFolder {
            name: "Users",
            path: r"C:\Users",
            size_gb: 146.8,
            pct: 46.1,
            color_hex: 0xe68a19,
        },
        DiskMapFolder {
            name: "ProgramData",
            path: r"C:\ProgramData",
            size_gb: 28.4,
            pct: 8.9,
            color_hex: 0x7c3aed,
        },
        DiskMapFolder {
            name: "Khác & Hệ thống",
            path: r"C:\$Recycle.Bin",
            size_gb: 26.4,
            pct: 8.4,
            color_hex: 0x64748b,
        },
    ]
}
