use calc::{Calc, KEYS};
use freya::prelude::*;

fn at(left: f32, top: f32, width: f32, height: f32) -> Rect {
    rect()
        .position(Position::new_absolute().left(left).top(top))
        .width(Size::px(width))
        .height(Size::px(height))
        .color(Color::WHITE)
        .font_size(32.)
        .main_align(Alignment::Center)
}

fn app() -> impl IntoElement {
    let mut calc = use_state(Calc::default);
    let display = calc.read().display();
    rect()
        .expanded()
        .background(Color::BLACK)
        .on_global_key_down(move |event: Event<KeyboardEventData>| {
            let key = match &event.key {
                Key::Named(NamedKey::Enter) => Some('='),
                Key::Named(NamedKey::Escape) => Some('C'),
                Key::Character(text) => text.chars().next(),
                _ => None,
            };
            if let Some(key) = key {
                calc.write().press(key);
            }
        })
        .child(at(0., 0., 308., 80.).cross_align(Alignment::End).child(label().text(display)))
        .children(KEYS.iter().enumerate().map(|(i, &key)| {
            at((i % 4) as f32 * 80. + 1., 81. + (i / 4) as f32 * 100., 78., 98.)
                .key(i)
                .background(Color::from_rgb(32, 32, 32))
                .cross_align(Alignment::Center)
                .on_mouse_down(move |_| calc.write().press(key))
                .child(label().text(key.to_string()))
        }))
}

fn main() {
    launch(LaunchConfig::new().with_window(
        WindowConfig::new(app)
            .with_title("calc")
            .with_app_id("calc")
            .with_size(320., 480.),
    ))
}
