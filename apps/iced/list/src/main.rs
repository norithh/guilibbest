use iced::widget::canvas::{self, Action, Canvas, Event, Frame, Geometry, Text};
use iced::{
    Color, Element, Length, Point, Rectangle, Renderer, Size, Theme, alignment, keyboard, mouse,
    window,
};
use list::{List, ROW, TOP};

#[derive(Debug, Clone, Copy)]
enum Message {
    Key(char),
    Scroll(f32, f32),
}

struct Screen<'a>(&'a List);

impl canvas::Program<Message> for Screen<'_> {
    type State = ();

    fn update(
        &self,
        _: &mut (),
        event: &Event,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Option<Action<Message>> {
        let message = match event {
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                let down = match *delta {
                    mouse::ScrollDelta::Lines { y, .. } => -y * ROW,
                    mouse::ScrollDelta::Pixels { y, .. } => -y,
                };
                Message::Scroll(down, bounds.height - TOP)
            }
            Event::Keyboard(keyboard::Event::KeyPressed { key, text, .. }) => {
                Message::Key(match key.as_ref() {
                    keyboard::Key::Named(keyboard::key::Named::Backspace) => '\u{8}',
                    keyboard::Key::Named(keyboard::key::Named::Escape) => '\u{1b}',
                    _ => text.as_ref()?.chars().next()?,
                })
            }
            _ => return None,
        };
        Some(Action::publish(message))
    }

    fn draw(
        &self,
        _: &(),
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        frame.fill_rectangle(Point::ORIGIN, bounds.size(), Color::BLACK);
        let text = |content: &str, y| Text {
            content: content.into(),
            position: Point::new(8.0, y),
            color: Color::WHITE,
            size: 16.0.into(),
            align_y: alignment::Vertical::Center,
            ..Text::default()
        };
        frame.fill_text(text(&self.0.query, TOP / 2.0));
        let body = Rectangle::new(
            Point::new(0.0, TOP),
            Size::new(bounds.width, bounds.height - TOP),
        );
        frame.with_clip(body, |frame| {
            for (y, row) in self.0.visible(body.height) {
                frame.fill_text(text(row, y + ROW / 2.0));
            }
        });
        vec![frame.into_geometry()]
    }
}

fn update(list: &mut List, message: Message) {
    match message {
        Message::Key(key) => list.press(key),
        Message::Scroll(down, height) => list.scroll_by(down, height),
    }
}

fn view(list: &List) -> Element<'_, Message> {
    Canvas::new(Screen(list)).width(Length::Fill).height(Length::Fill).into()
}

fn main() -> iced::Result {
    iced::application(List::default, update, view)
        .title("list")
        .window(window::Settings {
            size: Size::new(480.0, 640.0),
            platform_specific: window::settings::PlatformSpecific {
                application_id: "list".into(),
                ..Default::default()
            },
            ..Default::default()
        })
        .run()
}
