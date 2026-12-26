use iced::widget::{button, column, container, row, space, text, toggler};
use iced::{Alignment, Border, Color, Element, Length};

use crate::state::{AppState, Message};
use crate::theme::{Palette, badge_style, card_style, surface_alt_style};
use crate::types::{BoostMode, SpeedUpSubTab};

pub fn view<'a>(state: &'a AppState) -> Element<'a, Message> {
    let p = Palette::from_mode(state.theme_mode);

    let subtabs = row(SpeedUpSubTab::ALL.iter().map(|&sub| {
        let active = state.speedup_sub == sub;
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
            .on_press(Message::SetSpeedUpSub(sub))
            .into()
    }))
    .spacing(8);

    let body: Element<Message> = match state.speedup_sub {
        SpeedUpSubTab::Startup => view_startup(state, p),
        SpeedUpSubTab::Services => view_services(state, p),
        SpeedUpSubTab::Tasks => view_tasks(p),
        SpeedUpSubTab::Live => view_live(state, p),
    };

    column![subtabs, body].spacing(14).into()
}

fn view_startup<'a>(state: &'a AppState, p: Palette) -> Element<'a, Message> {
    let items = column(state.startup_items.iter().enumerate().map(|(i, s)| {
        container(
            row![
                column![
                    text(s.name).size(14).color(p.text),
                    text(format!("{} • Tác động: {} ({:.1}s)", s.publisher, s.impact, s.delay_sec))
                        .size(12)
                        .color(p.text_muted),
                ]
                .spacing(2),
                space::horizontal(),
                toggler(s.enabled).on_toggle(move |_| Message::ToggleStartupItem(i)),
            ]
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding(12)
        .style(surface_alt_style(p))
        .into()
    }))
    .spacing(8);

    container(column![text("Quản lý ứng dụng khởi động cùng Windows").size(17).color(p.text), items].spacing(14))
        .width(Length::Fill)
        .padding(18)
        .style(card_style(p))
        .into()
}

fn view_services<'a>(state: &'a AppState, p: Palette) -> Element<'a, Message> {
    let items = column(state.services.iter().enumerate().map(|(i, sv)| {
        let action: Element<Message> = if sv.optimized {
            container(text("Đã tối ưu").size(11).color(p.green))
                .padding([4, 10])
                .style(badge_style(p.green_bg, p.green))
                .into()
        } else {
            button(text("Tối ưu").size(12).color(Color::WHITE))
                .padding([6, 14])
                .style(move |_, _| button::Style {
                    background: Some(p.blue.into()),
                    border: Border {
                        radius: 6.0.into(),
                        ..Default::default()
                    },
                    text_color: Color::WHITE,
                    ..Default::default()
                })
                .on_press(Message::OptimizeService(i))
                .into()
        };

        container(
            row![
                column![
                    text(sv.name).size(14).color(p.text),
                    text(format!("{} • Đề xuất: {}", sv.description, sv.recommended))
                        .size(12)
                        .color(p.text_muted),
                ]
                .spacing(2),
                space::horizontal(),
                action,
            ]
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding(12)
        .style(surface_alt_style(p))
        .into()
    }))
    .spacing(8);

    container(column![text("Tối ưu dịch vụ hệ thống").size(17).color(p.text), items].spacing(14))
        .width(Length::Fill)
        .padding(18)
        .style(card_style(p))
        .into()
}

fn view_tasks<'a>(p: Palette) -> Element<'a, Message> {
    container(
        column![
            text("Tác vụ định kỳ (Scheduled Tasks)").size(17).color(p.text),
            text("Không phát hiện tác vụ nền bất thường nào đang chiếm tài nguyên.")
                .size(13)
                .color(p.text_muted),
        ]
        .spacing(10),
    )
    .width(Length::Fill)
    .padding(18)
    .style(card_style(p))
    .into()
}

fn view_live<'a>(state: &'a AppState, p: Palette) -> Element<'a, Message> {
    let modes = row([BoostMode::Off, BoostMode::Game, BoostMode::Work, BoostMode::Eco]
        .into_iter()
        .map(|mode| {
            let active = state.boost_mode == mode;
            button(text(mode.label()).size(13))
                .padding([10, 18])
                .style(move |_, _| button::Style {
                    background: Some(if active { p.blue } else { p.surface_alt }.into()),
                    text_color: if active { Color::WHITE } else { p.text },
                    border: Border {
                        color: if active { p.blue } else { p.border },
                        width: 1.0,
                        radius: 6.0.into(),
                    },
                    ..Default::default()
                })
                .on_press(Message::SetBoostMode(mode))
                .into()
        }))
    .spacing(10);

    container(
        column![
            text("Live Boost — Tăng tốc thời gian thực").size(17).color(p.text),
            text("Ưu tiên CPU và giải phóng RAM tự động cho ứng dụng đang chạy.")
                .size(13)
                .color(p.text_muted),
            modes,
        ]
        .spacing(12),
    )
    .width(Length::Fill)
    .padding(18)
    .style(card_style(p))
    .into()
}
