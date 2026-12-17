mod actions;
mod app;
mod model;
mod sampler;
mod source;
mod ui;

use iced::{Size, window};

fn main() -> iced::Result {
    iced::application(app::App::new, app::App::update, app::App::view)
        .title(app::App::title)
        .theme(app::App::theme)
        .subscription(app::App::subscription)
        .default_font(app::ui_font())
        .window(window::Settings {
            size: Size::new(ui::cards::MIN_WINDOW.0, ui::cards::MIN_WINDOW.1),
            min_size: Some(Size::new(ui::cards::MIN_WINDOW.0, ui::cards::MIN_WINDOW.1)),
            position: window::Position::Centered,
            // No compositor decorations: the window draws its own title bar, which also drags it.
            decorations: false,
            platform_specific: window::settings::PlatformSpecific {
                application_id: "io.github.michilinux.MichiTop".into(),
                ..Default::default()
            },
            ..Default::default()
        })
        .run()
}
