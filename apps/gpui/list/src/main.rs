use gpui::*;
use list::{List, ROW, TOP};

struct App(List);

fn text(content: &str, at: Point<Pixels>, window: &mut Window, cx: &mut gpui::App) {
    let run = TextRun {
        len: content.len(),
        font: window.text_style().font(),
        color: white(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let content = SharedString::from(content.to_string());
    let line = window.text_system().shape_line(content, px(16.), &[run], None);
    let origin = point(at.x, at.y - px(10.));
    line.paint(origin, px(20.), TextAlign::Left, None, window, cx).ok();
}

impl Render for App {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        canvas(
            |_, _, _| (),
            move |area, _, window, cx| {
                window.paint_quad(fill(area, black()));
                let body = Bounds::new(
                    area.origin + point(px(0.), px(TOP)),
                    size(area.size.width, area.size.height - px(TOP)),
                );
                let height = f32::from(body.size.height);
                let list = &entity.read(cx).0;
                let query = list.query.clone();
                let rows: Vec<(f32, String)> = list
                    .visible(height)
                    .map(|(y, row)| (y, row.to_string()))
                    .collect();
                text(&query, area.origin + point(px(8.), px(TOP / 2.)), window, cx);
                window.with_content_mask(Some(ContentMask { bounds: body }), |window| {
                    for (y, row) in rows {
                        text(&row, body.origin + point(px(8.), px(y + ROW / 2.)), window, cx);
                    }
                });
                window.on_mouse_event(move |event: &ScrollEvent, phase, _, cx| {
                    if phase != DispatchPhase::Bubble {
                        return;
                    }
                    let down = -f32::from(event.delta.pixel_delta(px(ROW)).y);
                    entity.update(cx, |app, cx| {
                        app.0.scroll_by(down, height);
                        cx.notify();
                    });
                });
            },
        )
        .size_full()
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut gpui::App| {
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(480.), px(640.)),
                cx,
            ))),
            app_id: Some("list".into()),
            ..Default::default()
        };
        let window = cx
            .open_window(options, |window, cx| {
                if let Some(gpu) = window.gpu_specs() {
                    eprintln!("renderer: {}", gpu.device_name);
                }
                cx.new(|_| App(List::default()))
            });
        cx.spawn(async move |cx| {
            let window = window.await?;
            cx.update(|cx| {
                let app = window.update(cx, |_, _, cx| cx.entity())?;
                cx.observe_keystrokes(move |event, _, cx| {
                    let key = match event.keystroke.key.as_str() {
                        "backspace" => Some('\u{8}'),
                        "escape" => Some('\u{1b}'),
                        _ => event.keystroke.key_char.as_ref().and_then(|s| s.chars().next()),
                    };
                    if let Some(key) = key {
                        app.update(cx, |app, cx| {
                            app.0.press(key);
                            cx.notify();
                        });
                    }
                })
                .detach();
                anyhow::Ok(())
            })
        })
        .detach();
    });
}
