use iced::widget::{button, checkbox, column, container, row, space, text};
use iced::{Alignment, Border, Color, Element, Length};

use crate::state::{AppState, Message};
use crate::theme::{Palette, badge_style, card_style, surface_alt_style};
use crate::types::OptimizeSubTab;

pub fn view<'a>(state: &'a AppState) -> Element<'a, Message> {
    let p = Palette::from_mode(state.theme_mode);

    let subtabs = row(OptimizeSubTab::ALL.iter().map(|&sub| {
        let active = state.optimize_sub == sub;
        button(text(sub.label()).size(13))
            .padding([8, 14])
            .style(move |_, _| button::Style {
                background: Some(if active { p.blue } else { p.surface }.into()),
                text_color: if active { Color::WHITE } else { p.text_muted },
                border: Border {
                    color: if active { p.blue } else { p.border },
                    width: 1.0,
                    radius: 6.0.into(),
                },
                ..Default::default()
            })
            .on_press(Message::SetOptimizeSub(sub))
            .into()
    }))
    .spacing(8);

    let body: Element<Message> = match state.optimize_sub {
        OptimizeSubTab::Defrag => view_defrag(state, p),
        OptimizeSubTab::Internet => view_internet(state, p),
        OptimizeSubTab::Tweaks => view_tweaks(state, p),
    };

    column![subtabs, body].spacing(14).into()
}

fn view_defrag<'a>(state: &'a AppState, p: Palette) -> Element<'a, Message> {
    let items = column(state.drives.iter().enumerate().map(|(i, d)| {
        container(
            row![
                column![
                    text(format!("{} ({}) — {}", d.letter, d.label, d.drive_type))
                        .size(14)
                        .color(p.text),
                    text(format!(
                        "Phân mảnh: {}% • Sức khỏe: {}% • Nhiệt độ: {}°C",
                        d.fragmentation_pct, d.health_pct, d.temp_c
                    ))
                    .size(12)
                    .color(p.text_muted),
                ]
                .spacing(4),
                space::horizontal(),
                button(text("Tối ưu ngay").size(12).color(Color::WHITE))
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
                    .on_press(Message::OptimizeDrive(i)),
            ]
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding(14)
        .style(surface_alt_style(p))
        .into()
    }))
    .spacing(10);

    container(column![text("Chống phân mảnh & SSD Trim").size(17).color(p.text), items].spacing(14))
        .width(Length::Fill)
        .padding(18)
        .style(card_style(p))
        .into()
}

fn view_internet<'a>(state: &'a AppState, p: Palette) -> Element<'a, Message> {
    let header = row![
        text("Tối ưu thông số mạng TCP/IP").size(17).color(p.text),
        space::horizontal(),
        button(text("Áp dụng tối ưu").size(13).color(Color::WHITE))
            .padding([8, 16])
            .style(move |_, _| button::Style {
                background: Some(p.green.into()),
                border: Border {
                    radius: 6.0.into(),
                    ..Default::default()
                },
                text_color: Color::WHITE,
                ..Default::default()
            })
            .on_press(Message::ApplyInternetOptimization),
    ]
    .align_y(Alignment::Center);

    let items = column(state.internet_params.iter().enumerate().map(|(i, param)| {
        let badge = if param.applied {
            container(text("Đã áp dụng").size(11).color(p.green))
                .padding([3, 8])
                .style(badge_style(p.green_bg, p.green))
        } else {
            container(text(format!("Đề xuất: {}", param.recommended)).size(11).color(p.blue))
                .padding([3, 8])
                .style(badge_style(p.blue_bg, p.blue))
        };

        container(
            row![
                checkbox(param.enabled).on_toggle(move |_| Message::ToggleInternetParam(i)),
                column![
                    text(param.name).size(14).color(p.text),
                    text(format!("Hiện tại: {}", param.current)).size(12).color(p.text_muted),
                ]
                .spacing(2),
                space::horizontal(),
                badge,
            ]
            .spacing(12)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding(12)
        .style(surface_alt_style(p))
        .into()
    }))
    .spacing(8);

    container(column![header, items].spacing(14))
        .width(Length::Fill)
        .padding(18)
        .style(card_style(p))
        .into()
}

fn view_tweaks<'a>(state: &'a AppState, p: Palette) -> Element<'a, Message> {
    let items = column(state.tweaks.iter().enumerate().map(|(i, tw)| {
        container(
            row![
                checkbox(tw.enabled).on_toggle(move |_| Message::ToggleTweak(i)),
                column![
                    text(format!("[{}] {}", tw.category, tw.title)).size(14).color(p.text),
                    text(tw.description).size(12).color(p.text_muted),
                ]
                .spacing(2),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding(12)
        .style(surface_alt_style(p))
        .into()
    }))
    .spacing(8);

    container(column![text("Tinh chỉnh Windows").size(17).color(p.text), items].spacing(14))
        .width(Length::Fill)
        .padding(18)
        .style(card_style(p))
        .into()
}
