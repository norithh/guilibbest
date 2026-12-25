use calc::{Calc, KEYS};
use std::{cell::RefCell, rc::Rc};

slint::slint! {
    export component App inherits Window {
        width: 320px;
        height: 480px;
        title: "calc";
        background: black;
        forward-focus: keys;
        in property <string> display;
        in property <[string]> labels;
        callback press(string);
        keys := FocusScope {
            key-pressed(event) => {
                root.press(event.text);
                accept
            }
        }
        Text {
            x: 0; y: 0; width: 308px; height: 80px;
            text: root.display;
            color: white;
            font-size: 32px;
            horizontal-alignment: right;
            vertical-alignment: center;
        }
        for label[i] in root.labels: Rectangle {
            x: mod(i, 4) * 80px + 1px;
            y: 80px + floor(i / 4) * 100px + 1px;
            width: 78px;
            height: 98px;
            background: #202020;
            Text { text: label; color: white; font-size: 32px; }
            TouchArea { clicked => { root.press(label); } }
        }
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let app = App::new()?;
    slint::set_xdg_app_id("calc")?;
    let labels: Vec<slint::SharedString> = KEYS.iter().map(|k| k.to_string().into()).collect();
    app.set_labels(slint::ModelRc::new(slint::VecModel::from(labels)));
    app.set_display("0".into());
    let calc = Rc::new(RefCell::new(Calc::default()));
    let weak = app.as_weak();
    app.on_press(move |text| {
        let key = match text.chars().next() {
            Some('\n') => '=',
            Some('\u{1b}') => 'C',
            Some(key) => key,
            None => return,
        };
        calc.borrow_mut().press(key);
        if let Some(app) = weak.upgrade() {
            app.set_display(calc.borrow().display().into());
        }
    });
    app.run()
}
