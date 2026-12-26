use iced::widget::{button, checkbox, column, container, row, scrollable, space, text};
use iced::{Alignment, Border, Color, Element, Length};

use crate::state::{AppState, Message};
use crate::theme::{Palette, badge_style, card_style, surface_alt_style};
use crate::types::CleanUpSubTab;

pub fn view<'a>(state: &'a AppState) -> Element<'a, Message> {
    let p = Palette::from_mode(state.theme_mode);

    let subtabs = row(CleanUpSubTab::ALL.iter().map(|&sub| {
        let active = state.cleanup_sub == sub;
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
            .on_press(Message::SetCleanUpSub(sub))
            .into()
    }))
    .spacing(8);

    let body: Element<Message> = match state.cleanup_sub {
        CleanUpSubTab::Disk => view_disk_junk(state, p),
        CleanUpSubTab::Registry => view_registry(state, p),
        CleanUpSubTab::Duplicates => view_duplicates(state, p),
        CleanUpSubTab::Uninstall => view_uninstall(state, p),
        CleanUpSubTab::Empty => view_empty_folders(state, p),
    };

    column![subtabs, body].spacing(14).into()
}

fn view_disk_junk<'a>(state: &'a AppState, p: Palette) -> Element<'a, Message> {
    let header = row![
        column![
            text("Dọn rác ổ đĩa").size(17).color(p.text),
            text(format!("Tổng dung lượng có thể giải phóng: {:.1} MB", state.total_junk_mb()))
                .size(13)
                .color(p.text_muted),
        ]
        .spacing(4),
        space::horizontal(),
        button(text("Dọn mục đã chọn").size(13).color(Color::WHITE))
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
            .on_press(Message::CleanSelectedDiskJunk),
    ]
    .align_y(Alignment::Center);

    let items = column(state.disk_junk.iter().enumerate().map(|(i, g)| {
        let status_badge = if g.cleaned {
            container(text("Đã dọn").size(11).color(p.green))
                .padding([3, 8])
                .style(badge_style(p.green_bg, p.green))
        } else {
            container(text(format!("{:.1} MB • {} tệp", g.size_mb, g.files)).size(11).color(p.blue))
                .padding([3, 8])
                .style(badge_style(p.blue_bg, p.blue))
        };

        container(
            row![
                checkbox(g.selected).on_toggle(move |_| Message::ToggleDiskJunk(i)),
                column![
                    text(g.name).size(14).color(p.text),
                    text(g.description).size(12).color(p.text_muted),
                ]
                .spacing(2),
                space::horizontal(),
                status_badge,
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

    container(column![header, scrollable(items)].spacing(14))
        .width(Length::Fill)
        .padding(18)
        .style(card_style(p))
        .into()
}

fn view_registry<'a>(state: &'a AppState, p: Palette) -> Element<'a, Message> {
    let header = row![
        column![
            text("Sửa lỗi Registry").size(17).color(p.text),
            text(format!("Còn {} mục cần xử lý", state.active_registry_count()))
                .size(13)
                .color(p.text_muted),
        ]
        .spacing(4),
        space::horizontal(),
        button(text("Sửa mục đã chọn").size(13).color(Color::WHITE))
            .padding([9, 16])
            .style(move |_, _| button::Style {
                background: Some(p.blue.into()),
                border: Border {
                    radius: 6.0.into(),
                    ..Default::default()
                },
                text_color: Color::WHITE,
                ..Default::default()
            })
            .on_press(Message::FixSelectedRegistry),
    ]
    .align_y(Alignment::Center);

    let items = column(state.registry_issues.iter().enumerate().map(|(i, r)| {
        let badge = if r.fixed {
            container(text("Đã sửa").size(11).color(p.green))
                .padding([3, 8])
                .style(badge_style(p.green_bg, p.green))
        } else {
            container(text(r.severity.label()).size(11).color(p.amber))
                .padding([3, 8])
                .style(badge_style(p.amber_bg, p.amber))
        };

        container(
            row![
                checkbox(r.selected).on_toggle(move |_| Message::ToggleRegistryIssue(i)),
                column![
                    text(format!("{} — {}", r.category, r.reason)).size(14).color(p.text),
                    text(r.key_path).size(11).color(p.text_muted),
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

    container(column![header, scrollable(items)].spacing(14))
        .width(Length::Fill)
        .padding(18)
        .style(card_style(p))
        .into()
}

fn view_duplicates<'a>(state: &'a AppState, p: Palette) -> Element<'a, Message> {
    let header = row![
        text("Tìm & xóa tệp trùng lặp").size(17).color(p.text),
        space::horizontal(),
        button(text("Xóa bản sao đã chọn").size(13).color(Color::WHITE))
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
            .on_press(Message::CleanSelectedDuplicates),
    ]
    .align_y(Alignment::Center);

    let items = column(state.duplicates.iter().enumerate().map(|(i, d)| {
        let status = if d.cleaned { "Đã xóa bản sao" } else { "Còn trùng" };
        container(
            row![
                checkbox(d.selected).on_toggle(move |_| Message::ToggleDuplicate(i)),
                column![
                    text(d.file_name).size(14).color(p.text),
                    text(format!("{} bản sao • {:.1} MB/tệp", d.count, d.size_mb))
                        .size(12)
                        .color(p.text_muted),
                ]
                .spacing(2),
                space::horizontal(),
                text(status).size(12).color(if d.cleaned { p.green } else { p.amber }),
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

fn view_uninstall<'a>(state: &'a AppState, p: Palette) -> Element<'a, Message> {
    let items = column(state.installed_apps.iter().enumerate().map(|(i, app)| {
        container(
            row![
                column![
                    text(format!("{} (v{})", app.name, app.version)).size(14).color(p.text),
                    text(format!("{} • {:.0} MB", app.publisher, app.size_mb))
                        .size(12)
                        .color(p.text_muted),
                ]
                .spacing(2),
                space::horizontal(),
                if app.rarely_used {
                    container(text("Ít dùng").size(11).color(p.amber))
                        .padding([3, 8])
                        .style(badge_style(p.amber_bg, p.amber))
                } else {
                    container(text("")).padding(0)
                },
                button(text("Gỡ cài đặt").size(12).color(Color::WHITE))
                    .padding([6, 12])
                    .style(move |_, _| button::Style {
                        background: Some(p.red.into()),
                        border: Border {
                            radius: 6.0.into(),
                            ..Default::default()
                        },
                        text_color: Color::WHITE,
                        ..Default::default()
                    })
                    .on_press(Message::UninstallApp(i)),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding(12)
        .style(surface_alt_style(p))
        .into()
    }))
    .spacing(8);

    container(column![text("Trình gỡ cài đặt thông minh").size(17).color(p.text), items].spacing(14))
        .width(Length::Fill)
        .padding(18)
        .style(card_style(p))
        .into()
}

fn view_empty_folders<'a>(state: &'a AppState, p: Palette) -> Element<'a, Message> {
    let header = row![
        text("Thư mục rỗng").size(17).color(p.text),
        space::horizontal(),
        button(text("Xóa thư mục đã chọn").size(13).color(Color::WHITE))
            .padding([9, 16])
            .style(move |_, _| button::Style {
                background: Some(p.blue.into()),
                border: Border {
                    radius: 6.0.into(),
                    ..Default::default()
                },
                text_color: Color::WHITE,
                ..Default::default()
            })
            .on_press(Message::CleanEmptyFolders),
    ]
    .align_y(Alignment::Center);

    let items = column(state.empty_folders.iter().enumerate().map(|(i, f)| {
        container(
            row![
                checkbox(f.selected).on_toggle(move |_| Message::ToggleEmptyFolder(i)),
                text(f.path).size(13).color(p.text),
            ]
            .spacing(10)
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
