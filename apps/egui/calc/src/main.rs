use calc::{Calc, KEYS};
use eframe::egui::{
    Align2, Color32, Event, FontId, Key, Rect, Sense, Ui, ViewportBuilder, pos2, vec2,
};

#[derive(Default)]
struct App {
    calc: Calc,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        let (events, click) = ui.input(|i| {
            let click = i.pointer.primary_clicked().then(|| i.pointer.interact_pos());
            (i.events.clone(), click.flatten())
        });
        for event in events {
            match event {
                Event::Text(text) => text.chars().for_each(|key| self.calc.press(key)),
                Event::Key { key: Key::Enter, pressed: true, .. } => self.calc.press('='),
                Event::Key { key: Key::Escape, pressed: true, .. } => self.calc.press('C'),
                _ => {}
            }
        }

        let area = ui.max_rect();
        let cell = vec2(area.width() / 4.0, (area.height() - 80.0) / 4.0);
        let cells: Vec<(char, Rect)> = KEYS
            .iter()
            .enumerate()
            .map(|(i, &key)| {
                let at = pos2((i % 4) as f32 * cell.x, 80.0 + (i / 4) as f32 * cell.y);
                (key, Rect::from_min_size(area.min + at.to_vec2(), cell).shrink(1.0))
            })
            .collect();
        if let Some(pos) = click {
            if let Some(&(key, _)) = cells.iter().find(|(_, rect)| rect.contains(pos)) {
                self.calc.press(key);
                ui.ctx().request_repaint();
            }
        }

        ui.allocate_rect(area, Sense::click());
        let painter = ui.painter();
        painter.rect_filled(area, 0.0, Color32::BLACK);
        let font = FontId::proportional(32.0);
        painter.text(
            pos2(area.right() - 12.0, area.top() + 40.0),
            Align2::RIGHT_CENTER,
            self.calc.display(),
            font.clone(),
            Color32::WHITE,
        );
        for (key, rect) in cells {
            painter.rect_filled(rect, 0.0, Color32::from_gray(32));
            painter.text(rect.center(), Align2::CENTER_CENTER, key, font.clone(), Color32::WHITE);
        }
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_app_id("calc")
            .with_inner_size([320.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native(
        "calc",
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
