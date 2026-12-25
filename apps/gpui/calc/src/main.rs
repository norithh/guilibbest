use calc::{Calc, KEYS};
use gpui::*;

struct App(Calc);

fn cell(i: usize, area: Bounds<Pixels>) -> Bounds<Pixels> {
    let (w, h) = (area.size.width / 4., (area.size.height - px(80.)) / 4.);
    Bounds::new(
        area.origin + point(w * (i % 4) as f32 + px(1.), px(81.) + h * (i / 4) as f32),
        size(w - px(2.), h - px(2.)),
    )
}

fn text(content: String, at: Point<Pixels>, anchor: f32, window: &mut Window, cx: &mut gpui::App) {
    let run = TextRun {
        len: content.len(),
        font: window.text_style().font(),
        color: white(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let line = window.text_system().shape_line(content.into(), px(32.), &[run], None);
    let origin = point(at.x - line.width * anchor, at.y - px(20.));
    line.paint(origin, px(40.), TextAlign::Left, None, window, cx).ok();
}

impl Render for App {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let display = self.0.display();
        let entity = cx.entity();
        canvas(
            |_, _, _| (),
            move |area, _, window, cx| {
                window.paint_quad(fill(area, black()));
                text(display, area.origin + point(area.size.width - px(12.), px(40.)), 1., window, cx);
                for (i, key) in KEYS.iter().enumerate() {
                    let rect = cell(i, area);
                    window.paint_quad(fill(rect, rgb(0x202020)));
                    text(key.to_string(), rect.center(), 0.5, window, cx);
                }
                window.on_mouse_event(move |event: &MouseDownEvent, phase, _, cx| {
                    if phase != DispatchPhase::Bubble {
                        return;
                    }
                    if let Some(i) = (0..16).find(|&i| cell(i, area).contains(&event.position)) {
                        entity.update(cx, |app, cx| {
                            app.0.press(KEYS[i]);
                            cx.notify();
                        });
                    }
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
                size(px(320.), px(480.)),
                cx,
            ))),
            app_id: Some("calc".into()),
            ..Default::default()
        };
        let window = cx
            .open_window(options, |window, cx| {
                if let Some(gpu) = window.gpu_specs() {
                    eprintln!("renderer: {}", gpu.device_name);
                }
                cx.new(|_| App(Calc::default()))
            });
        cx.spawn(async move |cx| {
            let window = window.await?;
            cx.update(|cx| {
                let app = window.update(cx, |_, _, cx| cx.entity())?;
                cx.observe_keystrokes(move |event, _, cx| {
                    let key = match event.keystroke.key.as_str() {
                        "enter" => Some('='),
                        "escape" => Some('C'),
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
