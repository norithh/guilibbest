use list::{List, ROW, TOP};
use std::{cell::RefCell, rc::Rc};

slint::slint! {
    export struct Row { y: length, label: string }
    export component App inherits Window {
        width: 480px;
        height: 640px;
        title: "list";
        background: black;
        forward-focus: keys;
        in property <string> query;
        in property <[Row]> rows;
        callback press(string);
        callback scroll(length);
        keys := FocusScope {
            key-pressed(event) => {
                root.press(event.text);
                accept
            }
        }
        TouchArea {
            scroll-event(event) => {
                root.scroll(-event.delta-y);
                accept
            }
        }
        Text {
            x: 8px; y: 0; height: 40px;
            text: root.query;
            color: white;
            font-size: 16px;
            vertical-alignment: center;
        }
        Rectangle {
            x: 0; y: 40px; width: 480px; height: 600px;
            clip: true;
            for row in root.rows: Text {
                x: 8px; y: row.y; height: 24px;
                text: row.label;
                color: white;
                font-size: 16px;
                vertical-alignment: center;
            }
        }
    }
}

const HEIGHT: f32 = 640.0 - TOP;
const _: () = assert!(ROW == 24.0 && TOP == 40.0);

fn show(app: &App, list: &List) {
    let rows: Vec<Row> = list
        .visible(HEIGHT)
        .map(|(y, label)| Row { y, label: label.into() })
        .collect();
    app.set_rows(slint::ModelRc::new(slint::VecModel::from(rows)));
    app.set_query(list.query.as_str().into());
}

fn main() -> Result<(), slint::PlatformError> {
    let app = App::new()?;
    slint::set_xdg_app_id("list")?;
    let list = Rc::new(RefCell::new(List::default()));
    show(&app, &list.borrow());
    let (weak, state) = (app.as_weak(), list.clone());
    app.on_press(move |text| {
        if let (Some(key), Some(app)) = (text.chars().next(), weak.upgrade()) {
            state.borrow_mut().press(key);
            show(&app, &state.borrow());
        }
    });
    let weak = app.as_weak();
    app.on_scroll(move |down| {
        if let Some(app) = weak.upgrade() {
            list.borrow_mut().scroll_by(down, HEIGHT);
            show(&app, &list.borrow());
        }
    });
    app.run()
}
