//! Qaysi tugmadan keyin nima almashishini hal qiladigan sof mantiq.
//! Windows'ga bog'liq emas, shuning uchun istalgan tizimda test qilinadi.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Backspace,
    /// Enter, strelkalar, sichqoncha, Ctrl+... : so'z uzildi.
    Other,
}

/// Bosilgan tugma o'rniga bajariladigan tahrir.
#[derive(Debug, PartialEq, Eq)]
pub struct Edit {
    pub erase: usize,
    pub insert: String,
}

#[derive(Default)]
pub struct Engine {
    prev: Option<char>,
    /// Oxirgi o'girishning asl harflari (Backspace bilan qaytarish uchun).
    undo: Option<String>,
}

impl Engine {
    pub const fn new() -> Self {
        Engine { prev: None, undo: None }
    }

    /// `Some` qaytsa, tugma yutib yuboriladi va o'rniga tahrir bajariladi.
    pub fn press(&mut self, key: Key) -> Option<Edit> {
        let prev = self.prev.take();
        let undo = self.undo.take();
        match key {
            Key::Char(c) => {
                if let Some((p, new)) = prev.and_then(|p| Some((p, combine(p, c)?))) {
                    self.undo = Some([p, c].iter().collect());
                    Some(Edit { erase: 1, insert: new.to_string() })
                } else {
                    self.prev = Some(c);
                    None
                }
            }
            Key::Backspace => undo.map(|insert| Edit { erase: 1, insert }),
            Key::Other => None,
        }
    }

    pub fn reset(&mut self) {
        *self = Engine::new();
    }
}

fn combine(first: char, second: char) -> Option<char> {
    // Klaviatura va matn muharrirlari yozadigan tutuq belgisi ko'rinishlari.
    let apostrophe = matches!(second, '\'' | '`' | '‘' | '’' | 'ʻ');
    Some(match (first, second) {
        ('s', 'h') => 'ş',
        ('S', 'h' | 'H') => 'Ş',
        ('c', 'h') => 'ç',
        ('C', 'h' | 'H') => 'Ç',
        ('o', _) if apostrophe => 'ö',
        ('O', _) if apostrophe => 'Ö',
        ('g', _) if apostrophe => 'ğ',
        ('G', _) if apostrophe => 'Ğ',
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Matn maydonini taqlid qiladi. `<` = Backspace, `|` = so'z uzilishi.
    fn type_text(input: &str) -> String {
        let mut engine = Engine::new();
        let mut out = String::new();
        for c in input.chars() {
            let key = match c {
                '<' => Key::Backspace,
                '|' => Key::Other,
                c => Key::Char(c),
            };
            match engine.press(key) {
                Some(edit) => {
                    for _ in 0..edit.erase {
                        out.pop();
                    }
                    out.push_str(&edit.insert);
                }
                None => match key {
                    Key::Char(c) => out.push(c),
                    Key::Backspace => {
                        out.pop();
                    }
                    Key::Other => {}
                },
            }
        }
        out
    }

    #[test]
    fn converts_all_four_letters() {
        assert_eq!(type_text("shahar choy o'zbek tog'"), "şahar çoy özbek toğ");
    }

    #[test]
    fn keeps_case() {
        assert_eq!(type_text("Shox SHOX Choy CHOY O' G'"), "Şox ŞOX Çoy ÇOY Ö Ğ");
        assert_eq!(type_text("sH cH"), "sH cH");
    }

    #[test]
    fn backspace_right_after_restores_original() {
        assert_eq!(type_text("sh<"), "sh");
        assert_eq!(type_text("Ish<oq"), "Ishoq");
        assert_eq!(type_text("o'<"), "o'");
    }

    #[test]
    fn backspace_later_just_erases() {
        assert_eq!(type_text("sha<<"), "");
        assert_eq!(type_text("sh<<"), "s");
    }

    #[test]
    fn break_between_letters_stops_conversion() {
        assert_eq!(type_text("s|h"), "sh");
        assert_eq!(type_text("sa<h"), "sh");
    }

    #[test]
    fn apostrophe_in_the_middle_of_other_letters_stays() {
        assert_eq!(type_text("ma'no san'at"), "ma'no san'at");
    }
}
