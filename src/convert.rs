use crate::table::LayoutTable;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction { Auto, ToRu, ToEn }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side { En, Ru }

impl LayoutTable {
    /// Источник — по буквам, доминирующий алфавит.
    pub fn detect(&self, text: &str) -> Option<Side> {
        let en = text.chars().filter(|c| c.is_alphabetic() && self.en_to_ru.contains_key(c)).count();
        let ru = text.chars().filter(|c| c.is_alphabetic() && self.ru_to_en.contains_key(c)).count();
        match (en, ru) {
            (0, 0) => None,
            (e, r) if e >= r => Some(Side::En),
            _ => Some(Side::Ru),
        }
    }

    /// Единый источник истины о направлении: и конвертер, и переключение раскладки.
    pub fn target(&self, text: &str, dir: Direction) -> Option<Side> {
        match dir {
            Direction::ToRu => Some(Side::Ru),
            Direction::ToEn => Some(Side::En),
            Direction::Auto => match self.detect(text) {
                Some(Side::En) => Some(Side::Ru),
                Some(Side::Ru) => Some(Side::En),
                None => None,
            },
        }
    }

    pub fn convert(&self, text: &str, dir: Direction) -> String {
        let detected = self.detect(text);
        let target = match self.target(text, dir) {
            Some(t) => t,
            None => return text.to_string(),
        };
        if detected == Some(target) || detected.is_none() { return text.to_string(); }
        let map = match target { Side::Ru => &self.en_to_ru, Side::En => &self.ru_to_en };
        text.chars().map(|c| *map.get(&c).unwrap_or(&c)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn t() -> LayoutTable { LayoutTable::builtin_ru_en() }

    #[test] fn слова_в_обе_стороны() {
        assert_eq!(t().convert("ghbdtn", Direction::Auto), "привет");
        assert_eq!(t().convert("руддщ", Direction::Auto), "hello");
    }
    #[test] fn регистр_сохраняется() {
        assert_eq!(t().convert("Ghbdtn", Direction::Auto), "Привет");
        assert_eq!(t().convert("GHBDTN", Direction::Auto), "ПРИВЕТ");
    }
    #[test] fn пунктуация_и_shift_символы() {
        assert_eq!(t().convert("ghbdtn&", Direction::Auto), "привет?");
        assert_eq!(t().convert("q>", Direction::ToRu), "йЮ");
        assert_eq!(t().convert("q,", Direction::ToRu), "йб");
        assert_eq!(t().convert("q.", Direction::ToRu), "йю");
        assert_eq!(t().convert("q/", Direction::ToRu), "й.");
        assert_eq!(t().convert("q?", Direction::ToRu), "й,");
        assert_eq!(t().convert("q`", Direction::ToRu), "йё");
        assert_eq!(t().convert("q#", Direction::ToRu), "й№");
    }
    #[test] fn пунктуация_без_букв_не_трогается() {
        assert_eq!(t().convert("...", Direction::ToRu), "...");
        assert_eq!(t().convert("?", Direction::ToEn), "?");
        assert_eq!(t().convert(",", Direction::ToEn), ",");
    }
    #[test] fn mixed_односторонне_по_доминанте() {
        assert_eq!(t().convert("привет ghbdtn 123 🙂", Direction::Auto), "привет привет 123 🙂");
    }
    #[test] fn повторный_прогон_не_портит() {
        assert_eq!(t().convert("привет.", Direction::ToRu), "привет.");
        assert_eq!(t().convert("hello.", Direction::ToEn), "hello.");
        assert_eq!(t().convert(&t().convert("ghbdtn", Direction::ToRu), Direction::ToRu), "привет");
    }
    #[test] fn ручное_направление_не_трогает_целевой_алфавит() {
        assert_eq!(t().convert("приветghbdtn", Direction::ToRu), "приветпривет");
    }
    #[test] fn чужие_символы_не_трогаются() {
        assert_eq!(t().convert("123 🙂", Direction::Auto), "123 🙂");
        assert_eq!(t().convert("привет", Direction::ToRu), "привет");
    }
    #[test] fn прямые_направления_обратимы() {
        let t = t();
        for s in ["ghbdtn", "Ghbdtn&"] { assert_eq!(t.convert(&t.convert(s, Direction::ToRu), Direction::ToEn), s); }
        for s in ["руддщ", "Привет?"] { assert_eq!(t.convert(&t.convert(s, Direction::ToEn), Direction::ToRu), s); }
    }
    #[test] fn авто_по_буквам_а_не_по_пунктуации() {
        assert_eq!(t().convert("пока. это круто ", Direction::Auto), "gjrf/ 'nj rhenj ");
        assert_eq!(t().convert("gjrf/ 'nj rhenj ", Direction::Auto), "пока. это круто ");
    }

    #[test] fn направление_переключения_совпадает_с_конвертацией() {
        let t = t();
        let mixed_ru = "привет. Пока тебя не было прошло 167 часов! Покапривет ghbdtn ";
        assert_eq!(t.detect(mixed_ru), Some(Side::Ru));
        assert_eq!(t.target(mixed_ru, Direction::Auto), Some(Side::En));
        assert_eq!(t.target("ghbdtn ", Direction::Auto), Some(Side::Ru));
        assert_eq!(t.target("привет ", Direction::Auto), Some(Side::En));
        assert_eq!(t.target("123 🙂", Direction::Auto), None);
    }
}