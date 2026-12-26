use iced::widget::{button, column, container, row, text};
use iced::{Element, Length, Theme};

use crate::screens;
use crate::state::{AppState, Message, Screen};

pub fn run() -> iced::Result {
    iced::application(AppState::default, update, view)
        .title("Oxidust")
        .theme(|_: &AppState| Theme::Dark)
        .run()
}

fn update(state: &mut AppState, msg: Message) {
    match msg {
        Message::Navigate(s) => state.screen = s,
        Message::Tick => {}
    }
}

fn view(state: &AppState) -> Element<'_, Message> {
    let sidebar = column(
        Screen::ALL
            .iter()
            .map(|&s| {
                button(text(s.label()))
                    .width(Length::Fill)
                    .on_press(Message::Navigate(s))
                    .into()
            })
            .collect::<Vec<_>>(),
    )
    .spacing(4)
    .width(Length::Fixed(180.0));

    let content: Element<Message> = match state.screen {
        Screen::Dashboard => screens::dashboard::view(),
        Screen::CleanUp => screens::cleanup::view(),
        Screen::SpeedUp => screens::speedup::view(),
        Screen::Optimize => screens::optimize::view(),
        Screen::Protect => screens::protect::view(),
        Screen::RescueCenter => screens::rescue::view(),
        Screen::DiskMap => screens::diskmap::view(),
        Screen::AllTools => screens::alltools::view(),
    };

    row![sidebar, content].spacing(8).into()
}
