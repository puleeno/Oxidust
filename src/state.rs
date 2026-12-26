#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {

    Dashboard,
    CleanUp,
    SpeedUp,
    Optimize,
    Protect,
    RescueCenter,
    DiskMap,
    AllTools,
}

impl Default for Screen {
    fn default() -> Self { Screen::Dashboard }
}

impl Screen {
    pub const ALL: [Screen; 8] = [
        Screen::Dashboard,
        Screen::CleanUp,
        Screen::SpeedUp,
        Screen::Optimize,
        Screen::Protect,
        Screen::RescueCenter,
        Screen::DiskMap,
        Screen::AllTools,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Screen::Dashboard => "Dashboard",
            Screen::CleanUp => "Clean Up",
            Screen::SpeedUp => "Speed Up",
            Screen::Optimize => "Optimize",
            Screen::Protect => "Protect",
            Screen::RescueCenter => "Rescue Center",
            Screen::DiskMap => "Disk Map",
            Screen::AllTools => "All Tools",
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Navigate(Screen),
    Tick,
}

#[derive(Default)]
pub struct AppState {
    pub screen: Screen,
}
