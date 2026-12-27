#![cfg(test)]
use crate::convert::Direction;
use crate::table::LayoutTable;

struct Rng(u64);
impl Rng {
    fn new() -> Self { Rng(0x9E3779B9_7F4A7C15) }
    fn next(&mut self) -> u64 { let mut x = self.0; x ^= x << 13; x ^= x >> 7; x ^= x << 17; self.0 = x; x }
    fn below(&mut self, n: usize) -> usize { (self.next() % n as u64) as usize }
}
fn alphabet(t: &LayoutTable) -> Vec<char> {
    let mut v: Vec<char> = t.en_to_ru.keys().copied().collect();
    v.extend(t.ru_to_en.keys().copied());
    v.extend("0123456789 \n\t🙂—«».,".chars());
    v.sort_unstable(); v.dedup(); v
}
fn rand_string(rng: &mut Rng, alpha: &[char]) -> String {
    let len = rng.below(40);
    (0..len).map(|_| alpha[rng.below(alpha.len())]).collect()
}

#[test] fn карты_взаимно_обратны_и_биективны() {
    let t = LayoutTable::builtin_ru_en();
    assert_eq!(t.en_to_ru.len(), t.ru_to_en.len());
    for (a, b) in &t.en_to_ru { assert_eq!(t.ru_to_en.get(b), Some(a)); }
}
#[test] fn exhaustive_каждый_символ_таблицы() {
    let t = LayoutTable::builtin_ru_en();
    for (a, b) in &t.en_to_ru {
        assert_eq!(t.convert(&format!("q{a}"), Direction::ToRu), format!("й{b}"));
        assert_eq!(t.convert(&format!("й{b}"), Direction::ToEn), format!("q{a}"));
    }
    for c in "0123456789 \n\t🙂".chars() { assert_eq!(t.convert(&c.to_string(), Direction::Auto), c.to_string()); }
}
#[test] fn рандом_только_свои_символы_и_идемпотентность() {
    let t = LayoutTable::builtin_ru_en();
    let alpha = alphabet(&t);
    let mut rng = Rng::new();
    for _ in 0..2000 {
        let s = rand_string(&mut rng, &alpha);
        for (dir, map) in [(Direction::ToRu, &t.en_to_ru), (Direction::ToEn, &t.ru_to_en)] {
            let out = t.convert(&s, dir);
            assert_eq!(out.chars().count(), s.chars().count());
            for (a, b) in s.chars().zip(out.chars()) {
                assert!(b == a || map.get(&a) == Some(&b), "чужое преобразование {a}->{b}");
            }
            assert_eq!(t.convert(&out, dir), out, "повторный прогон изменил текст");
        }
    }
}
#[test] fn рандом_обратимость_при_явном_предусловии() {
    let t = LayoutTable::builtin_ru_en();
    let neutral: Vec<char> = "0123456789 \n\t🙂".chars().collect();
    // Якорь — буква, чей образ тоже буква (иначе обратный путь sees «без букв» и no-op).
    let en_anchor: Vec<char> = t.en_to_ru.iter()
        .filter(|(a, b)| a.is_alphabetic() && b.is_alphabetic()).map(|(a, _)| *a).collect();
    let ru_anchor: Vec<char> = t.ru_to_en.iter()
        .filter(|(a, b)| a.is_alphabetic() && b.is_alphabetic()).map(|(a, _)| *a).collect();
    let en_pool: Vec<char> = t.en_to_ru.keys().copied().chain(neutral.iter().copied()).collect();
    let ru_pool: Vec<char> = t.ru_to_en.keys().copied().chain(neutral.iter().copied()).collect();
    let mut rng = Rng::new();
    for _ in 0..2000 {
        let mut s = String::new();
        s.push(en_anchor[rng.below(en_anchor.len())]);
        s.extend((0..rng.below(39)).map(|_| en_pool[rng.below(en_pool.len())]));
        assert_eq!(t.convert(&t.convert(&s, Direction::ToRu), Direction::ToEn), s);
        let mut s = String::new();
        s.push(ru_anchor[rng.below(ru_anchor.len())]);
        s.extend((0..rng.below(39)).map(|_| ru_pool[rng.below(ru_pool.len())]));
        assert_eq!(t.convert(&t.convert(&s, Direction::ToEn), Direction::ToRu), s);
    }
}
#[cfg(windows)]
#[test]
#[ignore = "кросс-чек с ОС: cargo test -- --ignored"]
fn системная_таблица_согласована_со_встроенной() {
    let sys = crate::win::build_from_system().expect("нужны EN и RU");
    let b = LayoutTable::builtin_ru_en();
    for (a, bb) in &b.en_to_ru { assert_eq!(sys.en_to_ru.get(a), Some(bb)); }
    for (a, bb) in &b.ru_to_en { assert_eq!(sys.ru_to_en.get(a), Some(bb)); }
}