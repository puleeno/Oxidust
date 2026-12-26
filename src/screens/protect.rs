use iced::widget::{button, checkbox, column, container, row, space, text, toggler};
use iced::{Alignment, Border, Color, Element, Length};

use crate::state::{AppState, Message};
use crate::theme::{Palette, badge_style, card_style, surface_alt_style};
use crate::types::ProtectSubTab;

pub fn view<'a>(state: &'a AppState) -> Element<'a, Message> {
    let p = Palette::from_mode(state.theme_mode);

    let subtabs = row(ProtectSubTab::ALL.iter().map(|&sub| {
        let active = state.protect_sub == sub;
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
            .on_press(Message::SetProtectSub(sub))
            .into()
    }))
    .spacing(8);

    let body: Element<Message> = match state.protect_sub {
        ProtectSubTab::Privacy => view_privacy(state, p),
        ProtectSubTab::Telemetry => view_telemetry(state, p),
        ProtectSubTab::Shredder => view_shredder(p),
        ProtectSubTab::Recovery => view_recovery(p),
    };

    column![subtabs, body].spacing(14).into()
}

fn view_privacy<'a>(state: &'a AppState, p: Palette) -> Element<'a, Message> {
    let header = row![
        text("Xóa dấu vết riêng tư").size(17).color(p.text),
        space::horizontal(),
        button(text("Xóa dấu vết đã chọn").size(13).color(Color::WHITE))
            .padding([9, 16])
            .style(move |_, _| button::Style {
                background: Some(p.green.into()),
                border: Border {
                    radius: 6.0.into(),
                    ..Default::default()
                },
                text_color: Color::WHITE,
                ..Default::default()
            })
            .on_press(Message::CleanPrivacyTraces),
    ]
    .align_y(Alignment::Center);

    let items = column(state.privacy_traces.iter().enumerate().map(|(i, pr)| {
        let badge = if pr.cleaned {
            container(text("Đã xóa").size(11).color(p.green))
                .padding([3, 8])
                .style(badge_style(p.green_bg, p.green))
        } else {
            container(text(format!("{} mục • {:.1} MB", pr.items_count, pr.size_mb)).size(11).color(p.amber))
                .padding([3, 8])
                .style(badge_style(p.amber_bg, p.amber))
        };

        container(
            row![
                checkbox(pr.selected).on_toggle(move |_| Message::TogglePrivacyTrace(i)),
                column![
                    text(pr.app).size(14).color(p.text),
                    text(pr.category).size(12).color(p.text_muted),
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

fn view_telemetry<'a>(state: &'a AppState, p: Palette) -> Element<'a, Message> {
    let items = column(state.telemetry_items.iter().enumerate().map(|(i, t)| {
        container(
            row![
                column![
                    text(t.name).size(14).color(p.text),
                    text(t.description).size(12).color(p.text_muted),
                ]
                .spacing(2),
                space::horizontal(),
                toggler(t.blocked).on_toggle(move |_| Message::ToggleTelemetry(i)),
            ]
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding(12)
        .style(surface_alt_style(p))
        .into()
    }))
    .spacing(8);

    container(column![text("Chặn thu thập dữ liệu (Telemetry)").size(17).color(p.text), items].spacing(14))
        .width(Length::Fill)
        .padding(18)
        .style(card_style(p))
        .into()
}

fn view_shredder<'a>(p: Palette) -> Element<'a, Message> {
    container(
        column![
            text("File Shredder — Hủy tệp an toàn").size(17).color(p.text),
            text("Ghi đè nhiều lớp (DoD 5220.22-M) để ngăn khôi phục dữ liệu nhạy cảm.")
                .size(13)
                .color(p.text_muted),
            button(text("Hủy tệp mẫu an toàn").size(13).color(Color::WHITE))
                .padding([9, 16])
                .style(move |_, _| button::Style {
                    background: Some(p.red.into()),
                    border: Border {
                        radius: 6.0.into(),
                        ..Default::default()
                    },
                    text_color: Color::WHITE,
                    ..Default::default()
                })
                .on_press(Message::ShredSampleFiles),
        ]
        .spacing(12),
    )
    .width(Length::Fill)
    .padding(18)
    .style(card_style(p))
    .into()
}

fn view_recovery<'a>(p: Palette) -> Element<'a, Message> {
    container(
        column![
            text("Khôi phục tệp đã xóa").size(17).color(p.text),
            text("Quét phân vùng để tìm lại tài liệu, hình ảnh vừa bị xóa nhầm.")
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
