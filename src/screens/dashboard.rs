use iced::widget::{button, column, container, row, space, text};
use iced::{Alignment, Border, Color, Element, Length};

use crate::components::health_gauge;
use crate::state::{AppState, Message};
use crate::theme::{Palette, badge_style, card_style, surface_alt_style};
use crate::types::{BoostMode, Screen};

pub fn view<'a>(state: &'a AppState) -> Element<'a, Message> {
    let p = Palette::from_mode(state.theme_mode);

    let status_text = if state.health_score >= 85 {
        ("Hệ thống khỏe mạnh", p.green)
    } else if state.health_score >= 60 {
        ("Cần tối ưu hóa nhẹ", p.amber)
    } else {
        ("Phát hiện nhiều sự cố", p.red)
    };

    let hero_left = row![
        health_gauge::view(state.health_score, p),
        column![
            text(status_text.0).size(20).color(status_text.1),
            text(format!(
                "Lần quét cuối: {} • Rác: {:.1} MB • Registry: {} lỗi",
                state.last_scan,
                state.total_junk_mb(),
                state.active_registry_count()
            ))
            .size(13)
            .color(p.text_muted),
            row![
                button(text("Quét nhanh").size(13).color(Color::WHITE))
                    .padding([9, 18])
                    .style(move |_, _| button::Style {
                        background: Some(p.blue.into()),
                        border: Border {
                            radius: 6.0.into(),
                            ..Default::default()
                        },
                        text_color: Color::WHITE,
                        ..Default::default()
                    })
                    .on_press(Message::RunQuickScan),
                button(text("Khắc phục tất cả").size(13).color(Color::WHITE))
                    .padding([9, 18])
                    .style(move |_, _| button::Style {
                        background: Some(p.green.into()),
                        border: Border {
                            radius: 6.0.into(),
                            ..Default::default()
                        },
                        text_color: Color::WHITE,
                        ..Default::default()
                    })
                    .on_press(Message::FixAllIssues),
            ]
            .spacing(10)
        ]
        .spacing(10)
    ]
    .spacing(20)
    .align_y(Alignment::Center);

    let hero_card = container(hero_left)
        .width(Length::Fill)
        .padding(20)
        .style(card_style(p));

    // 4-pillar summary cards
    let pillars = row![
        pillar_card(
            p,
            "Dọn dẹp ổ đĩa",
            format!("{:.1} MB rác", state.total_junk_mb()),
            "Tệp tạm, cache & thùng rác",
            Screen::CleanUp,
            "disk",
            p.blue,
        ),
        pillar_card(
            p,
            "Ổn định hệ thống",
            format!("{} lỗi Registry", state.active_registry_count()),
            "Khóa mồ côi & DLL thiếu",
            Screen::CleanUp,
            "registry",
            p.amber,
        ),
        pillar_card(
            p,
            "Tốc độ & Khởi động",
            format!(
                "{} mục bật",
                state.startup_items.iter().filter(|s| s.enabled).count()
            ),
            "Ứng dụng khởi động & dịch vụ",
            Screen::SpeedUp,
            "startup",
            p.green,
        ),
        pillar_card(
            p,
            "Quyền riêng tư",
            format!("{} dấu vết", state.active_privacy_count()),
            "Lịch sử web & Telemetry",
            Screen::Protect,
            "privacy",
            p.red,
        ),
    ]
    .spacing(12);

    // Boost Mode selector
    let boost_row = row![
        column![
            text("Chế độ tăng tốc (Live Boost)").size(15).color(p.text),
            text("Tự động phân bổ CPU/RAM theo nhu cầu sử dụng")
                .size(12)
                .color(p.text_muted),
        ]
        .spacing(3),
        space::horizontal(),
        row([BoostMode::Off, BoostMode::Game, BoostMode::Work, BoostMode::Eco]
            .into_iter()
            .map(|mode| {
                let active = state.boost_mode == mode;
                button(text(mode.label()).size(12))
                    .padding([7, 14])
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
        .spacing(8)
    ]
    .align_y(Alignment::Center);

    let boost_card = container(boost_row)
        .width(Length::Fill)
        .padding(16)
        .style(card_style(p));

    // System metrics
    let metrics = row![
        metric_box(p, "CPU", "18%", "Intel Core i7-13700H • 3.4 GHz", p.blue, p.blue_bg),
        metric_box(p, "RAM", "6.8 / 16 GB", "42% đang sử dụng", p.green, p.green_bg),
        metric_box(p, "Ổ đĩa C:", "318 / 512 GB", "SSD NVMe • 98% sức khỏe", p.amber, p.amber_bg),
        metric_box(p, "Nhiệt độ", "41°C", "Trạng thái mát mẻ", p.green, p.green_bg),
    ]
    .spacing(12);

    column![hero_card, pillars, boost_card, metrics]
        .spacing(16)
        .into()
}

fn pillar_card<'a>(
    p: Palette,
    title: &'static str,
    value: String,
    subtitle: &'static str,
    target: Screen,
    sub: &'static str,
    accent: Color,
) -> Element<'a, Message> {
    button(
        container(
            column![
                text(title).size(13).color(p.text_muted),
                text(value).size(18).color(accent),
                text(subtitle).size(12).color(p.text_muted),
            ]
            .spacing(6),
        )
        .width(Length::Fill)
        .padding(16)
        .style(card_style(p)),
    )
    .width(Length::FillPortion(1))
    .padding(0)
    .style(button::text)
    .on_press(Message::NavigateSub(target, sub))
    .into()
}

fn metric_box<'a>(
    p: Palette,
    label: &'static str,
    value: &'static str,
    sub: &'static str,
    fg: Color,
    bg: Color,
) -> Element<'a, Message> {
    container(
        column![
            row![
                text(label).size(13).color(p.text_muted),
                space::horizontal(),
                container(text(value).size(12).color(fg))
                    .padding([3, 8])
                    .style(badge_style(bg, fg)),
            ]
            .align_y(Alignment::Center),
            text(sub).size(12).color(p.text_muted),
        ]
        .spacing(8),
    )
    .width(Length::FillPortion(1))
    .padding(14)
    .style(surface_alt_style(p))
    .into()
}
