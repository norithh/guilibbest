pub const KEYS: [char; 16] = [
    '7', '8', '9', '/', '4', '5', '6', '*', '1', '2', '3', '-', 'C', '0', '=', '+',
];

#[derive(Default)]
pub struct Calc {
    acc: f64,
    op: Option<char>,
    entry: String,
}

impl Calc {
    pub fn press(&mut self, key: char) {
        match key {
            '0'..='9' => self.entry.push(key),
            'C' => *self = Self::default(),
            '+' | '-' | '*' | '/' | '=' => {
                if let Ok(value) = self.entry.parse::<f64>() {
                    self.acc = match self.op {
                        Some('+') => self.acc + value,
                        Some('-') => self.acc - value,
                        Some('*') => self.acc * value,
                        Some('/') => self.acc / value,
                        _ => value,
                    };
                    self.entry.clear();
                }
                self.op = (key != '=').then_some(key);
            }
            _ => {}
        }
    }

    pub fn display(&self) -> String {
        if self.entry.is_empty() {
            self.acc.to_string()
        } else {
            self.entry.clone()
        }
    }
}

#[test]
fn evaluates_left_to_right() {
    let mut calc = Calc::default();
    "2+3*4=".chars().for_each(|key| calc.press(key));
    assert_eq!(calc.display(), "20");
}
