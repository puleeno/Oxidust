use iced::widget::{button, column, container, row, rule, space, text};
use iced::{Alignment, Border, Color, Element, Length};

use crate::state::Message;
use crate::theme::{Palette, ThemeMode, badge_style};
use crate::types::{BoostMode, Screen};

pub fn view<'a>(
    active: Screen,
    theme_mode: ThemeMode,
    boost_mode: BoostMode,
    rescue_count: usize,
) -> Element<'a, Message> {
    let p = Palette::from_mode(theme_mode);

    let brand = button(
        row![
            container(text("B").size(16).color(Color::WHITE))
                .width(Length::Fixed(30.0))
                .height(Length::Fixed(30.0))
                .center_x(Length::Fixed(30.0))
                .center_y(Length::Fixed(30.0))
                .style(move |_| container::Style {
                    background: Some(p.blue.into()),
                    border: Border {
                        radius: 6.0.into(),
                        ..Default::default()
                    },
                    ..Default::default()
                }),
            text("Auslogics ").size(17).color(p.text),
            text("BoostSpeed").size(17).color(p.blue),
        ]
        .align_y(Alignment::Center)
        .spacing(4),
    )
    .style(button::text)
    .on_press(Message::Navigate(Screen::Dashboard));

    let mut utility_row = row![].spacing(8).align_y(Alignment::Center);

    if boost_mode != BoostMode::Off {
        let boost_badge = button(
            container(
                text(format!("Đang bật tăng tốc: {}", boost_mode.label()))
                    .size(12)
                    .color(p.green),
            )
            .padding([5, 10])
            .style(badge_style(p.green_bg, p.green)),
        )
        .style(button::text)
        .on_press(Message::Navigate(Screen::SpeedUp));
        utility_row = utility_row.push(boost_badge);
    }

    let theme_label = match theme_mode {
        ThemeMode::Light => "Tối",
        ThemeMode::Dark => "Sáng",
    };

    let theme_btn = button(text(theme_label).size(13).color(p.text_muted))
        .padding([6, 12])
        .style(move |_, status| button::Style {
            background: Some(
                if matches!(status, button::Status::Hovered) {
                    p.bg
                } else {
                    p.surface_alt
                }
                .into(),
            ),
            border: Border {
                color: p.border,
                width: 1.0,
                radius: 6.0.into(),
            },
            text_color: p.text_muted,
            ..Default::default()
        })
        .on_press(Message::ToggleTheme);

    let settings_btn = button(text("Cài đặt").size(13).color(p.text))
        .padding([6, 12])
        .style(move |_, status| button::Style {
            background: Some(
                if matches!(status, button::Status::Hovered) {
                    p.bg
                } else {
                    p.surface_alt
                }
                .into(),
            ),
            border: Border {
                color: p.border,
                width: 1.0,
                radius: 6.0.into(),
            },
            text_color: p.text,
            ..Default::default()
        })
        .on_press(Message::ToggleSettings(true));

    utility_row = utility_row.push(theme_btn).push(settings_btn);

    let title_strip = container(
        row![brand, space::horizontal(), utility_row]
            .align_y(Alignment::Center)
            .padding([10, 20]),
    )
    .width(Length::Fill)
    .style(move |_| container::Style {
        background: Some(p.surface.into()),
        ..Default::default()
    });

    let nav_items = row(Screen::ALL.iter().map(|&screen| {
        let is_active = screen == active;
        let label = if screen == Screen::RescueCenter && rescue_count > 0 {
            format!("{} ({})", screen.label(), rescue_count)
        } else {
            screen.label().to_string()
        };

        button(text(label).size(13))
            .padding([10, 14])
            .style(move |_, status| {
                let bg = if is_active {
                    p.surface
                } else if matches!(status, button::Status::Hovered) {
                    p.surface
                } else {
                    p.surface_alt
                };
                let fg = if is_active { p.blue } else { p.text_muted };
                button::Style {
                    background: Some(bg.into()),
                    text_color: fg,
                    border: Border {
                        color: if is_active { p.blue } else { Color::TRANSPARENT },
                        width: if is_active { 1.0 } else { 0.0 },
                        radius: 4.0.into(),
                    },
                    ..Default::default()
                }
            })
            .on_press(Message::Navigate(screen))
            .into()
    }))
    .spacing(4)
    .padding([4, 20]);

    let nav_strip = container(nav_items)
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(p.surface_alt.into()),
            ..Default::default()
        });

    column![title_strip, rule::horizontal(1), nav_strip, rule::horizontal(1)].into()
}
