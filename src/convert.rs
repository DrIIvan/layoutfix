use crate::table::LayoutTable;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Auto,  // латиница→RU, кириллица→EN, смешанное→взаимный обмен
    ToRu,  // только латиницу в кириллицу, остальное не трогаем
    ToEn,
    Swap,  // каждый символ на парного, независимо от алфавита
}

impl LayoutTable {
    fn resolve(&self, text: &str, dir: Direction) -> Direction {
        if dir != Direction::Auto {
            return dir;
        }
        // Направление — только по буквам: пунктуация есть в обеих раскладках
        // и не должна делать текст «смешанным».
        let has_en = text.chars().any(|c| c.is_alphabetic() && self.en_to_ru.contains_key(&c));
        let has_ru = text.chars().any(|c| c.is_alphabetic() && self.ru_to_en.contains_key(&c));
        match (has_en, has_ru) {
            (true, true) => Direction::Swap,
            (true, false) => Direction::ToRu,
            (false, true) => Direction::ToEn,
            (false, false) => Direction::Swap,
        }
    }

    pub fn convert(&self, text: &str, dir: Direction) -> String {
        let dir = self.resolve(text, dir);
        text.chars()
            .map(|c| match dir {
                Direction::ToRu => *self.en_to_ru.get(&c).unwrap_or(&c),
                Direction::ToEn => *self.ru_to_en.get(&c).unwrap_or(&c),
                // В Swap при неоднозначной пунктуации приоритет у en_to_ru — детерминированно.
                Direction::Swap => self
                    .en_to_ru
                    .get(&c)
                    .or_else(|| self.ru_to_en.get(&c))
                    .copied()
                    .unwrap_or(c),
                Direction::Auto => unreachable!(),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t() -> LayoutTable {
        LayoutTable::builtin_ru_en()
    }

    #[test]
    fn слова_в_обе_стороны() {
        assert_eq!(t().convert("ghbdtn", Direction::Auto), "привет");
        assert_eq!(t().convert("руддщ", Direction::Auto), "hello");
    }

    #[test]
    fn авто_по_буквам_а_не_по_пунктуации() {
        assert_eq!(t().convert("пока. это круто ", Direction::Auto), "gjrf/ 'nj rhenj ");
        assert_eq!(t().convert("gjrf/ 'nj rhenj ", Direction::Auto), "пока. это круто ");
    }

    #[test]
    fn регистр_сохраняется() {
        assert_eq!(t().convert("Ghbdtn", Direction::Auto), "Привет");
        assert_eq!(t().convert("GHBDTN", Direction::Auto), "ПРИВЕТ");
    }

    #[test]
    fn пунктуация_и_shift_символы() {
        assert_eq!(t().convert("ghbdtn&", Direction::Auto), "привет?");
        assert_eq!(t().convert(">", Direction::Auto), "Ю");
        assert_eq!(t().convert(",", Direction::Auto), "б");
        assert_eq!(t().convert(".", Direction::Auto), "ю");
        assert_eq!(t().convert("/", Direction::Auto), ".");
        assert_eq!(t().convert("?", Direction::Auto), ",");
        assert_eq!(t().convert("`", Direction::Auto), "ё");
        assert_eq!(t().convert("#", Direction::Auto), "№");
    }

    #[test]
    fn смешанное_меняется_по_общим_правилам() {
        assert_eq!(
            t().convert("привет ghbdtn 123 🙂", Direction::Auto),
            "ghbdtn привет 123 🙂"
        );
    }

    #[test]
    fn ручное_направление_не_трогает_целевой_алфавит() {
        assert_eq!(t().convert("приветghbdtn", Direction::ToRu), "приветпривет");
        assert_eq!(t().convert("приветghbdtn", Direction::ToEn), "ghbdtnghbdtn");
    }

    #[test]
    fn чужие_символы_не_трогаются() {
        assert_eq!(t().convert("123 🙂", Direction::Auto), "123 🙂");
        assert_eq!(t().convert("привет", Direction::ToRu), "привет");
    }

    #[test]
    fn прямые_направления_обратимы() {
        let t = t();
        for s in ["ghbdtn", "Ghbdtn&", "ghbdtn&"] {
            assert_eq!(t.convert(&t.convert(s, Direction::ToRu), Direction::ToEn), s);
        }
        for s in ["руддщ", "Привет?"] {
            assert_eq!(t.convert(&t.convert(s, Direction::ToEn), Direction::ToRu), s);
        }
    }

    #[test]
    fn swap_обратим_для_однозначных_символов() {
        let t = t();
        for s in ["ghbdtn", "руддщ", "Ghbdtn", "привет ghbdtn"] {
            assert_eq!(t.convert(&t.convert(s, Direction::Swap), Direction::Swap), s);
        }
    }

    #[test]
    fn приоритет_неоднозначной_пунктуации_в_swap() {
        // '?' живёт в обеих раскладках: EN '?'→RU ',' и RU '?'→EN '&'.
        // В Swap приоритет у en_to_ru — поведение зафиксировано осознанно.
        assert_eq!(t().convert("?", Direction::Swap), ",");
        assert_eq!(t().convert(",", Direction::Swap), "б");
    }
}