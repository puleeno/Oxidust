use iced::mouse;
use iced::widget::canvas::{self, Canvas, Geometry, Path, Stroke};
use iced::{Color, Element, Length, Point, Rectangle, Renderer, Theme};

use crate::state::Message;
use crate::theme::Palette;

pub struct HealthGauge {
    pub score: u32,
    pub palette: Palette,
}

impl<M> canvas::Program<M> for HealthGauge {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let center = Point::new(bounds.width / 2.0, bounds.height / 2.0);
        let radius = (bounds.width.min(bounds.height) / 2.0) - 10.0;

        let track = Path::circle(center, radius);
        frame.stroke(
            &track,
            Stroke::default()
                .with_color(self.palette.border)
                .with_width(10.0),
        );

        let ratio = (self.score as f32 / 100.0).clamp(0.0, 1.0);
        let color = if self.score >= 80 {
            self.palette.green
        } else if self.score >= 55 {
            self.palette.amber
        } else {
            self.palette.red
        };

        if ratio > 0.0 {
            let start_angle = -std::f32::consts::FRAC_PI_2;
            let end_angle = start_angle + ratio * std::f32::consts::TAU;
            let arc = Path::new(|b| {
                b.arc(canvas::path::Arc {
                    center,
                    radius,
                    start_angle: iced::Radians(start_angle),
                    end_angle: iced::Radians(end_angle),
                });
            });
            frame.stroke(
                &arc,
                Stroke::default()
                    .with_color(color)
                    .with_width(10.0)
                    .with_line_cap(canvas::LineCap::Round),
            );
        }

        frame.fill_text(canvas::Text {
            content: format!("{}", self.score),
            position: Point::new(center.x, center.y - 6.0),
            color: self.palette.text,
            size: 32.0.into(),
            align_x: iced::alignment::Horizontal::Center.into(),
            align_y: iced::alignment::Vertical::Center.into(),
            ..Default::default()
        });

        frame.fill_text(canvas::Text {
            content: "/ 100".to_string(),
            position: Point::new(center.x, center.y + 18.0),
            color: self.palette.text_muted,
            size: 12.0.into(),
            align_x: iced::alignment::Horizontal::Center.into(),
            align_y: iced::alignment::Vertical::Center.into(),
            ..Default::default()
        });

        vec![frame.into_geometry()]
    }
}

pub fn view<'a>(score: u32, palette: Palette) -> Element<'a, Message> {
    Canvas::new(HealthGauge { score, palette })
        .width(Length::Fixed(136.0))
        .height(Length::Fixed(136.0))
        .into()
}
