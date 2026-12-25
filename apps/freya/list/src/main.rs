use freya::prelude::*;
use list::{List, ROW, TOP};

const HEIGHT: f32 = 640.0 - TOP;

fn line(top: f32, height: f32, content: String) -> Rect {
    rect()
        .position(Position::new_absolute().left(8.).top(top))
        .height(Size::px(height))
        .color(Color::WHITE)
        .font_size(16.)
        .main_align(Alignment::Center)
        .child(label().text(content))
}

fn app() -> impl IntoElement {
    let mut list = use_state(List::default);
    let state = list.read();
    rect()
        .expanded()
        .background(Color::BLACK)
        .on_wheel(move |event: Event<WheelEventData>| {
            list.write().scroll_by(-event.delta_y as f32, HEIGHT);
        })
        .on_global_key_down(move |event: Event<KeyboardEventData>| {
            let key = match &event.key {
                Key::Named(NamedKey::Backspace) => Some('\u{8}'),
                Key::Named(NamedKey::Escape) => Some('\u{1b}'),
                Key::Character(text) => text.chars().next(),
                _ => None,
            };
            if let Some(key) = key {
                list.write().press(key);
            }
        })
        .child(line(0., TOP, state.query.clone()))
        .child(
            rect()
                .position(Position::new_absolute().left(0.).top(TOP))
                .width(Size::px(480.))
                .height(Size::px(HEIGHT))
                .overflow(Overflow::Clip)
                .children(state.visible(HEIGHT).enumerate().map(|(i, (y, row))| {
                    line(y, ROW, row.to_string()).key(i)
                })),
        )
}

fn main() {
    launch(LaunchConfig::new().with_window(
        WindowConfig::new(app)
            .with_title("list")
            .with_app_id("list")
            .with_size(480., 640.),
    ))
}
