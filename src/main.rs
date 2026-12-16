#[allow(dead_code)] // wired in by this task's later commits
mod actions;
mod app;
#[allow(dead_code)] // wired in by the later tasks; the last one removes this
mod model;
#[allow(dead_code)] // wired in by the later tasks; the last one removes this
mod sampler;
#[allow(dead_code)] // wired in by the later tasks; the last one removes this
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
            size: Size::new(960.0, 640.0),
            min_size: Some(Size::new(640.0, 420.0)),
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
