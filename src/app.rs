//! The application: its state, its messages and what they change.

use iced::widget::{Space, column, container, mouse_area, stack};
use iced::{Element, Length, Subscription, Task, Theme, window};

use crate::actions::{self, Signal};
use crate::model::Model;
use crate::sampler::{self, Event, Scope};
use crate::ui::processes::{self, State as ProcState, dialog};
use crate::ui::theme::{self, Palette};
use crate::ui::titlebar;
use crate::ui::{about, cards};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Performance,
    Processes,
}

pub struct App {
    pub view: View,
    maximized: bool,
    palette: Palette,
    /// Tells the sampler what to read; present once the sampler has said it is ready.
    sampler: Option<std::sync::mpsc::Sender<Scope>>,
    model: Model,
    procs: ProcState,
    /// The text of the error dialog while one is open.
    error: Option<String>,
    /// Whether the About window is open.
    about: bool,
}

#[derive(Debug, Clone)]
pub enum Message {
    Show(View),
    WindowMinimize,
    WindowMaximize,
    WindowClose,
    WindowDrag,
    WindowResize(window::Direction),
    Resized,
    Maximized(bool),
    Sampler(Event),
    Processes(processes::Msg),
    /// End or Kill the selected process.
    Act(Signal),
    DismissError,
    /// F1: opens the About window, or closes it when it is open.
    ToggleAbout,
    AboutClose,
}

pub fn ui_font() -> iced::Font {
    theme::UI_FONT
}

impl App {
    pub fn new() -> App {
        App {
            view: View::Performance,
            maximized: false,
            palette: Palette::dark(),
            sampler: None,
            model: Model::new(),
            procs: ProcState::default(),
            error: None,
            about: false,
        }
    }

    pub fn title(&self) -> String {
        "michi-top".into()
    }

    pub fn theme(&self) -> Theme {
        let p = &self.palette;
        Theme::custom(
            "Michi Carbonfox",
            iced::theme::Palette {
                background: p.background,
                text: p.text,
                primary: p.accent,
                success: p.success,
                warning: p.warning,
                danger: p.danger,
            },
        )
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Show(view) => {
                self.view = view;
                self.request_scope();
            }
            Message::WindowMinimize => return window::oldest().and_then(|id| window::minimize(id, true)),
            Message::WindowMaximize => return window::oldest().and_then(window::toggle_maximize),
            Message::WindowClose => return window::oldest().and_then(window::close),
            Message::WindowDrag => return window::oldest().and_then(window::drag),
            Message::WindowResize(direction) => {
                return window::oldest().and_then(move |id| window::drag_resize(id, direction));
            }
            Message::Resized => return window::oldest().and_then(window::is_maximized).map(Message::Maximized),
            Message::Maximized(maximized) => self.maximized = maximized,
            Message::Sampler(Event::Ready(scope)) => {
                self.sampler = Some(scope);
                self.request_scope();
            }
            Message::Sampler(Event::Sample(sample)) => {
                self.model.apply(sample);
                self.procs.refresh(&self.model.procs);
            }
            Message::Act(signal) => {
                if let Some(key) = self.procs.selected {
                    let owner = self
                        .procs
                        .owner
                        .as_ref()
                        .map(|(_, name)| name.as_str())
                        .unwrap_or_default();
                    // a signal that went out shows nothing: the row disappears or the state changes. Only a refusal speaks.
                    if let Err(e) = actions::send(signal, key, owner) {
                        self.error = Some(actions::message(&e));
                    }
                }
            }
            Message::DismissError => self.error = None,
            Message::ToggleAbout => self.about = !self.about,
            Message::AboutClose => self.about = false,
            Message::Processes(msg) => {
                self.procs.update(msg);
                self.procs.refresh(&self.model.procs);
            }
        }
        Task::none()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        // Esc closes the error dialog; only listened to while one is open
        let esc = if self.error.is_some() {
            iced::keyboard::listen().filter_map(|e| match e {
                iced::keyboard::Event::KeyPressed {
                    key: iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),
                    ..
                } => Some(Message::DismissError),
                _ => None,
            })
        } else {
            Subscription::none()
        };
        // F1 opens or closes About from anywhere; Esc closes it, and is only listened to while it is open
        let about_keys = iced::keyboard::listen().filter_map(|e| match e {
            iced::keyboard::Event::KeyPressed {
                key: iced::keyboard::Key::Named(iced::keyboard::key::Named::F1),
                ..
            } => Some(Message::ToggleAbout),
            _ => None,
        });
        let about_esc = if self.about {
            iced::keyboard::listen().filter_map(|e| match e {
                iced::keyboard::Event::KeyPressed {
                    key: iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),
                    ..
                } => Some(Message::AboutClose),
                _ => None,
            })
        } else {
            Subscription::none()
        };
        Subscription::batch([
            esc,
            about_keys,
            about_esc,
            window::resize_events().map(|_| Message::Resized),
            sampler::subscription().map(Message::Sampler),
        ])
    }

    /// Tell the sampler what the open view needs: processes are read only while their view is open, since walking
    /// `/proc/<pid>/` costs far more than the other sources. A sampler that is not ready or has stopped is ignored.
    fn request_scope(&self) {
        let scope = match self.view {
            View::Performance => Scope::Overview,
            View::Processes => Scope::WithProcesses,
        };
        if let Some(sampler) = &self.sampler {
            let _ = sampler.send(scope);
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let p = self.palette;
        let content: Element<'_, Message> = match self.view {
            View::Performance => cards::view(&self.model, &p),
            View::Processes => processes::view(&self.procs, &self.model.procs, &p),
        };
        let body = container(content)
            .center(Length::Fill)
            .style(move |_| container::Style {
                background: Some(p.background.into()),
                ..container::Style::default()
            });
        let content = column![titlebar::view(self.view, self.maximized, &p), body];
        let mut layers = stack![content, resize_handles()];
        if let Some(message) = &self.error {
            layers = layers.push(dialog::view(message, &p));
        }
        if self.about {
            layers = layers.push(about::view(&p));
        }
        layers.into()
    }
}

/// Thin strips along the window edges that start a resize, since the window has no decorations.
fn resize_handles<'a>() -> Element<'a, Message> {
    use window::Direction::*;
    let edge = 4.0;
    let strip = |d, w: Length, h: Length| {
        mouse_area(container(Space::new()).width(w).height(h))
            .on_press(Message::WindowResize(d))
            .interaction(match d {
                North | South => iced::mouse::Interaction::ResizingVertically,
                East | West => iced::mouse::Interaction::ResizingHorizontally,
                _ => iced::mouse::Interaction::Crosshair,
            })
    };
    let fill = Length::Fill;
    let e = Length::Fixed(edge);
    let top = iced::widget::row![strip(NorthWest, e, e), strip(North, fill, e), strip(NorthEast, e, e)];
    let bottom = iced::widget::row![strip(SouthWest, e, e), strip(South, fill, e), strip(SouthEast, e, e)];
    let middle = iced::widget::row![strip(West, e, fill), Space::new().width(fill), strip(East, e, fill)];
    column![top, middle.height(fill), bottom].into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sampler::read_sample;

    #[test]
    fn show_switches_view() {
        let mut app = App::new();
        assert_eq!(app.view, View::Performance);
        let _ = app.update(Message::Show(View::Processes));
        assert_eq!(app.view, View::Processes);
    }

    #[test]
    fn ending_a_process_that_is_gone_opens_the_error_dialog_and_dismissing_closes_it() {
        let mut app = App::new();
        // a pid no process can have: the action must refuse, and say why
        app.procs.selected = Some((u32::MAX, 1));
        let _ = app.update(Message::Act(Signal::Term));
        assert_eq!(app.error.as_deref(), Some("The process already ended"));
        let _ = app.update(Message::DismissError);
        assert!(app.error.is_none());
    }

    #[test]
    fn f1_toggles_about_and_its_close_closes_it() {
        let mut app = App::new();
        assert!(!app.about);
        let _ = app.update(Message::ToggleAbout);
        assert!(app.about);
        let _ = app.update(Message::ToggleAbout);
        assert!(!app.about);
        let _ = app.update(Message::ToggleAbout);
        let _ = app.update(Message::AboutClose);
        assert!(!app.about);
    }

    #[test]
    fn acting_with_nothing_selected_does_nothing() {
        let mut app = App::new();
        let _ = app.update(Message::Act(Signal::Kill));
        assert!(app.error.is_none());
    }

    #[test]
    fn opening_processes_requests_the_with_processes_scope_and_leaving_requests_overview() {
        let mut app = App::new();
        let (tx, rx) = std::sync::mpsc::channel();
        app.sampler = Some(tx);
        let _ = app.update(Message::Show(View::Processes));
        assert_eq!(rx.try_recv(), Ok(Scope::WithProcesses));
        let _ = app.update(Message::Show(View::Performance));
        assert_eq!(rx.try_recv(), Ok(Scope::Overview));
    }

    #[test]
    fn switching_before_the_sampler_is_ready_still_gets_the_right_scope_once_it_is() {
        let mut app = App::new();
        let _ = app.update(Message::Show(View::Processes));
        let (tx, rx) = std::sync::mpsc::channel();
        let _ = app.update(Message::Sampler(Event::Ready(tx)));
        assert_eq!(rx.try_recv(), Ok(Scope::WithProcesses));
    }

    #[test]
    fn a_stopped_sampler_does_not_break_switching() {
        let mut app = App::new();
        let (tx, rx) = std::sync::mpsc::channel();
        drop(rx);
        app.sampler = Some(tx);
        let _ = app.update(Message::Show(View::Processes));
        assert_eq!(app.view, View::Processes);
    }

    #[test]
    fn sampler_events_are_kept() {
        let mut app = App::new();
        let (tx, _rx) = std::sync::mpsc::channel();
        let _ = app.update(Message::Sampler(Event::Ready(tx)));
        assert!(app.sampler.is_some() && app.model.mem.is_none());
        let _ = app.update(Message::Sampler(Event::Sample(read_sample(Scope::Overview))));
        assert!(app.model.mem.is_some());
    }
}
