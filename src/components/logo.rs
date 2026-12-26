use iced::mouse;
use iced::widget::canvas::{self, Canvas, Geometry, Path, Stroke};
use iced::{Color, Element, Length, Point, Rectangle, Renderer, Size, Theme};

use crate::state::Message;

pub struct OxidustLogo;

impl<M> canvas::Program<M> for OxidustLogo {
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
        let w = bounds.width;
        let h = bounds.height;
        let center = Point::new(w / 2.0, h / 2.0);

        // Rounded square background (#0078d4)
        let bg = Path::rounded_rectangle(Point::ORIGIN, Size::new(w, h), 7.0.into());
        frame.fill(&bg, Color::from_rgb8(0x00, 0x78, 0xd4));

        let radius = w.min(h) * 0.30;

        // Subtle outer track
        let track = Path::circle(center, radius);
        frame.stroke(
            &track,
            Stroke::default()
                .with_color(Color::from_rgba8(255, 255, 255, 0.25))
                .with_width(2.4),
        );

        // Speedometer arc (#5cc8ff)
        let start_angle = std::f32::consts::FRAC_PI_4 * 3.0; // 135 deg
        let end_angle = std::f32::consts::FRAC_PI_4; // 45 deg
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
                .with_color(Color::from_rgb8(0x5c, 0xc8, 0xff))
                .with_width(2.6)
                .with_line_cap(canvas::LineCap::Round),
        );

        // Needle pointing up-right
        let needle_end = Point::new(center.x + radius * 0.65, center.y - radius * 0.65);
        let needle = Path::line(center, needle_end);
        frame.stroke(
            &needle,
            Stroke::default()
                .with_color(Color::WHITE)
                .with_width(2.2)
                .with_line_cap(canvas::LineCap::Round),
        );

        // Center dot
        let dot = Path::circle(center, 2.2);
        frame.fill(&dot, Color::WHITE);

        vec![frame.into_geometry()]
    }
}

pub fn view<'a>() -> Element<'a, Message> {
    Canvas::new(OxidustLogo)
        .width(Length::Fixed(30.0))
        .height(Length::Fixed(30.0))
        .into()
}
