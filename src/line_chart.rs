use iced::{
    Alignment, Theme,
    widget::{canvas, text},
};

use crate::style::grey_color;

pub struct LineChart {
    pub points: [u32; 7],
}

// Then, we implement the `Program` trait
impl<Message> canvas::Program<Message> for LineChart {
    // No internal state
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &iced::Renderer,
        _theme: &Theme,
        bounds: iced::Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let width = frame.size().width;
        let height = frame.size().height;
        let points_count = self.points.len() as f32;

        let margin = 30.;

        let max = self
            .points
            .iter()
            .copied()
            .map(|x| x as f32)
            .fold(f32::NEG_INFINITY, f32::max);
        let cropped_max = (max * 1.05 / 10.).floor(); // add 5%
        let max_y = (cropped_max + 1.) * 10.;

        let xticks = points_count as usize;
        let yticks = cropped_max as usize;

        let letters = ["M", "T", "W", "T", "F", "S", "S"];

        for xtick in 0..xticks {
            let x = (xtick + 1) as f32 / (xticks + 1) as f32 * (width - 2. * margin) + margin;
            let line = canvas::Path::line(
                iced::Point::new(x, margin),
                iced::Point::new(x, height - margin),
            );
            frame.stroke(&line, canvas::Stroke::default().with_color(grey_color()));

            let text = canvas::Text {
                content: String::from(letters[xtick]),
                position: iced::Point::new(x, height - margin),
                max_width: 2.,
                color: grey_color(),
                size: (15.).into(),
                line_height: text::LineHeight::default(),
                font: iced::Font::default(),
                align_x: Alignment::Center.into(),
                ..Default::default()
            };
            frame.fill_text(text);
        }

        for ytick in 0..yticks {
            let y = (ytick + 1) as f32 / (yticks + 1) as f32 * (height - 2. * margin) + margin;
            let line = canvas::Path::line(
                iced::Point::new(margin, y),
                iced::Point::new(width - margin, y),
            );
            frame.stroke(&line, canvas::Stroke::default().with_color(grey_color()));

            let text = canvas::Text {
                content: String::from(((ytick + 1) * 10).to_string()),
                position: iced::Point::new(margin - 20., height - y),
                max_width: 20.,
                color: grey_color(),
                size: (15.).into(),
                line_height: text::LineHeight::default(),
                font: iced::Font::default(),
                align_y: Alignment::Center.into(),
                ..Default::default()
            };
            frame.fill_text(text);
        }

        let line = canvas::Path::new(|builder| {
            let x = margin;
            let y = (1.0 - self.points[0] as f32 / max_y) * (height - 2. * margin) + margin;
            let point = iced::Point::new(x, y);
            builder.line_to(point);

            for i in 1..self.points.len() {
                let x = i as f32 / (points_count - 1.0) * (width - 2. * margin) + margin;
                let y = (1.0 - self.points[i] as f32 / max_y) * (height - 2. * margin) + margin;
                let point = iced::Point::new(x, y);
                builder.line_to(point);
            }
        });

        frame.stroke(
            &line,
            canvas::Stroke::default()
                .with_color(iced::Color::from_rgb(86. / 255., 66. / 255., 241. / 255.))
                .with_width(3.),
        );

        let area = canvas::Path::new(|builder| {
            let x = margin;
            let y = (1.0 - self.points[0] as f32 / max_y) * (height - 2. * margin) + margin;
            let point = iced::Point::new(x, y);
            builder.line_to(point);

            for i in 1..self.points.len() {
                let x = i as f32 / (points_count - 1.0) * (width - 2. * margin) + margin;
                let y = (1.0 - self.points[i] as f32 / max_y) * (height - 2. * margin) + margin;
                let point = iced::Point::new(x, y);
                builder.line_to(point);
            }

            // Closes the polygon
            let x = (self.points.len() - 1) as f32 / (points_count - 1.0) * (width - 2. * margin)
                + margin;
            let y = height - margin;
            let point = iced::Point::new(x, y);
            builder.line_to(point);
            let x = margin;
            let y = height - margin;
            let point = iced::Point::new(x, y);
            builder.line_to(point);
            builder.close();
        });

        frame.fill(
            &area,
            canvas::Fill {
                style: canvas::Style::Gradient(canvas::Gradient::Linear(
                    canvas::gradient::Linear::new(
                        iced::Point::new(margin, margin),
                        iced::Point::new(margin, height - margin),
                    )
                    .add_stop(
                        0.0,
                        iced::Color::from_rgba(86. / 255., 66. / 255., 241. / 255., 1.0),
                    )
                    .add_stop(
                        1.0,
                        iced::Color::from_rgba(86. / 255., 66. / 255., 241. / 255., 0.0),
                    ),
                )),
                rule: canvas::fill::Rule::NonZero,
            },
        );

        vec![frame.into_geometry()]
    }
}
