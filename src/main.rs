mod icon;
mod navigation_bar;
mod style;

use std::sync::Arc;

use iced::{
    Length, Theme, border,
    widget::{column, container, row, text},
};

use crate::navigation_bar::nav_bar;
use crate::style::black_color;

#[derive(Default)]
struct App {
    value: i32,
}

#[derive(Debug, Clone, Copy)]
pub enum Message {
    Increment,
    Decrement,
}

impl App {
    pub fn view(&self) -> iced::Element<'_, Message> {
        row![
            nav_bar(),
            container(column![text("Empty")])
                .center(Length::Fill)
                .height(Length::Fill)
                .padding(10)
                .style(|theme: &Theme| container::Style {
                    background: Some(iced::Background::Color(black_color())),
                    border: iced::Border {
                        color: theme.extended_palette().background.strongest.color,
                        width: 1.0,
                        radius: border::radius(20.0),
                    },
                    ..Default::default()
                })
        ]
        .padding(5)
        .into()
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::Decrement => {
                self.value -= 1;
            }
            Message::Increment => {
                self.value += 1;
            }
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
