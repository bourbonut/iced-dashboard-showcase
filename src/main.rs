mod bar_chart;
mod home_layout;
mod icon;
mod line_chart;
mod navigation_bar;
mod style;

use std::sync::Arc;

use iced::{Theme, widget::row};

use crate::home_layout::home_layout;
use crate::navigation_bar::nav_bar;

#[derive(Default)]
struct App {
    search_content: String,
}

#[derive(Debug, Clone)]
pub enum Message {
    SearchContentChanged(String),
    Empty,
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
