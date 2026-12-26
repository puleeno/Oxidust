use iced::widget::{button, column, container, row, scrollable, space, text};
use iced::{Alignment, Border, Color, Element, Length};

use crate::components::topbar;
use crate::screens;
use crate::state::{AppState, Message};
use crate::theme::{Palette, badge_style, card_style};
use crate::types::Screen;

pub fn run() -> iced::Result {
    iced::application(AppState::default, AppState::update, view)
        .title("Auslogics BoostSpeed — Oxidust")
        .theme(|state: &AppState| state.theme_mode.to_iced_theme())
        .window_size((1200.0, 800.0))
        .run()
}

fn view(state: &AppState) -> Element<'_, Message> {
    let p = Palette::from_mode(state.theme_mode);

    let top = topbar::view(
        state.screen,
        state.theme_mode,
        state.boost_mode,
        state.rescue_points.len(),
    );

    let content: Element<Message> = match state.screen {
        Screen::Dashboard => screens::dashboard::view(state),
        Screen::CleanUp => screens::cleanup::view(state),
        Screen::DiskMap => screens::diskmap::view(state),
        Screen::Optimize => screens::optimize::view(state),
        Screen::SpeedUp => screens::speedup::view(state),
        Screen::Protect => screens::protect::view(state),
        Screen::AllTools => screens::alltools::view(state),
        Screen::RescueCenter => screens::rescue::view(state),
    };

    let mut main_col = column![top];

    if let Some(toast_msg) = &state.toast {
        let toast_bar = container(
            row![
                text(toast_msg).size(13).color(p.blue),
                space::horizontal(),
                button(text("Đóng").size(12).color(p.blue))
                    .style(button::text)
                    .on_press(Message::DismissToast),
            ]
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding([8, 20])
        .style(badge_style(p.blue_bg, p.blue));
        main_col = main_col.push(toast_bar);
    }

    if state.settings_open {
        let settings_panel = container(
            row![
                column![
                    text("Cài đặt ứng dụng").size(16).color(p.text),
                    text("Giao diện: Sáng / Tối • Tự động tạo điểm khôi phục trước khi sửa Registry")
                        .size(13)
                        .color(p.text_muted),
                ]
                .spacing(4),
                space::horizontal(),
                button(text("Đổi giao diện").size(12).color(Color::WHITE))
                    .padding([8, 14])
                    .style(move |_, _| button::Style {
                        background: Some(p.blue.into()),
                        border: Border {
                            radius: 6.0.into(),
                            ..Default::default()
                        },
                        text_color: Color::WHITE,
                        ..Default::default()
                    })
                    .on_press(Message::ToggleTheme),
                button(text("Đóng").size(12).color(p.text))
                    .padding([8, 14])
                    .style(move |_, _| button::Style {
                        background: Some(p.surface_alt.into()),
                        border: Border {
                            color: p.border,
                            width: 1.0,
                            radius: 6.0.into(),
                        },
                        text_color: p.text,
                        ..Default::default()
                    })
                    .on_press(Message::ToggleSettings(false)),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding(16)
        .style(card_style(p));

        main_col = main_col.push(container(settings_panel).padding([12, 20]));
    }

    let body = container(scrollable(container(content).padding(20).width(Length::Fill)))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(p.bg.into()),
            ..Default::default()
        });

    main_col.push(body).into()
}
