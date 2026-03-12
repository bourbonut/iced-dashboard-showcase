use iced::{
    Alignment, Theme,
    widget::{canvas, text},
};

pub struct BarRow {
    pub content: String,
    pub width_percentage: f32,
    pub color_percentage: f32,
}

impl<Message> canvas::Program<Message> for BarRow {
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

        let rect = canvas::Path::rounded_rectangle(
            iced::Point::new(0., 0.),
            iced::Size::new(self.width_percentage * width, height),
            iced::border::radius(5.),
        );
        frame.fill(
            &rect,
            canvas::Fill {
                style: canvas::Style::Solid(iced::Color::from_rgba(
                    86. / 255.,
                    66. / 255.,
                    241. / 255.,
                    self.color_percentage,
                )),
                rule: canvas::fill::Rule::NonZero,
            },
        );

        let text = canvas::Text {
            content: self.content.to_string(),
            position: iced::Point::new(10., height * 0.5),
            max_width: 200.,
            color: iced::Color::WHITE,
            size: (15.).into(),
            line_height: text::LineHeight::default(),
            font: iced::Font::default(),
            align_y: Alignment::Center.into(),
            ..Default::default()
        };
        frame.fill_text(text);

        vec![frame.into_geometry()]
    }
}
