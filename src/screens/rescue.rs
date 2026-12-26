use iced::widget::{button, column, container, row, space, text};
use iced::{Alignment, Border, Color, Element, Length};

use crate::state::{AppState, Message};
use crate::theme::{Palette, card_style, surface_alt_style};

pub fn view<'a>(state: &'a AppState) -> Element<'a, Message> {
    let p = Palette::from_mode(state.theme_mode);

    let header = row![
        column![
            text("Trung tâm cứu hộ (Rescue Center)").size(17).color(p.text),
            text("Sao lưu và khôi phục các thay đổi hệ thống an toàn")
                .size(13)
                .color(p.text_muted),
        ]
        .spacing(4),
        space::horizontal(),
        button(text("+ Tạo điểm khôi phục").size(13).color(Color::WHITE))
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
            .on_press(Message::CreateRescuePoint),
    ]
    .align_y(Alignment::Center);

    let items = column(state.rescue_points.iter().enumerate().map(|(i, rp)| {
        container(
            row![
                column![
                    text(&rp.title).size(14).color(p.text),
                    text(format!("{} • {} MB", rp.created_at, rp.size_mb))
                        .size(12)
                        .color(p.text_muted),
                ]
                .spacing(2),
                space::horizontal(),
                button(text("Khôi phục").size(12).color(Color::WHITE))
                    .padding([6, 12])
                    .style(move |_, _| button::Style {
                        background: Some(p.green.into()),
                        border: Border {
                            radius: 6.0.into(),
                            ..Default::default()
                        },
                        text_color: Color::WHITE,
                        ..Default::default()
                    })
                    .on_press(Message::RestorePoint(i)),
                button(text("Xóa").size(12).color(Color::WHITE))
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
                    .on_press(Message::DeleteRescuePoint(i)),
            ]
            .spacing(8)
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
