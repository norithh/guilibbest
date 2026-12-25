pub const TOP: f32 = 40.0;
pub const ROW: f32 = 24.0;

const WORDS: [&str; 16] = [
    "amber", "birch", "cedar", "delta", "ember", "fjord", "grove", "heron", "iris", "juniper",
    "kelp", "lotus", "maple", "north", "onyx", "pine",
];

pub struct List {
    rows: Vec<String>,
    hits: Vec<usize>,
    pub query: String,
    scroll: f32,
}

impl Default for List {
    fn default() -> Self {
        let rows = (0..100_000)
            .map(|i| format!("{i:06} {} {}", WORDS[i % 16], WORDS[i / 16 % 16]))
            .collect();
        Self { rows, hits: (0..100_000).collect(), query: String::new(), scroll: 0.0 }
    }
}

impl List {
    pub fn press(&mut self, key: char) {
        match key {
            '\u{8}' => {
                self.query.pop();
            }
            '\u{1b}' => self.query.clear(),
            key if !key.is_control() => self.query.push(key),
            _ => return,
        }
        let query = self.query.to_lowercase();
        self.hits = (0..self.rows.len()).filter(|&i| self.rows[i].contains(&query)).collect();
        self.scroll = 0.0;
    }

    /// positive `down` moves toward the end, `height` is the list area
    pub fn scroll_by(&mut self, down: f32, height: f32) {
        let max = (self.hits.len() as f32 * ROW - height).max(0.0);
        self.scroll = (self.scroll + down).clamp(0.0, max);
    }

    /// visible rows with their y from the top of the list area
    pub fn visible(&self, height: f32) -> impl Iterator<Item = (f32, &str)> {
        let first = (self.scroll / ROW) as usize;
        let end = ((self.scroll + height) / ROW).ceil() as usize;
        (first..end.min(self.hits.len()))
            .map(|i| (i as f32 * ROW - self.scroll, self.rows[self.hits[i]].as_str()))
    }
}

#[test]
fn filters_and_scrolls() {
    let mut list = List::default();
    list.scroll_by(30.0, 600.0);
    assert_eq!(list.visible(600.0).next().unwrap(), (-6.0, "000001 birch amber"));
    "000042".chars().for_each(|key| list.press(key));
    assert_eq!(list.visible(600.0).map(|(_, row)| row).collect::<Vec<_>>(), ["000042 kelp cedar"]);
    list.press('\u{1b}');
    assert_eq!(list.visible(48.0).count(), 2);
}
