use iced::Element;
use iced::widget::text;

#[derive(Default)]
struct State;

#[derive(Debug, Clone)]
enum Message {}

fn update(_: &mut State, message: Message) {
    match message {}
}

fn view(_: &State) -> Element<'_, Message> {
    text("michi-top").into()
}

fn main() -> iced::Result {
    iced::run(update, view)
}
