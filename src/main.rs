mod icon;

use std::sync::Arc;

use iced::{
    Alignment, Element, Length, Theme, border,
    widget::{Button, Text, button, column, container, row, rule, space, svg, text},
};

#[derive(Default)]
struct App {
    value: i32,
}

#[derive(Debug, Clone, Copy)]
pub enum Message {
    Increment,
    Decrement,
}

fn black_color() -> iced::Color {
    iced::Color::from_rgb(9. / 255., 9. / 255., 9. / 255.)
}

fn grey_color() -> iced::Color {
    iced::theme::palette::deviate(
        iced::Color::from_rgb(28. / 255., 28. / 255., 28. / 255.),
        0.2,
    )
}

fn button_style(theme: &Theme, status: button::Status) -> button::Style {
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

fn highlight_green_text<'a>(string: &'a str) -> Element<'a, Message> {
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
        .into()
}

fn nav_links<'a>() -> Element<'a, Message> {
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
    .into()
}

fn nav_button<'a>(title: &'a str, icon: Text<'a>) -> Button<'a, Message> {
    button(row![icon.size(15), space().width(10), text(title).size(15)].align_y(Alignment::Center))
        .width(Length::Fill)
        .style(button_style)
        .on_press(Message::Increment)
}

fn nav_title<'a>(name: &'a str, email: &'a str) -> Element<'a, Message> {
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
    .into()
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

impl App {
    pub fn view(&self) -> iced::Element<'_, Message> {
        row![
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
            .width(Length::Shrink),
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
