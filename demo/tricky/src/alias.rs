//! `type Word = u64;`: what a number is, is only said somewhere else.
use std::collections::HashMap;
pub type Word = u64; pub type Small = u8; pub type Large = u128; pub type Half = f32; pub type Row = [Word; 2]; pub type Same = Word;
pub mod inner { pub type Code = u16; #[derive(Debug, Clone, PartialEq)] pub struct Mark { pub code: Code, pub row: [Code; 2], pub some: Option<Code> } #[derive(Debug, PartialEq)] pub struct Pair(pub Code, pub super::Large); pub fn flip(c: Code) -> Code { !c } }
pub const TABLE: [Word; 2] = [0x1F83D9ABFB41BD6B, 5]; pub const ONE: Word = 0x1F83D9ABFB41BD6B; pub static ROWS: [Row; 1] = [[7, 0x1F83D9ABFB41BD6B]]; pub const TINY: Small = 7; pub const WIDE: Large = 1;
pub fn flipped() -> (Row, Word, Word, Small, Large) { let mut v: Row = [0; 2]; v[1] = TABLE[0]; v[1] = !v[1]; let mut w = ONE; w = !w; (v, w, !ROWS[0][1], !TINY, WIDE << 100) }
pub fn local() -> (Small, Word, Half, Same) { let a: Small = 200; let b: Word = 1; let c: Half = 0.1; let d: Same = 3; (a.wrapping_add(100), b.rotate_right(1), c * 3.0, d.wrapping_sub(4)) }
pub fn given(a: Small, n: Word) -> Small { a.wrapping_mul(3) ^ n.leading_zeros() as Small }
pub fn gives(a: bool) -> Word { if a { 1 } else { 0x1_0000_0000 } }
pub fn others() -> (inner::Mark, u16, u16, inner::Pair) { let mut m = inner::Mark { code: 1, row: [2, 3], some: Some(4) }; m.code = !m.code; m.row[1] = m.row[1].wrapping_sub(5); let x = m.some.map_or(0, |c| c.swap_bytes()); let mut p = inner::Pair(9, 1); p.0 = !p.0; p.1 <<= 90; (m, x, inner::flip(1), p) }
pub fn read(s: &str) -> (Option<Small>, Word, Word) { (s.parse::<Small>().ok(), s.chars().map(|c| c as Word).sum::<Word>(), Word::MAX - Word::from(Small::MAX)) }
pub fn hashed(l: &[u8]) -> Word { let mut h: Word = 0xcbf29ce484222325; for b in l { h ^= *b as Word; h = h.wrapping_mul(0x100000001b3); } h }
pub fn counted(l: &[Word]) -> HashMap<Small, Word> { let mut m: HashMap<Small, Word> = HashMap::new(); for x in l { *m.entry(*x as Small).or_default() += !0 - x; } m }
pub fn cleared(l: &mut [Word; 2], bit: u8) -> Word { l[1] &= !(1 << bit); l[0] |= 1 << (bit + 20); !(1 << bit) & l[0] ^ !0 }
pub fn default() -> (Word, Large, Half) { (Word::default(), Default::default(), Half::default()) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn flips() { assert_eq!(flipped(), ([0, 16175846103906665108], 16175846103906665108, 16175846103906665108, 248, 1 << 100)); assert_eq!(local(), (44, 1 << 63, 0.3, u64::MAX)); assert_eq!((given(100, 1), gives(true), gives(false)), (19, 1, 1 << 32)); }
    #[test] fn elsewhere() { assert_eq!(others(), (inner::Mark { code: 65534, row: [2, 65534], some: Some(4) }, 1024, 65534, inner::Pair(65526, 1 << 90))); assert_eq!(read("77"), (Some(77), 110, u64::MAX - 255)); assert_eq!(read("777").0, None); }
    #[test] fn calculated() { assert_eq!(hashed(b"alias"), 5805738858870359735); let m = counted(&[1, 258]); assert_eq!((m.len(), m[&1], m[&2]), (2, u64::MAX - 1, u64::MAX - 258)); assert_eq!(default(), (0, 0, 0.0)); let mut l = [3, !0]; assert_eq!((cleared(&mut l, 40), l), (!(3 | 1 << 60), [3 | 1 << 60, !0 ^ 1 << 40])); }
}
