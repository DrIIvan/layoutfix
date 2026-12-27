#![cfg(test)]
//! Общие свойства конвертера: exhaustive по таблице + рандомизированные инварианты.
//! Ноль зависимостей: свой xorshift, фиксированный seed => воспроизводимо.

use crate::convert::Direction;
use crate::table::LayoutTable;

struct Rng(u64);
impl Rng {
    fn new() -> Self { Rng(0x9E3779B9_7F4A7C15) }
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13; x ^= x >> 7; x ^= x << 17;
        self.0 = x; x
    }
    fn below(&mut self, n: usize) -> usize { (self.next() % n as u64) as usize }
}

fn alphabet(t: &LayoutTable) -> Vec<char> {
    let mut v: Vec<char> = t.en_to_ru.keys().copied().collect();
    v.extend(t.ru_to_en.keys().copied());
    v.extend("0123456789 \n\t🙂—«».,".chars());
    v.sort_unstable(); v.dedup();
    v
}

fn rand_string(rng: &mut Rng, alpha: &[char]) -> String {
    let len = rng.below(40);
    (0..len).map(|_| alpha[rng.below(alpha.len())]).collect()
}

#[test]
fn карты_взаимно_обратны_и_биективны() {
    let t = LayoutTable::builtin_ru_en();
    assert_eq!(t.en_to_ru.len(), t.ru_to_en.len());
    for (a, b) in &t.en_to_ru {
        assert_eq!(t.ru_to_en.get(b), Some(a), "пара {a}->{b} не обратима");
    }
}

#[test]
fn exhaustive_каждый_символ_таблицы() {
    let t = LayoutTable::builtin_ru_en();
    for (a, b) in &t.en_to_ru {
        assert_eq!(t.convert(&a.to_string(), Direction::ToRu), b.to_string());
        assert_eq!(t.convert(&b.to_string(), Direction::ToEn), a.to_string());
    }
    for c in "0123456789 \n\t🙂".chars() {
        assert_eq!(t.convert(&c.to_string(), Direction::Auto), c.to_string());
    }
}

#[test]
fn рандом_чистота_направлений_и_длина() {
    let t = LayoutTable::builtin_ru_en();
    let alpha = alphabet(&t);
    let mut rng = Rng::new();
    for _ in 0..2000 {
        let s = rand_string(&mut rng, &alpha);
        for (dir, map) in [(Direction::ToRu, &t.en_to_ru), (Direction::ToEn, &t.ru_to_en)] {
            let out = t.convert(&s, dir);
            assert_eq!(out.chars().count(), s.chars().count());
            for (a, b) in s.chars().zip(out.chars()) {
                match map.get(&a) { Some(w) => assert_eq!(b, *w), None => assert_eq!(b, a) }
            }
        }
        let out = t.convert(&s, Direction::Swap);
        assert_eq!(out.chars().count(), s.chars().count());
        for (a, b) in s.chars().zip(out.chars()) {
            let w = t.en_to_ru.get(&a).or_else(|| t.ru_to_en.get(&a)).copied().unwrap_or(a);
            assert_eq!(b, w);
        }
    }
}

#[test]
fn рандом_обратимость_при_явном_предусловии() {
    let t = LayoutTable::builtin_ru_en();
    let neutral: Vec<char> = "0123456789 \n\t🙂".chars().collect();
    let en_side: Vec<char> = t.en_to_ru.keys().copied().chain(neutral.iter().copied()).collect();
    let ru_side: Vec<char> = t.ru_to_en.keys().copied().chain(neutral.iter().copied()).collect();
    let mut rng = Rng::new();
    for _ in 0..2000 {
        // ToRu трогает только EN-сторону, ToEn — только RU; на «своей» стороне карты биективны,
        // поэтому композиция = тождество. Предусловие явное, а не подобранные примеры.
        let s = rand_string(&mut rng, &en_side);
        assert_eq!(t.convert(&t.convert(&s, Direction::ToRu), Direction::ToEn), s);
        let s = rand_string(&mut rng, &ru_side);
        assert_eq!(t.convert(&t.convert(&s, Direction::ToEn), Direction::ToRu), s);
    }
}

#[cfg(windows)]
#[test]
#[ignore = "кросс-чек с ОС: cargo test -- --ignored; на нестандартной раскладке честно покажет расхождение"]
fn системная_таблица_согласована_со_встроенной() {
    let sys = crate::win::build_from_system().expect("нужны установленные EN и RU");
    let b = LayoutTable::builtin_ru_en();
    for (a, bb) in &b.en_to_ru { assert_eq!(sys.en_to_ru.get(a), Some(bb), "расхождение на {a}"); }
    for (a, bb) in &b.ru_to_en { assert_eq!(sys.ru_to_en.get(a), Some(bb), "расхождение на {a}"); }
}