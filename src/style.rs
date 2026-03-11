use iced::{
    Theme, border,
    widget::{Container, button, container, text},
};

use crate::Message;

pub fn black_color() -> iced::Color {
    iced::Color::from_rgb(9. / 255., 9. / 255., 9. / 255.)
}

pub fn grey_color() -> iced::Color {
    iced::theme::palette::deviate(
        iced::Color::from_rgb(28. / 255., 28. / 255., 28. / 255.),
        0.2,
    )
}

pub fn button_style(theme: &Theme, status: button::Status) -> button::Style {
    let base = button::Style {
        background: Some(iced::Background::Color(theme.palette().background)),
        text_color: theme.palette().text,
        ..Default::default()
    };

    let border_base = iced::Border {
        width: 1.0,
        radius: border::radius(5.0),
        ..Default::default()
    };

    match status {
        button::Status::Active => base,
        button::Status::Hovered => button::Style {
            background: Some(iced::Background::Color(
                theme.extended_palette().primary.weak.color,
            )),
            text_color: theme.palette().text,
            border: iced::Border {
                color: theme.extended_palette().primary.weak.color,
                ..border_base
            },
            ..base
        },
        button::Status::Pressed => button::Style {
            background: Some(iced::Background::Color(
                theme.extended_palette().primary.strong.color,
            )),
            text_color: theme.palette().text,
            border: iced::Border {
                color: theme.extended_palette().primary.strong.color,
                ..border_base
            },
            ..base
        },
        button::Status::Disabled => base,
    }
}

pub fn highlight_green_text<'a>(string: &'a str) -> Container<'a, Message> {
    container(text(string).size(12.))
        .padding(3.)
        .style(|_| container::Style {
            // Dark green color
            background: Some(iced::Background::Color(iced::Color::from_rgb(
                26. / 255.,
                37. / 255.,
                27. / 255.,
            ))),
            // Light green color
            text_color: Some(iced::Color::from_rgb(67. / 255., 141. / 255., 67. / 255.)),
            border: iced::Border::default().rounded(5.),
            ..Default::default()
        })
}
