use iced::widget::{container, text};
use iced::{Element, Length};

use crate::state::Message;

pub fn view() -> Element<'static, Message> {
    container(text(stringify!(dashboard))).size(24))
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .into()
}
