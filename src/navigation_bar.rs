use iced::{
    Alignment, Element, Length, Theme,
    widget::{
        Button, Column, Container, Text, button, column, container, row, rule, space, svg, text,
    },
};

use crate::Message;
use crate::icon;
use crate::style::{black_color, button_style, grey_color, highlight_green_text};
use iced;

fn nav_links<'a>() -> Container<'a, Message> {
    container(
        row![
            text("Link Integrations"),
            space().width(Length::Fixed(50.)),
            container(row![
                svg::Svg::from_path("assets/google-drive-svgrepo-com.svg")
                    .width(20.)
                    .height(20.),
                svg::Svg::from_path("assets/dropbox-svgrepo-com.svg")
                    .width(20.)
                    .height(20.)
            ])
            .padding(2.5)
            .style(|theme: &Theme| container::Style {
                background: Some(iced::Background::Color(theme.palette().primary)),
                border: iced::Border::default().rounded(5.),
                ..Default::default()
            })
        ]
        .align_y(Alignment::Center),
    )
    .center_x(Length::Fill)
}

fn nav_button<'a>(title: &'a str, icon: Text<'a>) -> Button<'a, Message> {
    button(row![icon.size(15), space().width(10), text(title).size(15)].align_y(Alignment::Center))
        .width(Length::Fill)
        .style(button_style)
        .on_press(Message::Increment)
}

fn nav_title<'a>(name: &'a str, email: &'a str) -> Container<'a, Message> {
    container(
        row![
            container(text("#").size(20))
                .width(Length::Fixed(30.))
                .align_x(Alignment::Center)
                .padding(5)
                .style(|theme: &Theme| container::Style {
                    background: Some(iced::Background::Color(theme.palette().primary)),
                    border: iced::Border::default().rounded(5.0),
                    ..Default::default()
                }),
            column![
                text(name).size(18),
                text(email).size(10).color(grey_color())
            ],
        ]
        .spacing(5)
        .align_y(Alignment::Center),
    )
    .center_x(Length::Fill)
}

fn nav_banner<'a>() -> Element<'a, Message> {
    container(row![
        column![
            highlight_green_text("New"),
            text("Partners affiliate program"),
            text("Run your own affiliate program with zero overhead")
                .size(12.)
                .color(grey_color()),
            container(
                row![text("Try it out").size(12.), icon::move_up_right().size(12)].spacing(5.)
            )
            .padding(5.)
            .style(|theme| container::Style {
                background: Some(iced::Background::Color(black_color())),
                border: iced::Border {
                    width: 1.,
                    radius: (5.).into(),
                    color: theme.palette().primary,
                },
                ..Default::default()
            }),
        ]
        .spacing(5.)
        .max_width(200.0),
        icon::cross(),
    ])
    .padding(15.)
    .style(|theme| container::Style {
        background: Some(iced::Background::Color(theme.palette().background)),
        border: iced::Border {
            width: 1.,
            radius: (20.).into(),
            color: theme.palette().primary,
        },
        ..Default::default()
    })
    .into()
}

pub fn nav_bar<'a>() -> Column<'a, Message> {
    column![
        nav_title("Kangaroo Inc.", "admin@kangaroo.com"),
        space().height(Length::Fixed(20.)),
        nav_links(),
        space().height(Length::Fixed(5.)),
        rule::horizontal(1),
        space().height(Length::Fixed(5.)),
        nav_button("Home", icon::house()),
        nav_button("Analytics", icon::chart()),
        nav_button("Customers", icon::users()),
        nav_button("Email Marketing", icon::send()),
        nav_button("Contact Data", icon::database()),
        nav_button("Demographics", icon::globe()),
        space().height(Length::Fixed(5.)),
        rule::horizontal(1),
        space().height(Length::Fixed(5.)),
        nav_button("Partners", icon::briefcase()),
        nav_button("Payouts", icon::wallet()),
        space().height(Length::Fill),
        nav_banner(),
        nav_button("Settings", icon::settings()),
        nav_button("Help Center", icon::headset()),
    ]
    .padding(10)
    .spacing(5)
    .width(Length::Shrink)
}
