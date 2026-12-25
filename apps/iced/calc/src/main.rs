use calc::{Calc, KEYS};
use iced::widget::canvas::{self, Action, Canvas, Event, Frame, Geometry, Text};
use iced::widget::text::Alignment;
use iced::{
    Color, Element, Length, Point, Rectangle, Renderer, Size, Theme, alignment, keyboard, mouse,
    window,
};

struct Screen<'a>(&'a Calc);

fn cell(i: usize, size: Size) -> Rectangle {
    let (w, h) = (size.width / 4.0, (size.height - 80.0) / 4.0);
    Rectangle::new(
        Point::new((i % 4) as f32 * w + 1.0, 80.0 + (i / 4) as f32 * h + 1.0),
        Size::new(w - 2.0, h - 2.0),
    )
}

impl canvas::Program<char> for Screen<'_> {
    type State = ();

    fn update(
        &self,
        _: &mut (),
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<Action<char>> {
        let key = match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let at = cursor.position_in(bounds)?;
                KEYS[(0..16).find(|&i| cell(i, bounds.size()).contains(at))?]
            }
            Event::Keyboard(keyboard::Event::KeyPressed { key, text, .. }) => match key.as_ref() {
                keyboard::Key::Named(keyboard::key::Named::Enter) => '=',
                keyboard::Key::Named(keyboard::key::Named::Escape) => 'C',
                _ => text.as_ref()?.chars().next()?,
            },
            _ => return None,
        };
        Some(Action::publish(key))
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
        let text = |content: String, position, align_x| Text {
            content,
            position,
            color: Color::WHITE,
            size: 32.0.into(),
            align_x,
            align_y: alignment::Vertical::Center,
            ..Text::default()
        };
        let at = Point::new(bounds.width - 12.0, 40.0);
        frame.fill_text(text(self.0.display(), at, Alignment::Right));
        for (i, key) in KEYS.iter().enumerate() {
            let rect = cell(i, bounds.size());
            frame.fill_rectangle(rect.position(), rect.size(), Color::from_rgb8(32, 32, 32));
            frame.fill_text(text(key.to_string(), rect.center(), Alignment::Center));
        }
        vec![frame.into_geometry()]
    }
}

fn view(calc: &Calc) -> Element<'_, char> {
    Canvas::new(Screen(calc)).width(Length::Fill).height(Length::Fill).into()
}

fn main() -> iced::Result {
    iced::application(Calc::default, |calc: &mut Calc, key| calc.press(key), view)
        .title("calc")
        .window(window::Settings {
            size: Size::new(320.0, 480.0),
            platform_specific: window::settings::PlatformSpecific {
                application_id: "calc".into(),
                ..Default::default()
            },
            ..Default::default()
        })
        .run()
}
