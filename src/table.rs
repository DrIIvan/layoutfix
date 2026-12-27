use std::collections::HashMap;

/// Две направленные карты. Одна общая карта невозможна:
/// символ '.' есть и в EN (→ю), и в RU (→/), смыслы конфликтуют.
#[derive(Debug, Clone, Default)]
pub struct LayoutTable {
    pub en_to_ru: HashMap<char, char>,
    pub ru_to_en: HashMap<char, char>,
}

impl LayoutTable {
    pub fn from_pairs(pairs: &[(char, char)]) -> Self {
        let mut t = Self::default();
        for &(en, ru) in pairs {
            if en != ru {
                t.en_to_ru.insert(en, ru);
                t.ru_to_en.insert(ru, en);
            }
        }
        t
    }

    /// Встроенная таблица ЙЦУКЕН ↔ QWERTY (US).
    /// Строки выровнены по физическим клавишам, включая Shift-ряды,
    /// поэтому пунктуация и регистр конвертируются сами собой.
    /// Используется в тестах и как fallback.
    pub fn builtin_ru_en() -> Self {
        const ROWS: &[(&str, &str)] = &[
            ("qwertyuiop[]", "йцукенгшщзхъ"),
            ("QWERTYUIOP{}", "ЙЦУКЕНГШЩЗХЪ"),
            ("asdfghjkl;'",  "фывапролджэ"),
            ("ASDFGHJKL:\"", "ФЫВАПРОЛДЖЭ"),
            ("zxcvbnm,./",   "ячсмитьбю."),
            ("ZXCVBNM<>?",   "ЯЧСМИТЬБЮ,"),
            ("1234567890-=", "1234567890-="),
            ("!@#$%^&*()_+", "!\"№;%:?*()_+"),
            ("`~",           "ёЁ"),
        ];
        let mut pairs = Vec::new();
        for (en, ru) in ROWS {
            assert_eq!(en.chars().count(), ru.chars().count(), "строки раскладок не выровнены");
            pairs.extend(en.chars().zip(ru.chars()));
        }
        Self::from_pairs(&pairs)
    }

    pub fn is_empty(&self) -> bool {
        self.en_to_ru.is_empty()
    }
}