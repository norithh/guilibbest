use eframe::egui::{
    Align2, Color32, Event, FontId, Key, MouseWheelUnit, Rect, Ui, ViewportBuilder, pos2,
};
use list::{List, ROW, TOP};

#[derive(Default)]
struct App {
    list: List,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        let area = ui.max_rect();
        let body = Rect::from_min_max(pos2(area.left(), area.top() + TOP), area.max);
        for event in ui.input(|i| i.events.clone()) {
            match event {
                Event::Text(text) => text.chars().for_each(|key| self.list.press(key)),
                Event::Key { key: Key::Backspace, pressed: true, .. } => self.list.press('\u{8}'),
                Event::Key { key: Key::Escape, pressed: true, .. } => self.list.press('\u{1b}'),
                Event::MouseWheel { unit, delta, .. } => {
                    let step = if unit == MouseWheelUnit::Point { 1.0 } else { ROW };
                    self.list.scroll_by(-delta.y * step, body.height());
                }
                _ => {}
            }
        }

        let painter = ui.painter();
        painter.rect_filled(area, 0.0, Color32::BLACK);
        let font = FontId::proportional(16.0);
        let text = |x: f32, y: f32, content: &str| {
            painter.text(pos2(x, y), Align2::LEFT_CENTER, content, font.clone(), Color32::WHITE);
        };
        text(area.left() + 8.0, area.top() + TOP / 2.0, &self.list.query);
        let clip = painter.with_clip_rect(body);
        for (y, row) in self.list.visible(body.height()) {
            let at = pos2(body.left() + 8.0, body.top() + y + ROW / 2.0);
            clip.text(at, Align2::LEFT_CENTER, row, font.clone(), Color32::WHITE);
        }
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_app_id("list")
            .with_inner_size([480.0, 640.0]),
        ..Default::default()
    };
    eframe::run_native(
        "list",
        options,
        Box::new(|cc| {
            let name = cc
                .wgpu_render_state
                .as_ref()
                .map_or("glow".into(), |s| s.adapter.get_info().name);
            eprintln!("renderer: {name}");
            Ok(Box::<App>::default())
        }),
    )
}
