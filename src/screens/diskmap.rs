use iced::widget::{button, column, container, progress_bar, row, space, text};
use iced::{Alignment, Border, Color, Element, Length};

use crate::state::{AppState, Message};
use crate::theme::{Palette, card_style, surface_alt_style};

pub fn view<'a>(state: &'a AppState) -> Element<'a, Message> {
    let p = Palette::from_mode(state.theme_mode);

    let drive_tabs = row(state.drives.iter().enumerate().map(|(i, d)| {
        let active = state.selected_disk_map_drive == i;
        button(text(format!("{} ({})", d.letter, d.label)).size(13))
            .padding([8, 14])
            .style(move |_, _| button::Style {
                background: Some(if active { p.blue } else { p.surface }.into()),
                text_color: if active { Color::WHITE } else { p.text },
                border: Border {
                    color: if active { p.blue } else { p.border },
                    width: 1.0,
                    radius: 6.0.into(),
                },
                ..Default::default()
            })
            .on_press(Message::SelectDiskMapDrive(i))
            .into()
    }))
    .spacing(8);

    let drive = &state.drives[state.selected_disk_map_drive.min(state.drives.len() - 1)];

    let summary = container(
        row![
            column![
                text(format!("Bản đồ dung lượng ổ {}", drive.letter)).size(17).color(p.text),
                text(format!(
                    "Đã dùng {:.1} GB / {:.0} GB ({})",
                    drive.used_gb, drive.total_gb, drive.drive_type
                ))
                .size(13)
                .color(p.text_muted),
            ]
            .spacing(4),
            space::horizontal(),
            container(
                progress_bar(0.0..=drive.total_gb, drive.used_gb)
            )
            .width(Length::Fixed(240.0)),
        ]
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding(16)
    .style(card_style(p));

    let folders = column(state.disk_map_folders.iter().map(|f| {
        let dot_color = Color::from_rgb8(
            ((f.color_hex >> 16) & 0xff) as u8,
            ((f.color_hex >> 8) & 0xff) as u8,
            (f.color_hex & 0xff) as u8,
        );

        container(
            row![
                container(text(""))
                    .width(Length::Fixed(12.0))
                    .height(Length::Fixed(12.0))
                    .style(move |_| container::Style {
                        background: Some(dot_color.into()),
                        border: Border {
                            radius: 3.0.into(),
                            ..Default::default()
                        },
                        ..Default::default()
                    }),
                column![
                    text(f.name).size(14).color(p.text),
                    text(f.path).size(12).color(p.text_muted),
                ]
                .spacing(2),
                space::horizontal(),
                text(format!("{:.1} GB ({:.1}%)", f.size_gb, f.pct))
                    .size(13)
                    .color(p.text),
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

    let list_card = container(
        column![text("Phân bổ thư mục chính").size(15).color(p.text), folders].spacing(12),
    )
    .width(Length::Fill)
    .padding(16)
    .style(card_style(p));

    column![drive_tabs, summary, list_card].spacing(14).into()
}
