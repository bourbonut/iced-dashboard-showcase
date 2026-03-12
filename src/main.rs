mod icon;
mod navigation_bar;
mod style;

use std::sync::Arc;

use iced::{
    Alignment, Length, Theme, border,
    widget::{
        Column, Container, Row, button, canvas, column, container, image, row, rule, scrollable,
        space, text, text_input,
    },
};

use crate::style::{black_color, rounded_dark_container, scrollable_style};
use crate::{navigation_bar::nav_bar, style::grey_color};

#[derive(Default)]
struct App {
    search_content: String,
}

#[derive(Debug, Clone)]
pub enum Message {
    SearchContentChanged(String),
    Empty,
}

const TABLE_ROWS: [[&str; 5]; 6] = [
    [
        "assets/icon1.png",
        "Linkd.sh/jFUEsqw",
        "7m",
        "IG conversion funnel #2",
        "28 clicks",
    ],
    [
        "assets/icon1.png",
        "Linkd.sh/iHMLuew",
        "10d",
        "Pinterest blog post links",
        "47 clicks",
    ],
    [
        "assets/icon2.png",
        "Linkd.sh/ndKElMe",
        "10d",
        "Pinterest blog post links",
        "23 clicks",
    ],
    [
        "assets/icon2.png",
        "Linkd.sh/aZBSkiu",
        "10d",
        "Pinterest blog post links",
        "60 clicks",
    ],
    [
        "assets/icon1.png",
        "Linkd.sh/uVDeFim",
        "10d",
        "Pinterest blog post links",
        "16 clicks",
    ],
    [
        "assets/icon2.png",
        "Linkd.sh/iwFLKmw",
        "10d",
        "Pinterest blog post links",
        "32 clicks",
    ],
];

fn home_header<'a>() -> Row<'a, Message> {
    row![
        space().width(20.),
        text("Links").size(20.),
        icon::chevrons().size(20.),
        space().width(Length::Fill),
        button(row![icon::link(), text("Create Link")].spacing(5.)),
        space().width(20.),
    ]
    .align_y(Alignment::Center)
}

fn table_row<'a>(
    icon_filename: &'a str,
    link_url: &'a str,
    time: &'a str,
    middle_text: &'a str,
    clicks: &'a str,
) -> Row<'a, Message> {
    row![
        image(icon_filename)
            .width(40.)
            .height(40.)
            .border_radius(200.),
        space().width(10.),
        column![
            row![text(link_url), space().width(5.), icon::copy()],
            row![
                icon::corner_arrow(),
                text("mywebsite.com/blogposts").size(12.),
                space().width(3.),
                text(time).size(12.)
            ]
            .align_y(Alignment::Center),
        ],
        space().width(Length::Fill),
        text(middle_text).size(12.).color(grey_color()),
        space().width(Length::Fill),
        container(
            row![text(clicks), icon::click()]
                .spacing(2.5)
                .align_y(Alignment::Center)
        )
        .padding(7.5)
        .style(rounded_dark_container)
    ]
    .align_y(Alignment::Center)
}

fn table<'a>() -> Container<'a, Message> {
    // Duplicate TABLE_ROWS
    let rows = [TABLE_ROWS, TABLE_ROWS].concat();
    let column_element: Column<_> = rows
        .into_iter()
        .flat_map(|row| {
            let [img_file, link, time, middle, clicks] = row;
            vec![
                table_row(img_file, link, time, middle, clicks).into(),
                space().height(15.).into(),
                rule::horizontal(1.).into(),
                space().height(15.).into(),
            ]
        })
        .take((TABLE_ROWS.len() * 2) * 4 - 3)
        .collect();
    container(
        scrollable(column_element)
            .spacing(5.)
            .style(scrollable_style),
    )
    .padding(20.)
    .style(|_| container::Style {
        border: iced::Border {
            width: 1.0,
            radius: (20.).into(),
            color: grey_color(),
        },
        ..Default::default()
    })
    .height(Length::FillPortion(1))
}

fn table_buttons<'a>(search_content: &String) -> Row<'a, Message> {
    row![
        space().width(20.0),
        button(row![icon::sliders(), text("Display")].spacing(5.)),
        button(row![icon::settings(), text("Settings")].spacing(5.)),
        space().width(Length::Fill),
        row![
            icon::search(),
            text_input("Search links", search_content).on_input(Message::SearchContentChanged)
        ]
        .spacing(5.)
        .width(200.)
        .align_y(Alignment::Center),
        space().width(20.0),
    ]
    .spacing(5.)
}

// const WEEK_DATA: [u32; 7] = [29, 25, 30, 18, 22, 12, 25];
const WEEK_DATA: [u32; 7] = [29, 25, 30, 18, 22, 12, 25];

struct LineChart {
    points: [u32; 7],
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

fn draw_line_chart<'a>() -> iced::Element<'a, Message> {
    canvas(LineChart { points: WEEK_DATA })
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn home_line_chart<'a>() -> Container<'a, Message> {
    container(column![
        space().height(15.),
        row![
            space().width(15.),
            text("Total clicks:"),
            text(WEEK_DATA.iter().sum::<u32>().to_string())
                .size(18)
                .font(iced::Font {
                    weight: iced::font::Weight::Bold,
                    ..Default::default()
                }),
            space().width(Length::Fill),
            container(row![
                button(text("1d").size(12)),
                button(text("1w").size(12)),
                button(text("1m").size(12)),
                button(text("6m").size(12)),
                button(text("1y").size(12)),
            ]),
            space().width(15.),
        ]
        .spacing(5.)
        .align_y(Alignment::Center),
        space().height(10.),
        rule::horizontal(1),
        draw_line_chart(),
    ])
    .style(|_| container::Style {
        border: iced::Border {
            width: 1.0,
            radius: (20.).into(),
            color: grey_color(),
        },
        ..Default::default()
    })
    .width(Length::Fill)
    .height(Length::FillPortion(1))
}

fn home_layout<'a>(search_content: &String) -> Container<'a, Message> {
    container(column![
        space().height(15.),
        home_header(),
        space().height(Length::Fixed(10.)),
        rule::horizontal(1),
        space().height(Length::Fixed(20.)),
        table_buttons(search_content),
        space().height(Length::Fixed(20.)),
        row![space().width(20.0), table(), space().width(20.0),],
        space().height(Length::Fixed(20.)),
        row![
            space().width(20.0),
            row![
                home_line_chart(),
                container("")
                    .style(|_| {
                        container::Style {
                            border: iced::Border {
                                width: 1.0,
                                radius: (20.).into(),
                                color: grey_color(),
                            },
                            ..Default::default()
                        }
                    })
                    .width(Length::Fill)
                    .height(Length::FillPortion(1)),
            ]
            .spacing(20.),
            space().width(20.0),
        ],
        space().height(Length::Fixed(15.)),
    ])
    .width(Length::Fill)
    .height(Length::Fill)
    .style(|theme: &Theme| container::Style {
        background: Some(iced::Background::Color(black_color())),
        border: iced::Border {
            color: theme.extended_palette().background.strongest.color,
            width: 1.0,
            radius: border::radius(20.0),
        },
        ..Default::default()
    })
}

impl App {
    pub fn view(&self) -> iced::Element<'_, Message> {
        row![nav_bar(), home_layout(&self.search_content)]
            .padding(5)
            .into()
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::SearchContentChanged(content) => {
                self.search_content = content;
            }
            _ => (),
        }
    }
}

fn theme_fn(_app: &App) -> Option<Theme> {
    Some(Theme::Custom(Arc::new(iced::theme::Custom::new(
        "CustomTheme".to_string(),
        iced::theme::Palette {
            background: iced::Color::from_rgb(16. / 255., 16. / 255., 16. / 255.),
            text: iced::Color::from_rgb(239. / 255., 239. / 255., 239. / 255.),
            primary: iced::Color::from_rgb(28. / 255., 28. / 255., 28. / 255.),
            success: iced::Color::from_rgb(0., 1., 0.),
            warning: iced::Color::from_rgb(1., 0.5, 0.),
            danger: iced::Color::from_rgb(1., 0., 0.),
        },
    ))))
}

fn main() -> iced::Result {
    iced::application(App::default, App::update, App::view)
        .font(icon::FONT)
        .theme(theme_fn)
        .run()
}
