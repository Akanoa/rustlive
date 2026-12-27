//! Written by `open.py`: functions with type parameters.
#![allow(warnings)]
use crate::kinds::*; use std::io::{Read as _, BufRead as _};

pub struct Upper(pub String);
impl fmt::Write for Upper { fn write_str(&mut self, s: &str) -> fmt::Result { self.0.push_str(&s.to_uppercase()); Ok(()) } }
pub struct Has<X> { pub x: X, pub n: i32 }
#[derive(Debug, Clone, PartialEq, PartialOrd)] pub struct Stack<T> { pub items: Vec<T>, pub top: usize }
#[derive(Debug, Clone)] pub struct Table<T> { pub map: BTreeMap<String, T>, pub last: Option<Box<T>> }
#[derive(Debug, Clone, PartialEq)] pub struct Only<T>(pub T);
pub mod far { #[derive(Debug, Clone, Copy)] pub struct Far<T> { pub at: T, pub on: bool } }
pub trait Fnk { fn stop(&self) -> bool; } pub struct Nix; impl Fnk for Nix { fn stop(&self) -> bool { false } }
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)] pub struct Add2(pub i32);
impl std::ops::Add for Add2 { type Output = Add2; fn add(self, o: Add2) -> Add2 { Add2(self.0 + o.0 + 100) } }
impl std::ops::Neg for Add2 { type Output = Add2; fn neg(self) -> Add2 { Add2(1000 - self.0) } }
#[derive(Debug, Clone, PartialEq)] pub enum Val { Nil, Yes(bool), Num(i64), Text(String), List(Vec<Val>) }
impl Val { pub fn size(&self) -> usize { match self { Val::List(l) => l.len(), Val::Text(s) => s.len(), _ => 1 } } }
macro_rules! nums { ($($t:ty)*) => { $(impl From<$t> for Val { fn from(n: $t) -> Val { Val::Num(n as i64) } })* } }
nums!(i32 u8 i64);
impl From<bool> for Val { fn from(b: bool) -> Val { Val::Yes(b) } }
impl From<&str> for Val { fn from(s: &str) -> Val { Val::Text(s.to_string()) } }
impl From<String> for Val { fn from(s: String) -> Val { Val::Text(s) } }
impl From<Own> for Val { fn from(o: Own) -> Val { Val::List(vec![o.n.into(), o.s.into()]) } }
impl<X: Into<Val>> From<Option<X>> for Val { fn from(x: Option<X>) -> Val { x.map_or(Val::Nil, Into::into) } }
impl<X: Into<Val>> From<Vec<X>> for Val { fn from(l: Vec<X>) -> Val { l.into_iter().collect() } }
impl<X: Into<Val>> FromIterator<X> for Val { fn from_iter<I: IntoIterator<Item = X>>(i: I) -> Val { Val::List(i.into_iter().map(Into::into).collect()) } }
pub trait Area { fn area(&self) -> i64; fn name(&self) -> String; fn twice(&self) -> i64 { self.area() * 2 } }
impl Area for Own { fn area(&self) -> i64 { self.n } fn name(&self) -> String { self.s.clone() } }
impl Area for Pair { fn area(&self) -> i64 { self.0 as i64 * self.1 as i64 } fn name(&self) -> String { "pair".to_string() } fn twice(&self) -> i64 { -1 } }
impl Area for i32 { fn area(&self) -> i64 { *self as i64 } fn name(&self) -> String { "int".to_string() } }
impl Area for String { fn area(&self) -> i64 { self.len() as i64 } fn name(&self) -> String { self.to_uppercase() } }
impl<A: Area + ?Sized> Area for &A { fn area(&self) -> i64 { (**self).area() } fn name(&self) -> String { format!("&{}", (**self).name()) } }
impl<A: Area + ?Sized> Area for Box<A> { fn area(&self) -> i64 { (**self).area() } fn name(&self) -> String { format!("box {}", (**self).name()) } }
impl<A: Area> Area for Vec<A> { fn area(&self) -> i64 { self.iter().map(|a| a.area()).sum() } fn name(&self) -> String { "many".to_string() } }
pub trait Loud { fn loud(&self) -> String; }
impl<T: fmt::Display> Loud for T { fn loud(&self) -> String { format!("{self}!") } }
pub struct OFw<W> { pub out: W, pub n: usize }
pub struct OIw<W> { pub out: W, pub n: usize }
pub struct OIr<W> { pub out: W, pub n: usize }
pub struct OBr<W> { pub out: W, pub n: usize }
pub trait Sfw<'a>: Sized { fn fw_write_w_1_a_12_tr(self) -> fmt::Result; fn fw_write_w_if_1_1_2_yes_else_no_i_42_tr(self) -> bool; }
pub trait Siw<'a>: Sized { fn iw_w_write_all_é_as_bytes_writeln_72_tr(self) -> std::io::Result<()>; }
pub trait Sir<'a>: Sized { fn ir_let_mut_b_0u8_2_let_n_w_read_m_102_tr(self) -> std::io::Result<(usize, u8)>; }
impl<'a, W: fmt::Write> Sfw<'a> for &'a mut OFw<W> {
    fn fw_write_w_1_a_12_tr(self) -> fmt::Result { write!(self.out, "{}-{:?}", 1, "a") }
    fn fw_write_w_if_1_1_2_yes_else_no_i_42_tr(self) -> bool { write!(self.out, "{}", if 1 + 1 == 2 { "yes" } else { "no" }).is_ok() }
}
impl<'a, W: std::io::Write> Siw<'a> for &'a mut OIw<W> {
    fn iw_w_write_all_é_as_bytes_writeln_72_tr(self) -> std::io::Result<()> { { self.out.write_all("é".as_bytes())?; writeln!(self.out, "{:03}", 7)?; self.out.flush()?; Ok(()) } }
}
impl<'a, W: std::io::Read> Sir<'a> for &'a mut OIr<W> {
    fn ir_let_mut_b_0u8_2_let_n_w_read_m_102_tr(self) -> std::io::Result<(usize, u8)> { { let mut b = [0u8; 2]; let n = self.out.read(&mut b)?; Ok((n, b[0])) } }
}
pub fn fw_w_write_str_ab_0_own<W: fmt::Write>(mut w: W) -> fmt::Result { w.write_str("ab") }
pub fn fw_w_write_char_x_6_impl(w: &mut impl fmt::Write) -> fmt::Result { w.write_char('x') }
pub fn fw_write_w_1_a_12_ref<W: fmt::Write>(w: &mut W) -> fmt::Result { write!(w, "{}-{:?}", 1, "a") }
impl<W: fmt::Write> OFw<W> { pub fn fw_writeln_w_18_in(&mut self) -> fmt::Result { self.n += 1; writeln!(self.out) } }
pub fn fw_w_write_str_a_w_write_char_b_w_24_dyn(w: &mut dyn fmt::Write) -> fmt::Result { { w.write_str("a")?; w.write_char('b')?; writeln!(w, "{:>4}", 7)?; Ok(()) } }
pub fn fw_for_i_in_0_3_if_i_0_let___w_wr_30_own<W: fmt::Write>(mut w: W) { { for i in 0..3 { if i > 0 { let _ = w.write_str(", "); } let _ = write!(w, "{i}"); } } }
pub fn fw_let_s_string_from_xy_w_write_s_36_impl(w: &mut impl fmt::Write) -> Result<(), usize> { { let s = String::from("xy"); w.write_str(&s).map_err(|_| s.len()) } }
pub fn fw_write_w_if_1_1_2_yes_else_no_i_42_ref<W: fmt::Write>(w: &mut W) -> bool { write!(w, "{}", if 1 + 1 == 2 { "yes" } else { "no" }).is_ok() }
impl<W: std::io::Write> OIw<W> { pub fn iw_w_write_all_b_ab_is_ok_48_in(&mut self) -> bool { self.n += 1; self.out.write_all(b"ab").is_ok() } }
pub fn iw_w_write_1_2_3_unwrap_54_dyn(w: &mut dyn std::io::Write) -> usize { w.write(&[1, 2, 3]).unwrap() }
pub fn iw_write_w_1_a_is_ok_60_own<W: std::io::Write>(mut w: W) -> bool { write!(w, "{}-{:?}", 1, "a").is_ok() }
pub fn iw_w_flush_is_ok_66_impl(w: &mut impl std::io::Write) -> bool { w.flush().is_ok() }
pub fn iw_w_write_all_é_as_bytes_writeln_72_ref<W: std::io::Write>(w: &mut W) -> std::io::Result<()> { { w.write_all("é".as_bytes())?; writeln!(w, "{:03}", 7)?; w.flush()?; Ok(()) } }
impl<W: std::io::Write> OIw<W> { pub fn iw_let_mut_n_0_for_l_in_a_bc_w_wr_78_in(&mut self) -> usize { self.n += 1; { let mut n = 0; for l in ["a", "bc"] { self.out.write_all(l.as_bytes()).unwrap(); n += l.len(); } n } } }
pub fn ir_let_mut_s_string_new_w_read_to_84_dyn(w: &mut dyn std::io::Read) -> String { { let mut s = String::new(); w.read_to_string(&mut s).unwrap(); s } }
pub fn ir_let_mut_b_0u8_3_w_read_exact_m_90_own<W: std::io::Read>(mut w: W) -> [u8; 3] { { let mut b = [0u8; 3]; w.read_exact(&mut b).unwrap(); b } }
pub fn ir_let_mut_b_vec_let_n_w_read_to__96_impl(w: &mut impl std::io::Read) -> (Vec<u8>, usize) { { let mut b = vec![]; let n = w.read_to_end(&mut b).unwrap(); (b, n) } }
pub fn ir_let_mut_b_0u8_2_let_n_w_read_m_102_ref<W: std::io::Read>(w: &mut W) -> std::io::Result<(usize, u8)> { { let mut b = [0u8; 2]; let n = w.read(&mut b)?; Ok((n, b[0])) } }
impl<W: std::io::BufRead> OBr<W> { pub fn br_let_mut_s_string_new_let_n_w_r_108_in(&mut self) -> (String, usize) { self.n += 1; { let mut s = String::new(); let n = self.out.read_line(&mut s).unwrap(); (s, n) } } }
pub fn br_let_mut_b_vec_w_read_until_b_b_114_dyn(w: &mut dyn std::io::BufRead) -> Vec<u8> { { let mut b = vec![]; w.read_until(b'b', &mut b).unwrap(); b } }
pub fn br_let_mut_l_vec_loop_let_mut_s_s_120_own<W: std::io::BufRead>(mut w: W) -> Vec<String> { { let mut l = vec![]; loop { let mut s = String::new(); if w.read_line(&mut s).unwrap() == 0 { break; } l.push(s.trim().to_string()); } l } }
pub fn istr_x_into_126_impl(m: i32, x: impl Into<String>) -> String { x.into() }
pub fn istr_some_x_into_132_own<X: Into<String>>(x: X) -> Option<String> { Some(x.into()) }
impl<X: Into<String>> Has<X> { pub fn istr_let_mut_l_vec_a_to_string_l_pu_135_in(self) -> Vec<String> { { let mut l = vec!["a".to_string()]; l.push(self.x.into()); l } } }
pub fn istr_format_x_into_141_impl(m: i32, x: impl Into<String>) -> String { format!("{}!", x.into()) }
pub fn ii64_x_into_147_own<X: Into<i64>>(x: X) -> i64 { x.into() }
impl<X: Into<i64>> Has<X> { pub fn ii64_x_into_1_150_in(self) -> i64 { self.x.into() + 1 } }
pub fn ii64_format_x_into_156_impl(m: i32, x: impl Into<i64>) -> String { format!("{}", x.into()) }
pub fn ii64_x_into_checked_pow_2_162_own<X: Into<i64>>(x: X) -> Option<i64> { x.into().checked_pow(2) }
impl<X: Into<f64>> Has<X> { pub fn if64_x_into_165_in(self) -> f64 { self.x.into() } }
pub fn if64_format_x_into_171_impl(m: i32, x: impl Into<f64>) -> String { format!("{:?}", x.into()) }
pub fn ival_some_x_into_177_own<X: Into<Val>>(x: X) -> Option<Val> { Some(x.into()) }
impl<X: Into<Val>> Has<X> { pub fn ival_let_mut_m_btreemap_new_m_inser_180_in(self) -> BTreeMap<i32, Val> { { let mut m = BTreeMap::new(); m.insert(1, self.x.into()); m } } }
pub fn ival_box_new_x_into_186_impl(m: i32, x: impl Into<Val>) -> Box<Val> { Box::new(x.into()) }
pub fn ival_x_into_size_192_own<X: Into<Val>>(x: X) -> usize { x.into().size() }
impl<X: Into<PathBuf>> Has<X> { pub fn ipath_x_into_195_in(self) -> PathBuf { self.x.into() } }
pub fn ierr_x_into_to_string_201_impl(m: i32, x: impl Into<Box<dyn std::error::Error>>) -> String { x.into().to_string() }
pub fn iopt_x_into_207_own<X: Into<Option<i32>>>(x: X) -> Option<i32> { x.into() }
impl<X: Into<Option<i32>>> Has<X> { pub fn iopt_x_into_unwrap_or_9_210_in(self) -> i32 { self.x.into().unwrap_or(9) } }
pub fn ibytes_x_into_len_216_impl(m: i32, x: impl Into<Vec<u8>>) -> usize { x.into().len() }
pub fn iarc_x_into_len_222_own<X: Into<Arc<str>>>(x: X) -> usize { x.into().len() }
impl<X: TryInto<u8>> Has<X> { pub fn tryi_x_try_into_ok_225_in(self) -> Option<u8> { self.x.try_into().ok() } }
pub fn tryi_x_try_into_unwrap_or_1_231_impl(m: i32, x: impl TryInto<u8>) -> u8 { x.try_into().unwrap_or(1) }
impl<X: AsRef<str>> Has<X> { pub fn astr_x_as_ref_len_234_seen(&self) -> usize { self.x.as_ref().len() } }
pub fn astr_x_as_ref_ab_242_own<X: AsRef<str>>(x: X) -> bool { x.as_ref() == "ab" }
pub fn astr_format_x_as_ref_246_impl(m: i32, x: impl AsRef<str>) -> String { format!("{}!", x.as_ref()) }
pub fn astr_x_as_ref_chars_rev_collect_str_250_ref<X: AsRef<str>>(x: &X) -> String { x.as_ref().chars().rev().collect::<String>() }
impl<X: AsRef<str>> Has<X> { pub fn astr_let_s_x_as_ref_s_starts_with_a_254_seen(&self) -> bool { { let s = self.x.as_ref(); s.starts_with('a') } } }
pub fn astr_x_as_ref_parse_i32_is_err_262_own<X: AsRef<str>>(x: X) -> bool { x.as_ref().parse::<i32>().is_err() }
pub fn apath_x_as_ref_to_path_buf_266_impl(m: i32, x: impl AsRef<Path>) -> PathBuf { x.as_ref().to_path_buf() }
pub fn apath_x_as_ref_join_c_270_ref<X: AsRef<Path>>(x: &X) -> PathBuf { x.as_ref().join("c") }
impl<X: AsRef<Path>> Has<X> { pub fn apath_x_as_ref_exists_274_seen(&self) -> bool { self.x.as_ref().exists() } }
pub fn apath_x_as_ref_extension_is_some_282_own<X: AsRef<Path>>(x: X) -> bool { x.as_ref().extension().is_some() }
pub fn apath_std_fs_read_to_string_x_is_err_286_impl(m: i32, x: impl AsRef<Path>) -> bool { std::fs::read_to_string(&x).is_err() }
pub fn apath_std_fs_read_to_string_x_as_ref_290_ref<X: AsRef<Path>>(x: &X) -> bool { std::fs::read_to_string(x.as_ref()).is_err() }
pub fn abytes_x_as_ref_0_297_own<X: AsRef<[u8]>>(x: X) -> u8 { x.as_ref()[0] }
impl<X: AsRef<[u8]>> Has<X> { pub fn abytes_x_as_ref_to_vec_300_seen(&self) -> Vec<u8> { self.x.as_ref().to_vec() } }
pub fn abytes_x_as_ref_first_copied_306_ref<X: AsRef<[u8]>>(x: &X) -> Option<u8> { x.as_ref().first().copied() }
pub fn alist_x_as_ref_iter_map_o_o_n_sum_i6_312_own<X: AsRef<[Own]>>(x: X) -> i64 { x.as_ref().iter().map(|o| o.n).sum::<i64>() }
impl<X: AsRef<[Own]>> Has<X> { pub fn alist_x_as_ref_first_cloned_315_seen(&self) -> Option<Own> { self.x.as_ref().first().cloned() } }
pub fn dstr_x_len_322_own<X: std::ops::Deref<Target = str>>(x: X) -> usize { x.len() }
pub fn dstr_x_ab_326_ref<X: std::ops::Deref<Target = str>>(x: &X) -> bool { &**x == "ab" }
impl<X: fmt::Display> Has<X> { pub fn show_x_to_string_328_seen(&self) -> String { self.x.to_string() } }
pub fn show_format_6_x_336_impl(m: i32, x: impl fmt::Display) -> String { format!("[{:>6}]", x) }
pub fn show_x_to_string_len_342_own<X: fmt::Display>(x: X) -> usize { x.to_string().len() }
pub fn show_let_mut_s_string_new_s_push_st_345_ref<X: fmt::Display>(x: &X) -> String { { let mut s = String::new(); s.push_str(&x.to_string()); s.push_str(&format!("{x}")); s } }
pub fn dbg_format_x_351_impl(m: i32, x: impl fmt::Debug) -> String { format!("{x:?}") }
pub fn dbg_let_l_vec_x_format_l_357_own<X: fmt::Debug>(x: X) -> String { { let l = vec![x]; format!("{l:?}") } }
pub fn cln_let_l_vec_x_clone_x_clone_form_362_own<X: Clone + fmt::Debug>(x: X) -> String { { let l = vec![x.clone(), x.clone()]; format!("{l:?} {}", l.len()) } }
impl<X: Clone + fmt::Debug> Has<X> { pub fn cln_format_some_x_clone_365_seen(&self) -> String { format!("{:?}", Some(self.x.clone())) } }
impl<X: Area> Has<X> { pub fn trait_x_area_368_seen(&self) -> i64 { self.x.area() } }
impl<X: Area> Has<X> { pub fn trait_x_area_1_373_seen(&self) -> i64 { self.x.area() + 1 } }
impl<X: Area> Has<X> { pub fn trait_x_name_378_seen(&self) -> String { self.x.name() } }
impl<X: Area> Has<X> { pub fn trait_x_twice_383_seen(&self) -> i64 { self.x.twice() } }
impl<X: Area> Has<X> { pub fn trait_format_x_name_x_area_388_seen(&self) -> String { format!("{} {}", self.x.name(), self.x.area()) } }
pub fn loud_x_loud_len_396_ref<X: Loud>(x: &X) -> usize { x.loud().len() }
pub fn ord_let_mut_l_vec_x_clone_x_l_sort_407_own<X: Ord + Clone + fmt::Debug>(x: X) -> String { { let mut l = vec![x.clone(), x]; l.sort(); format!("{l:?}") } }
pub fn eq_vec_x_contains_x_411_ref<X: PartialEq + fmt::Debug>(x: &X) -> bool { vec![&x].contains(&&x) }
impl<T> Stack<T> { pub fn m_self_items_get_i_417(&self, i: usize) -> Option<&T> { self.items.get(i) } }
impl<T> Stack<T> { pub fn m_let_x_self_items_pop_self_top__422(&mut self) -> Option<T> { { let x = self.items.pop()?; self.top -= 1; Some(x) } } }
impl<T> Stack<T> { pub fn m_self_items_clear_427(&mut self) { self.items.clear(); } }
impl<T> Stack<T> { pub fn m_match_self_items_first_mut_som_432(&mut self, x: T) { match self.items.first_mut() { Some(y) => *y = x, None => self.items.push(x) } } }
impl<T> Stack<T> { pub fn m_stack_top_0_self_437(self) -> Stack<T> { Stack { top: 0, ..self } } }
impl<T: Clone> Stack<T> { pub fn m_self_items_clone_442(&self) -> Vec<T> { self.items.clone() } }
impl<T: PartialEq> Stack<T> { pub fn m_self_items_contains_x_447(&self, x: &T) -> bool { self.items.contains(x) } }
impl<T: Ord + Clone> Stack<T> { pub fn m_let_mut_a_self_items_clone_a_s_452(&self) -> Vec<T> { { let mut a = self.items.clone(); a.sort(); a.dedup(); a } } }
impl<T> Table<T> { pub fn m_self_map_get_k_457(&self, k: &str) -> Option<&T> { self.map.get(k) } }
impl<T> Table<T> { pub fn m_self_map_insert_k_x_462(&mut self, k: String,x: T) -> Option<T> { self.map.insert(k, x) } }
impl<T> Table<T> { pub fn m_self_last_take_map_b_b_467(&mut self) -> Option<T> { self.last.take().map(|b| *b) } }
impl<T: Default> Table<T> { pub fn m_self_map_entry_k_or_default_472(&mut self, k: String) { { self.map.entry(k).or_default(); } } }
impl<T> Only<T> { pub fn m_self_0_x_477(&mut self, x: T) { self.0 = x; } }
impl<T> Only<T> { pub fn m_only_only_self_0_482(self) -> Only<Only<T>> { Only(Only(self.0)) } }
impl Only<i32> { pub fn join(self, o: Only<i32>) -> Only<i32> { Only(self.0 + o.0) } }
impl Only<String> { pub fn join(self, o: Only<String>) -> Only<String> { Only(self.0 + &o.0) } }
impl far::Far<String> { pub fn meet<K: Fnk>(self, o: far::Far<String>, k: &K) -> Result<far::Far<String>, String> { if k.stop() { return Err("stop".to_string()); } let (a, b) = (Only(self.at), Only(o.at)); Ok(far::Far { at: a.join(b).0, on: self.on && o.on }) } }
impl Only<Own> { pub fn join(self, o: Only<Own>) -> Only<Own> { Only(Own::new(self.0.n + o.0.n, "sum")) } }
impl<A, B> far::Far<(A, B)> { pub fn pair(self) -> (far::Far<A>, far::Far<B>) { (far::Far { at: self.at.0, on: self.on }, far::Far { at: self.at.1, on: self.on }) } }
pub fn from_all<X: Into<Val>>(l: Vec<X>) -> Vec<Val> { l.into_iter().map(Into::into).collect() }
pub fn biggest<T: PartialOrd + Copy>(l: &[T]) -> Option<T> { let mut m = *l.first()?; for &x in l { if x > m { m = x; } } Some(m) }
pub fn run(t: &mut Told) {
    t.one("g0::fw_w_write_str_ab_0_own [String]", || { let mut v: String = String::from("s"); let r = format!("{:?}", fw_w_write_str_ab_0_own(v)); r });
    t.one("g0::fw_w_write_str_ab_0_own [mutString]", || { let mut v: &mut String = Box::leak(Box::new(String::from("s"))); let r = format!("{:?}", fw_w_write_str_ab_0_own(v)); r });
    t.one("g0::fw_w_write_str_ab_0_own [dyn]", || { let mut v: &mut dyn fmt::Write = Box::leak(Box::new(String::from("s"))) as &mut dyn fmt::Write; let r = format!("{:?}", fw_w_write_str_ab_0_own(v)); r });
    t.one("g0::fw_w_write_str_ab_0_own [Upper]", || { let mut v: Upper = Upper("s".to_string()); let r = format!("{:?}", fw_w_write_str_ab_0_own(v)); r });
    t.one("g0::fw_w_write_char_x_6_impl [String]", || { let mut v: String = String::from("s"); let r = format!("{:?}", fw_w_write_char_x_6_impl(&mut v)); r + &format!(" | {:?}", v) });
    t.one("g0::fw_w_write_char_x_6_impl [mutString]", || { let mut v: &mut String = Box::leak(Box::new(String::from("s"))); let r = format!("{:?}", fw_w_write_char_x_6_impl(&mut v)); r + &format!(" | {:?}", v) });
    t.one("g0::fw_write_w_1_a_12_ref [String]", || { let mut v: String = String::from("s"); let r = format!("{:?}", fw_write_w_1_a_12_ref(&mut v)); r + &format!(" | {:?}", v) });
    t.one("g0::fw_write_w_1_a_12_ref [mutString]", || { let mut v: &mut String = Box::leak(Box::new(String::from("s"))); let r = format!("{:?}", fw_write_w_1_a_12_ref(&mut v)); r + &format!(" | {:?}", v) });
    t.one("g0::fw_write_w_1_a_12_ref [dyn]", || { let mut v: &mut dyn fmt::Write = Box::leak(Box::new(String::from("s"))) as &mut dyn fmt::Write; let r = format!("{:?}", fw_write_w_1_a_12_ref(&mut v)); r });
    t.one("g0::fw_write_w_1_a_12_ref [Upper]", || { let mut v: Upper = Upper("s".to_string()); let r = format!("{:?}", fw_write_w_1_a_12_ref(&mut v)); r + &format!(" | {:?}", v.0) });
    t.one("g0::OFw::fw_write_w_1_a_12_tr [String]", || { let mut v = OFw { out: { let v: String = String::from("s"); v }, n: 1 }; let r = format!("{:?}", (&mut v).fw_write_w_1_a_12_tr()); r + &format!(" | {:?}", v.out) });
    t.one("g0::OFw::fw_write_w_1_a_12_tr [mutString]", || { let mut v = OFw { out: { let v: &mut String = Box::leak(Box::new(String::from("s"))); v }, n: 1 }; let r = format!("{:?}", (&mut v).fw_write_w_1_a_12_tr()); r + &format!(" | {:?}", v.out) });
    t.one("g0::OFw::fw_write_w_1_a_12_tr [dyn]", || { let mut v = OFw { out: { let v: &mut dyn fmt::Write = Box::leak(Box::new(String::from("s"))) as &mut dyn fmt::Write; v }, n: 1 }; let r = format!("{:?}", (&mut v).fw_write_w_1_a_12_tr()); r });
    t.one("g0::OFw::fw_writeln_w_18_in [String]", || { let mut v = OFw { out: { let v: String = String::from("s"); v }, n: 1 }; let r = format!("{:?}", v.fw_writeln_w_18_in()); r + &format!(" | {:?}", v.n) + &format!(" | {:?}", v.out) });
    t.one("g0::OFw::fw_writeln_w_18_in [mutString]", || { let mut v = OFw { out: { let v: &mut String = Box::leak(Box::new(String::from("s"))); v }, n: 1 }; let r = format!("{:?}", v.fw_writeln_w_18_in()); r + &format!(" | {:?}", v.n) + &format!(" | {:?}", v.out) });
    t.one("g0::OFw::fw_writeln_w_18_in [dyn]", || { let mut v = OFw { out: { let v: &mut dyn fmt::Write = Box::leak(Box::new(String::from("s"))) as &mut dyn fmt::Write; v }, n: 1 }; let r = format!("{:?}", v.fw_writeln_w_18_in()); r + &format!(" | {:?}", v.n) });
    t.one("g0::OFw::fw_writeln_w_18_in [Upper]", || { let mut v = OFw { out: { let v: Upper = Upper("s".to_string()); v }, n: 1 }; let r = format!("{:?}", v.fw_writeln_w_18_in()); r + &format!(" | {:?}", v.n) + &format!(" | {:?}", v.out.0) });
    t.one("g0::fw_w_write_str_a_w_write_char_b_w_24_dyn [String]", || { let mut v: String = String::from("s"); let r = format!("{:?}", fw_w_write_str_a_w_write_char_b_w_24_dyn(&mut v)); r + &format!(" | {:?}", v) });
    t.one("g0::fw_w_write_str_a_w_write_char_b_w_24_dyn [mutString]", || { let mut v: &mut String = Box::leak(Box::new(String::from("s"))); let r = format!("{:?}", fw_w_write_str_a_w_write_char_b_w_24_dyn(&mut v)); r + &format!(" | {:?}", v) });
    t.one("g0::fw_w_write_str_a_w_write_char_b_w_24_dyn [dyn]", || { let mut v: &mut dyn fmt::Write = Box::leak(Box::new(String::from("s"))) as &mut dyn fmt::Write; let r = format!("{:?}", fw_w_write_str_a_w_write_char_b_w_24_dyn(&mut v)); r });
    t.one("g0::fw_w_write_str_a_w_write_char_b_w_24_dyn [Upper]", || { let mut v: Upper = Upper("s".to_string()); let r = format!("{:?}", fw_w_write_str_a_w_write_char_b_w_24_dyn(&mut v)); r + &format!(" | {:?}", v.0) });
    t.one("g0::fw_for_i_in_0_3_if_i_0_let___w_wr_30_own [String]", || { let mut v: String = String::from("s"); let r = format!("{:?}", fw_for_i_in_0_3_if_i_0_let___w_wr_30_own(v)); r });
    t.one("g0::fw_for_i_in_0_3_if_i_0_let___w_wr_30_own [mutString]", || { let mut v: &mut String = Box::leak(Box::new(String::from("s"))); let r = format!("{:?}", fw_for_i_in_0_3_if_i_0_let___w_wr_30_own(v)); r });
    t.one("g0::fw_for_i_in_0_3_if_i_0_let___w_wr_30_own [dyn]", || { let mut v: &mut dyn fmt::Write = Box::leak(Box::new(String::from("s"))) as &mut dyn fmt::Write; let r = format!("{:?}", fw_for_i_in_0_3_if_i_0_let___w_wr_30_own(v)); r });
    t.one("g0::fw_for_i_in_0_3_if_i_0_let___w_wr_30_own [Upper]", || { let mut v: Upper = Upper("s".to_string()); let r = format!("{:?}", fw_for_i_in_0_3_if_i_0_let___w_wr_30_own(v)); r });
    t.one("g0::fw_let_s_string_from_xy_w_write_s_36_impl [String]", || { let mut v: String = String::from("s"); let r = format!("{:?}", fw_let_s_string_from_xy_w_write_s_36_impl(&mut v)); r + &format!(" | {:?}", v) });
    t.one("g0::fw_let_s_string_from_xy_w_write_s_36_impl [mutString]", || { let mut v: &mut String = Box::leak(Box::new(String::from("s"))); let r = format!("{:?}", fw_let_s_string_from_xy_w_write_s_36_impl(&mut v)); r + &format!(" | {:?}", v) });
    t.one("g0::fw_write_w_if_1_1_2_yes_else_no_i_42_ref [String]", || { let mut v: String = String::from("s"); let r = format!("{:?}", fw_write_w_if_1_1_2_yes_else_no_i_42_ref(&mut v)); r + &format!(" | {:?}", v) });
    t.one("g0::fw_write_w_if_1_1_2_yes_else_no_i_42_ref [mutString]", || { let mut v: &mut String = Box::leak(Box::new(String::from("s"))); let r = format!("{:?}", fw_write_w_if_1_1_2_yes_else_no_i_42_ref(&mut v)); r + &format!(" | {:?}", v) });
    t.one("g0::fw_write_w_if_1_1_2_yes_else_no_i_42_ref [dyn]", || { let mut v: &mut dyn fmt::Write = Box::leak(Box::new(String::from("s"))) as &mut dyn fmt::Write; let r = format!("{:?}", fw_write_w_if_1_1_2_yes_else_no_i_42_ref(&mut v)); r });
    t.one("g0::fw_write_w_if_1_1_2_yes_else_no_i_42_ref [Upper]", || { let mut v: Upper = Upper("s".to_string()); let r = format!("{:?}", fw_write_w_if_1_1_2_yes_else_no_i_42_ref(&mut v)); r + &format!(" | {:?}", v.0) });
    t.one("g0::OFw::fw_write_w_if_1_1_2_yes_else_no_i_42_tr [String]", || { let mut v = OFw { out: { let v: String = String::from("s"); v }, n: 1 }; let r = format!("{:?}", (&mut v).fw_write_w_if_1_1_2_yes_else_no_i_42_tr()); r + &format!(" | {:?}", v.out) });
    t.one("g0::OFw::fw_write_w_if_1_1_2_yes_else_no_i_42_tr [mutString]", || { let mut v = OFw { out: { let v: &mut String = Box::leak(Box::new(String::from("s"))); v }, n: 1 }; let r = format!("{:?}", (&mut v).fw_write_w_if_1_1_2_yes_else_no_i_42_tr()); r + &format!(" | {:?}", v.out) });
    t.one("g0::OFw::fw_write_w_if_1_1_2_yes_else_no_i_42_tr [dyn]", || { let mut v = OFw { out: { let v: &mut dyn fmt::Write = Box::leak(Box::new(String::from("s"))) as &mut dyn fmt::Write; v }, n: 1 }; let r = format!("{:?}", (&mut v).fw_write_w_if_1_1_2_yes_else_no_i_42_tr()); r });
    t.one("g0::OIw::iw_w_write_all_b_ab_is_ok_48_in [Vec]", || { let mut v = OIw { out: { let v: Vec<u8> = vec![9]; v }, n: 1 }; let r = format!("{:?}", v.iw_w_write_all_b_ab_is_ok_48_in()); r + &format!(" | {:?}", v.n) + &format!(" | {:?}", v.out) });
    t.one("g0::OIw::iw_w_write_all_b_ab_is_ok_48_in [mutVec]", || { let mut v = OIw { out: { let v: &mut Vec<u8> = Box::leak(Box::new(vec![9])); v }, n: 1 }; let r = format!("{:?}", v.iw_w_write_all_b_ab_is_ok_48_in()); r + &format!(" | {:?}", v.n) + &format!(" | {:?}", v.out) });
    t.one("g0::OIw::iw_w_write_all_b_ab_is_ok_48_in [Cursor]", || { let mut v = OIw { out: { let v: std::io::Cursor<Vec<u8>> = std::io::Cursor::new(vec![9]); v }, n: 1 }; let r = format!("{:?}", v.iw_w_write_all_b_ab_is_ok_48_in()); r + &format!(" | {:?}", v.n) + &format!(" | {:?}", v.out) });
    t.one("g0::OIw::iw_w_write_all_b_ab_is_ok_48_in [Buf]", || { let mut v = OIw { out: { let v: std::io::BufWriter<Vec<u8>> = std::io::BufWriter::new(vec![]); v }, n: 1 }; let r = format!("{:?}", v.iw_w_write_all_b_ab_is_ok_48_in()); r + &format!(" | {:?}", v.n) + &format!(" | {:?}", v.out) });
    t.one("g0::OIw::iw_w_write_all_b_ab_is_ok_48_in [Box]", || { let mut v = OIw { out: { let v: Box<dyn std::io::Write> = Box::new(std::io::sink()); v }, n: 1 }; let r = format!("{:?}", v.iw_w_write_all_b_ab_is_ok_48_in()); r + &format!(" | {:?}", v.n) });
    t.one("g0::iw_w_write_1_2_3_unwrap_54_dyn [Vec]", || { let mut v: Vec<u8> = vec![9]; let r = format!("{:?}", iw_w_write_1_2_3_unwrap_54_dyn(&mut v)); r + &format!(" | {:?}", v) });
    t.one("g0::iw_w_write_1_2_3_unwrap_54_dyn [mutVec]", || { let mut v: &mut Vec<u8> = Box::leak(Box::new(vec![9])); let r = format!("{:?}", iw_w_write_1_2_3_unwrap_54_dyn(&mut v)); r + &format!(" | {:?}", v) });
    t.one("g0::iw_w_write_1_2_3_unwrap_54_dyn [Cursor]", || { let mut v: std::io::Cursor<Vec<u8>> = std::io::Cursor::new(vec![9]); let r = format!("{:?}", iw_w_write_1_2_3_unwrap_54_dyn(&mut v)); r + &format!(" | {:?}", v) });
    t.one("g0::iw_w_write_1_2_3_unwrap_54_dyn [Buf]", || { let mut v: std::io::BufWriter<Vec<u8>> = std::io::BufWriter::new(vec![]); let r = format!("{:?}", iw_w_write_1_2_3_unwrap_54_dyn(&mut v)); r + &format!(" | {:?}", v) });
    t.one("g0::iw_w_write_1_2_3_unwrap_54_dyn [Box]", || { let mut v: Box<dyn std::io::Write> = Box::new(std::io::sink()); let r = format!("{:?}", iw_w_write_1_2_3_unwrap_54_dyn(&mut v)); r });
    t.one("g0::iw_write_w_1_a_is_ok_60_own [Vec]", || { let mut v: Vec<u8> = vec![9]; let r = format!("{:?}", iw_write_w_1_a_is_ok_60_own(v)); r });
    t.one("g0::iw_write_w_1_a_is_ok_60_own [mutVec]", || { let mut v: &mut Vec<u8> = Box::leak(Box::new(vec![9])); let r = format!("{:?}", iw_write_w_1_a_is_ok_60_own(v)); r });
    t.one("g0::iw_write_w_1_a_is_ok_60_own [Cursor]", || { let mut v: std::io::Cursor<Vec<u8>> = std::io::Cursor::new(vec![9]); let r = format!("{:?}", iw_write_w_1_a_is_ok_60_own(v)); r });
    t.one("g0::iw_write_w_1_a_is_ok_60_own [Buf]", || { let mut v: std::io::BufWriter<Vec<u8>> = std::io::BufWriter::new(vec![]); let r = format!("{:?}", iw_write_w_1_a_is_ok_60_own(v)); r });
    t.one("g0::iw_write_w_1_a_is_ok_60_own [Box]", || { let mut v: Box<dyn std::io::Write> = Box::new(std::io::sink()); let r = format!("{:?}", iw_write_w_1_a_is_ok_60_own(v)); r });
    t.one("g0::iw_w_flush_is_ok_66_impl [Vec]", || { let mut v: Vec<u8> = vec![9]; let r = format!("{:?}", iw_w_flush_is_ok_66_impl(&mut v)); r + &format!(" | {:?}", v) });
    t.one("g0::iw_w_flush_is_ok_66_impl [mutVec]", || { let mut v: &mut Vec<u8> = Box::leak(Box::new(vec![9])); let r = format!("{:?}", iw_w_flush_is_ok_66_impl(&mut v)); r + &format!(" | {:?}", v) });
    t.one("g0::iw_w_write_all_é_as_bytes_writeln_72_ref [Vec]", || { let mut v: Vec<u8> = vec![9]; let r = format!("{:?}", iw_w_write_all_é_as_bytes_writeln_72_ref(&mut v)); r + &format!(" | {:?}", v) });
    t.one("g0::iw_w_write_all_é_as_bytes_writeln_72_ref [mutVec]", || { let mut v: &mut Vec<u8> = Box::leak(Box::new(vec![9])); let r = format!("{:?}", iw_w_write_all_é_as_bytes_writeln_72_ref(&mut v)); r + &format!(" | {:?}", v) });
    t.one("g0::iw_w_write_all_é_as_bytes_writeln_72_ref [Cursor]", || { let mut v: std::io::Cursor<Vec<u8>> = std::io::Cursor::new(vec![9]); let r = format!("{:?}", iw_w_write_all_é_as_bytes_writeln_72_ref(&mut v)); r + &format!(" | {:?}", v) });
    t.one("g0::iw_w_write_all_é_as_bytes_writeln_72_ref [Buf]", || { let mut v: std::io::BufWriter<Vec<u8>> = std::io::BufWriter::new(vec![]); let r = format!("{:?}", iw_w_write_all_é_as_bytes_writeln_72_ref(&mut v)); r + &format!(" | {:?}", v) });
    t.one("g0::iw_w_write_all_é_as_bytes_writeln_72_ref [Box]", || { let mut v: Box<dyn std::io::Write> = Box::new(std::io::sink()); let r = format!("{:?}", iw_w_write_all_é_as_bytes_writeln_72_ref(&mut v)); r });
    t.one("g0::OIw::iw_w_write_all_é_as_bytes_writeln_72_tr [Vec]", || { let mut v = OIw { out: { let v: Vec<u8> = vec![9]; v }, n: 1 }; let r = format!("{:?}", (&mut v).iw_w_write_all_é_as_bytes_writeln_72_tr()); r + &format!(" | {:?}", v.out) });
    t.one("g0::OIw::iw_w_write_all_é_as_bytes_writeln_72_tr [mutVec]", || { let mut v = OIw { out: { let v: &mut Vec<u8> = Box::leak(Box::new(vec![9])); v }, n: 1 }; let r = format!("{:?}", (&mut v).iw_w_write_all_é_as_bytes_writeln_72_tr()); r + &format!(" | {:?}", v.out) });
    t.one("g0::OIw::iw_w_write_all_é_as_bytes_writeln_72_tr [Cursor]", || { let mut v = OIw { out: { let v: std::io::Cursor<Vec<u8>> = std::io::Cursor::new(vec![9]); v }, n: 1 }; let r = format!("{:?}", (&mut v).iw_w_write_all_é_as_bytes_writeln_72_tr()); r + &format!(" | {:?}", v.out) });
    t.one("g0::OIw::iw_let_mut_n_0_for_l_in_a_bc_w_wr_78_in [Vec]", || { let mut v = OIw { out: { let v: Vec<u8> = vec![9]; v }, n: 1 }; let r = format!("{:?}", v.iw_let_mut_n_0_for_l_in_a_bc_w_wr_78_in()); r + &format!(" | {:?}", v.n) + &format!(" | {:?}", v.out) });
    t.one("g0::OIw::iw_let_mut_n_0_for_l_in_a_bc_w_wr_78_in [mutVec]", || { let mut v = OIw { out: { let v: &mut Vec<u8> = Box::leak(Box::new(vec![9])); v }, n: 1 }; let r = format!("{:?}", v.iw_let_mut_n_0_for_l_in_a_bc_w_wr_78_in()); r + &format!(" | {:?}", v.n) + &format!(" | {:?}", v.out) });
    t.one("g0::OIw::iw_let_mut_n_0_for_l_in_a_bc_w_wr_78_in [Cursor]", || { let mut v = OIw { out: { let v: std::io::Cursor<Vec<u8>> = std::io::Cursor::new(vec![9]); v }, n: 1 }; let r = format!("{:?}", v.iw_let_mut_n_0_for_l_in_a_bc_w_wr_78_in()); r + &format!(" | {:?}", v.n) + &format!(" | {:?}", v.out) });
    t.one("g0::OIw::iw_let_mut_n_0_for_l_in_a_bc_w_wr_78_in [Buf]", || { let mut v = OIw { out: { let v: std::io::BufWriter<Vec<u8>> = std::io::BufWriter::new(vec![]); v }, n: 1 }; let r = format!("{:?}", v.iw_let_mut_n_0_for_l_in_a_bc_w_wr_78_in()); r + &format!(" | {:?}", v.n) + &format!(" | {:?}", v.out) });
    t.one("g0::OIw::iw_let_mut_n_0_for_l_in_a_bc_w_wr_78_in [Box]", || { let mut v = OIw { out: { let v: Box<dyn std::io::Write> = Box::new(std::io::sink()); v }, n: 1 }; let r = format!("{:?}", v.iw_let_mut_n_0_for_l_in_a_bc_w_wr_78_in()); r + &format!(" | {:?}", v.n) });
    t.one("g0::ir_let_mut_s_string_new_w_read_to_84_dyn [bytes]", || { let mut v: &'static [u8] = &b"ab\ncd\n"[..]; let r = format!("{:?}", ir_let_mut_s_string_new_w_read_to_84_dyn(&mut v)); r + &format!(" | {:?}", v) });
    t.one("g0::ir_let_mut_s_string_new_w_read_to_84_dyn [Cursor]", || { let mut v: std::io::Cursor<Vec<u8>> = std::io::Cursor::new(b"ab\ncd\n".to_vec()); let r = format!("{:?}", ir_let_mut_s_string_new_w_read_to_84_dyn(&mut v)); r + &format!(" | {:?}", v) });
    t.one("g0::ir_let_mut_s_string_new_w_read_to_84_dyn [Box]", || { let mut v: Box<dyn std::io::Read> = Box::new(&b"abcd"[..]); let r = format!("{:?}", ir_let_mut_s_string_new_w_read_to_84_dyn(&mut v)); r });
    t.one("g0::ir_let_mut_s_string_new_w_read_to_84_dyn [File]", || { let mut v: std::io::BufReader<std::io::Cursor<Vec<u8>>> = std::io::BufReader::new(std::io::Cursor::new(b"ab\ncd\n".to_vec())); let r = format!("{:?}", ir_let_mut_s_string_new_w_read_to_84_dyn(&mut v)); r });
    t.one("g0::ir_let_mut_b_0u8_3_w_read_exact_m_90_own [bytes]", || { let mut v: &'static [u8] = &b"ab\ncd\n"[..]; let r = format!("{:?}", ir_let_mut_b_0u8_3_w_read_exact_m_90_own(v)); r });
    t.one("g0::ir_let_mut_b_0u8_3_w_read_exact_m_90_own [Cursor]", || { let mut v: std::io::Cursor<Vec<u8>> = std::io::Cursor::new(b"ab\ncd\n".to_vec()); let r = format!("{:?}", ir_let_mut_b_0u8_3_w_read_exact_m_90_own(v)); r });
    t.one("g0::ir_let_mut_b_0u8_3_w_read_exact_m_90_own [Box]", || { let mut v: Box<dyn std::io::Read> = Box::new(&b"abcd"[..]); let r = format!("{:?}", ir_let_mut_b_0u8_3_w_read_exact_m_90_own(v)); r });
    t.one("g0::ir_let_mut_b_0u8_3_w_read_exact_m_90_own [File]", || { let mut v: std::io::BufReader<std::io::Cursor<Vec<u8>>> = std::io::BufReader::new(std::io::Cursor::new(b"ab\ncd\n".to_vec())); let r = format!("{:?}", ir_let_mut_b_0u8_3_w_read_exact_m_90_own(v)); r });
    t.one("g0::ir_let_mut_b_vec_let_n_w_read_to__96_impl [bytes]", || { let mut v: &'static [u8] = &b"ab\ncd\n"[..]; let r = format!("{:?}", ir_let_mut_b_vec_let_n_w_read_to__96_impl(&mut v)); r + &format!(" | {:?}", v) });
    t.one("g0::ir_let_mut_b_vec_let_n_w_read_to__96_impl [Cursor]", || { let mut v: std::io::Cursor<Vec<u8>> = std::io::Cursor::new(b"ab\ncd\n".to_vec()); let r = format!("{:?}", ir_let_mut_b_vec_let_n_w_read_to__96_impl(&mut v)); r + &format!(" | {:?}", v) });
    t.one("g0::ir_let_mut_b_0u8_2_let_n_w_read_m_102_ref [bytes]", || { let mut v: &'static [u8] = &b"ab\ncd\n"[..]; let r = format!("{:?}", ir_let_mut_b_0u8_2_let_n_w_read_m_102_ref(&mut v)); r + &format!(" | {:?}", v) });
    t.one("g0::ir_let_mut_b_0u8_2_let_n_w_read_m_102_ref [Cursor]", || { let mut v: std::io::Cursor<Vec<u8>> = std::io::Cursor::new(b"ab\ncd\n".to_vec()); let r = format!("{:?}", ir_let_mut_b_0u8_2_let_n_w_read_m_102_ref(&mut v)); r + &format!(" | {:?}", v) });
    t.one("g0::ir_let_mut_b_0u8_2_let_n_w_read_m_102_ref [Box]", || { let mut v: Box<dyn std::io::Read> = Box::new(&b"abcd"[..]); let r = format!("{:?}", ir_let_mut_b_0u8_2_let_n_w_read_m_102_ref(&mut v)); r });
    t.one("g0::ir_let_mut_b_0u8_2_let_n_w_read_m_102_ref [File]", || { let mut v: std::io::BufReader<std::io::Cursor<Vec<u8>>> = std::io::BufReader::new(std::io::Cursor::new(b"ab\ncd\n".to_vec())); let r = format!("{:?}", ir_let_mut_b_0u8_2_let_n_w_read_m_102_ref(&mut v)); r });
    t.one("g0::OIr::ir_let_mut_b_0u8_2_let_n_w_read_m_102_tr [bytes]", || { let mut v = OIr { out: { let v: &'static [u8] = &b"ab\ncd\n"[..]; v }, n: 1 }; let r = format!("{:?}", (&mut v).ir_let_mut_b_0u8_2_let_n_w_read_m_102_tr()); r + &format!(" | {:?}", v.out) });
    t.one("g0::OIr::ir_let_mut_b_0u8_2_let_n_w_read_m_102_tr [Cursor]", || { let mut v = OIr { out: { let v: std::io::Cursor<Vec<u8>> = std::io::Cursor::new(b"ab\ncd\n".to_vec()); v }, n: 1 }; let r = format!("{:?}", (&mut v).ir_let_mut_b_0u8_2_let_n_w_read_m_102_tr()); r + &format!(" | {:?}", v.out) });
    t.one("g0::OIr::ir_let_mut_b_0u8_2_let_n_w_read_m_102_tr [Box]", || { let mut v = OIr { out: { let v: Box<dyn std::io::Read> = Box::new(&b"abcd"[..]); v }, n: 1 }; let r = format!("{:?}", (&mut v).ir_let_mut_b_0u8_2_let_n_w_read_m_102_tr()); r });
    t.one("g0::OBr::br_let_mut_s_string_new_let_n_w_r_108_in [bytes]", || { let mut v = OBr { out: { let v: &'static [u8] = &b"ab\ncd\n"[..]; v }, n: 1 }; let r = format!("{:?}", v.br_let_mut_s_string_new_let_n_w_r_108_in()); r + &format!(" | {:?}", v.n) + &format!(" | {:?}", v.out) });
    t.one("g0::OBr::br_let_mut_s_string_new_let_n_w_r_108_in [Cursor]", || { let mut v = OBr { out: { let v: std::io::Cursor<Vec<u8>> = std::io::Cursor::new(b"ab\ncd\n".to_vec()); v }, n: 1 }; let r = format!("{:?}", v.br_let_mut_s_string_new_let_n_w_r_108_in()); r + &format!(" | {:?}", v.n) + &format!(" | {:?}", v.out) });
    t.one("g0::OBr::br_let_mut_s_string_new_let_n_w_r_108_in [File]", || { let mut v = OBr { out: { let v: std::io::BufReader<std::io::Cursor<Vec<u8>>> = std::io::BufReader::new(std::io::Cursor::new(b"ab\ncd\n".to_vec())); v }, n: 1 }; let r = format!("{:?}", v.br_let_mut_s_string_new_let_n_w_r_108_in()); r + &format!(" | {:?}", v.n) });
    t.one("g0::br_let_mut_b_vec_w_read_until_b_b_114_dyn [bytes]", || { let mut v: &'static [u8] = &b"ab\ncd\n"[..]; let r = format!("{:?}", br_let_mut_b_vec_w_read_until_b_b_114_dyn(&mut v)); r + &format!(" | {:?}", v) });
    t.one("g0::br_let_mut_b_vec_w_read_until_b_b_114_dyn [Cursor]", || { let mut v: std::io::Cursor<Vec<u8>> = std::io::Cursor::new(b"ab\ncd\n".to_vec()); let r = format!("{:?}", br_let_mut_b_vec_w_read_until_b_b_114_dyn(&mut v)); r + &format!(" | {:?}", v) });
    t.one("g0::br_let_mut_b_vec_w_read_until_b_b_114_dyn [File]", || { let mut v: std::io::BufReader<std::io::Cursor<Vec<u8>>> = std::io::BufReader::new(std::io::Cursor::new(b"ab\ncd\n".to_vec())); let r = format!("{:?}", br_let_mut_b_vec_w_read_until_b_b_114_dyn(&mut v)); r });
    t.one("g0::br_let_mut_l_vec_loop_let_mut_s_s_120_own [bytes]", || { let mut v: &'static [u8] = &b"ab\ncd\n"[..]; let r = format!("{:?}", br_let_mut_l_vec_loop_let_mut_s_s_120_own(v)); r });
    t.one("g0::br_let_mut_l_vec_loop_let_mut_s_s_120_own [Cursor]", || { let mut v: std::io::Cursor<Vec<u8>> = std::io::Cursor::new(b"ab\ncd\n".to_vec()); let r = format!("{:?}", br_let_mut_l_vec_loop_let_mut_s_s_120_own(v)); r });
    t.one("g0::br_let_mut_l_vec_loop_let_mut_s_s_120_own [File]", || { let mut v: std::io::BufReader<std::io::Cursor<Vec<u8>>> = std::io::BufReader::new(std::io::Cursor::new(b"ab\ncd\n".to_vec())); let r = format!("{:?}", br_let_mut_l_vec_loop_let_mut_s_s_120_own(v)); r });
    t.one("g0::istr_x_into_126_impl [str]", || {  let r = format!("{:?}", istr_x_into_126_impl(1, "ab")); r });
    t.one("g0::istr_x_into_126_impl [String]", || {  let r = format!("{:?}", istr_x_into_126_impl(1, "ab".to_string())); r });
    t.one("g0::istr_x_into_126_impl [char]", || {  let r = format!("{:?}", istr_x_into_126_impl(1, 'c')); r });
    t.one("g0::istr_x_into_126_impl [Box]", || {  let r = format!("{:?}", istr_x_into_126_impl(1, Box::<str>::from("ab"))); r });
    t.one("g0::istr_x_into_126_impl [Cow]", || {  let r = format!("{:?}", istr_x_into_126_impl(1, Cow::Borrowed("ab"))); r });
    t.one("g0::istr_some_x_into_132_own [str]", || {  let r = format!("{:?}", istr_some_x_into_132_own("ab")); r });
    t.one("g0::istr_some_x_into_132_own [String]", || {  let r = format!("{:?}", istr_some_x_into_132_own("ab".to_string())); r });
    t.one("g0::istr_some_x_into_132_own [char]", || {  let r = format!("{:?}", istr_some_x_into_132_own('c')); r });
    t.one("g0::istr_some_x_into_132_own [Box]", || {  let r = format!("{:?}", istr_some_x_into_132_own(Box::<str>::from("ab"))); r });
    t.one("g0::istr_some_x_into_132_own [Cow]", || {  let r = format!("{:?}", istr_some_x_into_132_own(Cow::Borrowed("ab"))); r });
    t.one("g0::Has::istr_let_mut_l_vec_a_to_string_l_pu_135_in [str]", || { let v = Has { x: "ab", n: 1 }; let r = format!("{:?}", v.istr_let_mut_l_vec_a_to_string_l_pu_135_in()); r });
    t.one("g0::Has::istr_let_mut_l_vec_a_to_string_l_pu_135_in [String]", || { let v = Has { x: "ab".to_string(), n: 1 }; let r = format!("{:?}", v.istr_let_mut_l_vec_a_to_string_l_pu_135_in()); r });
    t.one("g0::Has::istr_let_mut_l_vec_a_to_string_l_pu_135_in [char]", || { let v = Has { x: 'c', n: 1 }; let r = format!("{:?}", v.istr_let_mut_l_vec_a_to_string_l_pu_135_in()); r });
    t.one("g0::Has::istr_let_mut_l_vec_a_to_string_l_pu_135_in [Box]", || { let v = Has { x: Box::<str>::from("ab"), n: 1 }; let r = format!("{:?}", v.istr_let_mut_l_vec_a_to_string_l_pu_135_in()); r });
    t.one("g0::Has::istr_let_mut_l_vec_a_to_string_l_pu_135_in [Cow]", || { let v = Has { x: Cow::Borrowed("ab"), n: 1 }; let r = format!("{:?}", v.istr_let_mut_l_vec_a_to_string_l_pu_135_in()); r });
    t.one("g0::istr_format_x_into_141_impl [str]", || {  let r = format!("{:?}", istr_format_x_into_141_impl(1, "ab")); r });
    t.one("g0::istr_format_x_into_141_impl [String]", || {  let r = format!("{:?}", istr_format_x_into_141_impl(1, "ab".to_string())); r });
    t.one("g0::istr_format_x_into_141_impl [char]", || {  let r = format!("{:?}", istr_format_x_into_141_impl(1, 'c')); r });
    t.one("g0::istr_format_x_into_141_impl [Box]", || {  let r = format!("{:?}", istr_format_x_into_141_impl(1, Box::<str>::from("ab"))); r });
    t.one("g0::istr_format_x_into_141_impl [Cow]", || {  let r = format!("{:?}", istr_format_x_into_141_impl(1, Cow::Borrowed("ab"))); r });
    t.one("g0::ii64_x_into_147_own [i32]", || {  let r = format!("{:?}", ii64_x_into_147_own(-3i32)); r });
    t.one("g0::ii64_x_into_147_own [u8]", || {  let r = format!("{:?}", ii64_x_into_147_own(200u8)); r });
    t.one("g0::ii64_x_into_147_own [i64]", || {  let r = format!("{:?}", ii64_x_into_147_own(5i64)); r });
    t.one("g0::ii64_x_into_147_own [u32]", || {  let r = format!("{:?}", ii64_x_into_147_own(4_000_000_000u32)); r });
    t.one("g0::ii64_x_into_147_own [bool]", || {  let r = format!("{:?}", ii64_x_into_147_own(true)); r });
    t.one("g0::Has::ii64_x_into_1_150_in [i32]", || { let v = Has { x: -3i32, n: 1 }; let r = format!("{:?}", v.ii64_x_into_1_150_in()); r });
    t.one("g0::Has::ii64_x_into_1_150_in [u8]", || { let v = Has { x: 200u8, n: 1 }; let r = format!("{:?}", v.ii64_x_into_1_150_in()); r });
    t.one("g0::Has::ii64_x_into_1_150_in [i64]", || { let v = Has { x: 5i64, n: 1 }; let r = format!("{:?}", v.ii64_x_into_1_150_in()); r });
    t.one("g0::Has::ii64_x_into_1_150_in [u32]", || { let v = Has { x: 4_000_000_000u32, n: 1 }; let r = format!("{:?}", v.ii64_x_into_1_150_in()); r });
    t.one("g0::Has::ii64_x_into_1_150_in [bool]", || { let v = Has { x: true, n: 1 }; let r = format!("{:?}", v.ii64_x_into_1_150_in()); r });
    t.one("g0::ii64_format_x_into_156_impl [i32]", || {  let r = format!("{:?}", ii64_format_x_into_156_impl(1, -3i32)); r });
    t.one("g0::ii64_format_x_into_156_impl [u8]", || {  let r = format!("{:?}", ii64_format_x_into_156_impl(1, 200u8)); r });
    t.one("g0::ii64_format_x_into_156_impl [i64]", || {  let r = format!("{:?}", ii64_format_x_into_156_impl(1, 5i64)); r });
    t.one("g0::ii64_format_x_into_156_impl [u32]", || {  let r = format!("{:?}", ii64_format_x_into_156_impl(1, 4_000_000_000u32)); r });
    t.one("g0::ii64_format_x_into_156_impl [bool]", || {  let r = format!("{:?}", ii64_format_x_into_156_impl(1, true)); r });
    t.one("g0::ii64_x_into_checked_pow_2_162_own [i32]", || {  let r = format!("{:?}", ii64_x_into_checked_pow_2_162_own(-3i32)); r });
    t.one("g0::ii64_x_into_checked_pow_2_162_own [u8]", || {  let r = format!("{:?}", ii64_x_into_checked_pow_2_162_own(200u8)); r });
    t.one("g0::ii64_x_into_checked_pow_2_162_own [i64]", || {  let r = format!("{:?}", ii64_x_into_checked_pow_2_162_own(5i64)); r });
    t.one("g0::ii64_x_into_checked_pow_2_162_own [u32]", || {  let r = format!("{:?}", ii64_x_into_checked_pow_2_162_own(4_000_000_000u32)); r });
    t.one("g0::ii64_x_into_checked_pow_2_162_own [bool]", || {  let r = format!("{:?}", ii64_x_into_checked_pow_2_162_own(true)); r });
    t.one("g0::Has::if64_x_into_165_in [f32]", || { let v = Has { x: 0.1f32, n: 1 }; let r = format!("{:?}", v.if64_x_into_165_in()); r });
    t.one("g0::Has::if64_x_into_165_in [i32]", || { let v = Has { x: 3, n: 1 }; let r = format!("{:?}", v.if64_x_into_165_in()); r });
    t.one("g0::Has::if64_x_into_165_in [f64]", || { let v = Has { x: 0.1, n: 1 }; let r = format!("{:?}", v.if64_x_into_165_in()); r });
    t.one("g0::Has::if64_x_into_165_in [u8]", || { let v = Has { x: 7u8, n: 1 }; let r = format!("{:?}", v.if64_x_into_165_in()); r });
    t.one("g0::if64_format_x_into_171_impl [f32]", || {  let r = format!("{:?}", if64_format_x_into_171_impl(1, 0.1f32)); r });
    t.one("g0::if64_format_x_into_171_impl [i32]", || {  let r = format!("{:?}", if64_format_x_into_171_impl(1, 3)); r });
    t.one("g0::if64_format_x_into_171_impl [f64]", || {  let r = format!("{:?}", if64_format_x_into_171_impl(1, 0.1)); r });
    t.one("g0::if64_format_x_into_171_impl [u8]", || {  let r = format!("{:?}", if64_format_x_into_171_impl(1, 7u8)); r });
    t.one("g0::ival_some_x_into_177_own [i32]", || {  let r = format!("{:?}", ival_some_x_into_177_own(3i32)); r });
    t.one("g0::ival_some_x_into_177_own [u8]", || {  let r = format!("{:?}", ival_some_x_into_177_own(3u8)); r });
    t.one("g0::ival_some_x_into_177_own [bool]", || {  let r = format!("{:?}", ival_some_x_into_177_own(true)); r });
    t.one("g0::ival_some_x_into_177_own [str]", || {  let r = format!("{:?}", ival_some_x_into_177_own("a")); r });
    t.one("g0::ival_some_x_into_177_own [String]", || {  let r = format!("{:?}", ival_some_x_into_177_own("b".to_string())); r });
    t.one("g0::ival_some_x_into_177_own [opt]", || {  let r = format!("{:?}", ival_some_x_into_177_own(Some(3))); r });
    t.one("g0::ival_some_x_into_177_own [vec]", || {  let r = format!("{:?}", ival_some_x_into_177_own(vec![1, 2])); r });
    t.one("g0::ival_some_x_into_177_own [Val]", || {  let r = format!("{:?}", ival_some_x_into_177_own(Val::Nil)); r });
    t.one("g0::ival_some_x_into_177_own [Own]", || {  let r = format!("{:?}", ival_some_x_into_177_own(Own::new(1, "o"))); r });
    t.one("g0::Has::ival_let_mut_m_btreemap_new_m_inser_180_in [i32]", || { let v = Has { x: 3i32, n: 1 }; let r = format!("{:?}", v.ival_let_mut_m_btreemap_new_m_inser_180_in()); r });
    t.one("g0::Has::ival_let_mut_m_btreemap_new_m_inser_180_in [u8]", || { let v = Has { x: 3u8, n: 1 }; let r = format!("{:?}", v.ival_let_mut_m_btreemap_new_m_inser_180_in()); r });
    t.one("g0::Has::ival_let_mut_m_btreemap_new_m_inser_180_in [bool]", || { let v = Has { x: true, n: 1 }; let r = format!("{:?}", v.ival_let_mut_m_btreemap_new_m_inser_180_in()); r });
    t.one("g0::Has::ival_let_mut_m_btreemap_new_m_inser_180_in [str]", || { let v = Has { x: "a", n: 1 }; let r = format!("{:?}", v.ival_let_mut_m_btreemap_new_m_inser_180_in()); r });
    t.one("g0::Has::ival_let_mut_m_btreemap_new_m_inser_180_in [String]", || { let v = Has { x: "b".to_string(), n: 1 }; let r = format!("{:?}", v.ival_let_mut_m_btreemap_new_m_inser_180_in()); r });
    t.one("g0::Has::ival_let_mut_m_btreemap_new_m_inser_180_in [opt]", || { let v = Has { x: Some(3), n: 1 }; let r = format!("{:?}", v.ival_let_mut_m_btreemap_new_m_inser_180_in()); r });
    t.one("g0::Has::ival_let_mut_m_btreemap_new_m_inser_180_in [vec]", || { let v = Has { x: vec![1, 2], n: 1 }; let r = format!("{:?}", v.ival_let_mut_m_btreemap_new_m_inser_180_in()); r });
    t.one("g0::Has::ival_let_mut_m_btreemap_new_m_inser_180_in [Val]", || { let v = Has { x: Val::Nil, n: 1 }; let r = format!("{:?}", v.ival_let_mut_m_btreemap_new_m_inser_180_in()); r });
    t.one("g0::Has::ival_let_mut_m_btreemap_new_m_inser_180_in [Own]", || { let v = Has { x: Own::new(1, "o"), n: 1 }; let r = format!("{:?}", v.ival_let_mut_m_btreemap_new_m_inser_180_in()); r });
    t.one("g0::ival_box_new_x_into_186_impl [i32]", || {  let r = format!("{:?}", ival_box_new_x_into_186_impl(1, 3i32)); r });
    t.one("g0::ival_box_new_x_into_186_impl [u8]", || {  let r = format!("{:?}", ival_box_new_x_into_186_impl(1, 3u8)); r });
    t.one("g0::ival_box_new_x_into_186_impl [bool]", || {  let r = format!("{:?}", ival_box_new_x_into_186_impl(1, true)); r });
    t.one("g0::ival_box_new_x_into_186_impl [str]", || {  let r = format!("{:?}", ival_box_new_x_into_186_impl(1, "a")); r });
    t.one("g0::ival_box_new_x_into_186_impl [String]", || {  let r = format!("{:?}", ival_box_new_x_into_186_impl(1, "b".to_string())); r });
    t.one("g0::ival_box_new_x_into_186_impl [opt]", || {  let r = format!("{:?}", ival_box_new_x_into_186_impl(1, Some(3))); r });
    t.one("g0::ival_box_new_x_into_186_impl [vec]", || {  let r = format!("{:?}", ival_box_new_x_into_186_impl(1, vec![1, 2])); r });
    t.one("g0::ival_box_new_x_into_186_impl [Val]", || {  let r = format!("{:?}", ival_box_new_x_into_186_impl(1, Val::Nil)); r });
    t.one("g0::ival_box_new_x_into_186_impl [Own]", || {  let r = format!("{:?}", ival_box_new_x_into_186_impl(1, Own::new(1, "o"))); r });
    t.one("g0::ival_x_into_size_192_own [i32]", || {  let r = format!("{:?}", ival_x_into_size_192_own(3i32)); r });
    t.one("g0::ival_x_into_size_192_own [u8]", || {  let r = format!("{:?}", ival_x_into_size_192_own(3u8)); r });
    t.one("g0::ival_x_into_size_192_own [bool]", || {  let r = format!("{:?}", ival_x_into_size_192_own(true)); r });
    t.one("g0::ival_x_into_size_192_own [str]", || {  let r = format!("{:?}", ival_x_into_size_192_own("a")); r });
    t.one("g0::ival_x_into_size_192_own [String]", || {  let r = format!("{:?}", ival_x_into_size_192_own("b".to_string())); r });
    t.one("g0::ival_x_into_size_192_own [opt]", || {  let r = format!("{:?}", ival_x_into_size_192_own(Some(3))); r });
    t.one("g0::ival_x_into_size_192_own [vec]", || {  let r = format!("{:?}", ival_x_into_size_192_own(vec![1, 2])); r });
    t.one("g0::ival_x_into_size_192_own [Val]", || {  let r = format!("{:?}", ival_x_into_size_192_own(Val::Nil)); r });
    t.one("g0::ival_x_into_size_192_own [Own]", || {  let r = format!("{:?}", ival_x_into_size_192_own(Own::new(1, "o"))); r });
    t.one("g0::Has::ipath_x_into_195_in [str]", || { let v = Has { x: "a/b", n: 1 }; let r = format!("{:?}", v.ipath_x_into_195_in()); r });
    t.one("g0::Has::ipath_x_into_195_in [PathBuf]", || { let v = Has { x: PathBuf::from("a/b"), n: 1 }; let r = format!("{:?}", v.ipath_x_into_195_in()); r });
    t.one("g0::Has::ipath_x_into_195_in [String]", || { let v = Has { x: "a".to_string(), n: 1 }; let r = format!("{:?}", v.ipath_x_into_195_in()); r });
    t.one("g0::ierr_x_into_to_string_201_impl [str]", || {  let r = format!("{:?}", ierr_x_into_to_string_201_impl(1, "bad")); r });
    t.one("g0::ierr_x_into_to_string_201_impl [String]", || {  let r = format!("{:?}", ierr_x_into_to_string_201_impl(1, "bad".to_string())); r });
    t.one("g0::ierr_x_into_to_string_201_impl [fmt]", || {  let r = format!("{:?}", ierr_x_into_to_string_201_impl(1, fmt::Error)); r });
    t.one("g0::iopt_x_into_207_own [i32]", || {  let r = format!("{:?}", iopt_x_into_207_own(3)); r });
    t.one("g0::iopt_x_into_207_own [some]", || {  let r = format!("{:?}", iopt_x_into_207_own(Some(4))); r });
    t.one("g0::iopt_x_into_207_own [none]", || {  let r = format!("{:?}", iopt_x_into_207_own(None::<i32>)); r });
    t.one("g0::Has::iopt_x_into_unwrap_or_9_210_in [i32]", || { let v = Has { x: 3, n: 1 }; let r = format!("{:?}", v.iopt_x_into_unwrap_or_9_210_in()); r });
    t.one("g0::Has::iopt_x_into_unwrap_or_9_210_in [some]", || { let v = Has { x: Some(4), n: 1 }; let r = format!("{:?}", v.iopt_x_into_unwrap_or_9_210_in()); r });
    t.one("g0::Has::iopt_x_into_unwrap_or_9_210_in [none]", || { let v = Has { x: None::<i32>, n: 1 }; let r = format!("{:?}", v.iopt_x_into_unwrap_or_9_210_in()); r });
    t.one("g0::ibytes_x_into_len_216_impl [str]", || {  let r = format!("{:?}", ibytes_x_into_len_216_impl(1, "ab")); r });
    t.one("g0::ibytes_x_into_len_216_impl [String]", || {  let r = format!("{:?}", ibytes_x_into_len_216_impl(1, "ab".to_string())); r });
    t.one("g0::ibytes_x_into_len_216_impl [Vec]", || {  let r = format!("{:?}", ibytes_x_into_len_216_impl(1, vec![1u8])); r });
    t.one("g0::iarc_x_into_len_222_own [str]", || {  let r = format!("{:?}", iarc_x_into_len_222_own("ab")); r });
    t.one("g0::iarc_x_into_len_222_own [String]", || {  let r = format!("{:?}", iarc_x_into_len_222_own("ab".to_string())); r });
    t.one("g0::Has::tryi_x_try_into_ok_225_in [i32]", || { let v = Has { x: 300i32, n: 1 }; let r = format!("{:?}", v.tryi_x_try_into_ok_225_in()); r });
    t.one("g0::Has::tryi_x_try_into_ok_225_in [u64]", || { let v = Has { x: 7u64, n: 1 }; let r = format!("{:?}", v.tryi_x_try_into_ok_225_in()); r });
    t.one("g0::Has::tryi_x_try_into_ok_225_in [i64]", || { let v = Has { x: -1i64, n: 1 }; let r = format!("{:?}", v.tryi_x_try_into_ok_225_in()); r });
    t.one("g0::tryi_x_try_into_unwrap_or_1_231_impl [i32]", || {  let r = format!("{:?}", tryi_x_try_into_unwrap_or_1_231_impl(1, 300i32)); r });
    t.one("g0::tryi_x_try_into_unwrap_or_1_231_impl [u64]", || {  let r = format!("{:?}", tryi_x_try_into_unwrap_or_1_231_impl(1, 7u64)); r });
    t.one("g0::tryi_x_try_into_unwrap_or_1_231_impl [i64]", || {  let r = format!("{:?}", tryi_x_try_into_unwrap_or_1_231_impl(1, -1i64)); r });
    t.one("g0::Has::astr_x_as_ref_len_234_seen [str]", || { let v = Has { x: "ab", n: 1 }; let r = format!("{:?}", v.astr_x_as_ref_len_234_seen()); r });
    t.one("g0::Has::astr_x_as_ref_len_234_seen [String]", || { let v = Has { x: "ab".to_string(), n: 1 }; let r = format!("{:?}", v.astr_x_as_ref_len_234_seen()); r });
    t.one("g0::Has::astr_x_as_ref_len_234_seen [ref]", || { let v = Has { x: &"ab".to_string(), n: 1 }; let r = format!("{:?}", v.astr_x_as_ref_len_234_seen()); r });
    t.one("g0::Has::astr_x_as_ref_len_234_seen [Cow]", || { let v = Has { x: Cow::Borrowed("ab"), n: 1 }; let r = format!("{:?}", v.astr_x_as_ref_len_234_seen()); r });
    t.one("g0::Has::astr_x_as_ref_len_234_seen [Box]", || { let v = Has { x: Box::<str>::from("ab"), n: 1 }; let r = format!("{:?}", v.astr_x_as_ref_len_234_seen()); r });
    t.one("g0::astr_x_as_ref_ab_242_own [str]", || {  let r = format!("{:?}", astr_x_as_ref_ab_242_own("ab")); r });
    t.one("g0::astr_x_as_ref_ab_242_own [String]", || {  let r = format!("{:?}", astr_x_as_ref_ab_242_own("ab".to_string())); r });
    t.one("g0::astr_x_as_ref_ab_242_own [ref]", || {  let r = format!("{:?}", astr_x_as_ref_ab_242_own(&"ab".to_string())); r });
    t.one("g0::astr_x_as_ref_ab_242_own [Cow]", || {  let r = format!("{:?}", astr_x_as_ref_ab_242_own(Cow::Borrowed("ab"))); r });
    t.one("g0::astr_x_as_ref_ab_242_own [Box]", || {  let r = format!("{:?}", astr_x_as_ref_ab_242_own(Box::<str>::from("ab"))); r });
    t.one("g0::astr_format_x_as_ref_246_impl [str]", || {  let r = format!("{:?}", astr_format_x_as_ref_246_impl(1, "ab")); r });
    t.one("g0::astr_format_x_as_ref_246_impl [String]", || {  let r = format!("{:?}", astr_format_x_as_ref_246_impl(1, "ab".to_string())); r });
    t.one("g0::astr_format_x_as_ref_246_impl [ref]", || {  let r = format!("{:?}", astr_format_x_as_ref_246_impl(1, &"ab".to_string())); r });
    t.one("g0::astr_format_x_as_ref_246_impl [Cow]", || {  let r = format!("{:?}", astr_format_x_as_ref_246_impl(1, Cow::Borrowed("ab"))); r });
    t.one("g0::astr_format_x_as_ref_246_impl [Box]", || {  let r = format!("{:?}", astr_format_x_as_ref_246_impl(1, Box::<str>::from("ab"))); r });
    t.one("g0::astr_x_as_ref_chars_rev_collect_str_250_ref [str]", || {  let r = format!("{:?}", astr_x_as_ref_chars_rev_collect_str_250_ref(&"ab")); r });
    t.one("g0::astr_x_as_ref_chars_rev_collect_str_250_ref [String]", || {  let r = format!("{:?}", astr_x_as_ref_chars_rev_collect_str_250_ref(&"ab".to_string())); r });
    t.one("g0::astr_x_as_ref_chars_rev_collect_str_250_ref [ref]", || {  let r = format!("{:?}", astr_x_as_ref_chars_rev_collect_str_250_ref(&&"ab".to_string())); r });
    t.one("g0::astr_x_as_ref_chars_rev_collect_str_250_ref [Cow]", || {  let r = format!("{:?}", astr_x_as_ref_chars_rev_collect_str_250_ref(&Cow::Borrowed("ab"))); r });
    t.one("g0::astr_x_as_ref_chars_rev_collect_str_250_ref [Box]", || {  let r = format!("{:?}", astr_x_as_ref_chars_rev_collect_str_250_ref(&Box::<str>::from("ab"))); r });
    t.one("g0::Has::astr_let_s_x_as_ref_s_starts_with_a_254_seen [str]", || { let v = Has { x: "ab", n: 1 }; let r = format!("{:?}", v.astr_let_s_x_as_ref_s_starts_with_a_254_seen()); r });
    t.one("g0::Has::astr_let_s_x_as_ref_s_starts_with_a_254_seen [String]", || { let v = Has { x: "ab".to_string(), n: 1 }; let r = format!("{:?}", v.astr_let_s_x_as_ref_s_starts_with_a_254_seen()); r });
    t.one("g0::Has::astr_let_s_x_as_ref_s_starts_with_a_254_seen [ref]", || { let v = Has { x: &"ab".to_string(), n: 1 }; let r = format!("{:?}", v.astr_let_s_x_as_ref_s_starts_with_a_254_seen()); r });
    t.one("g0::Has::astr_let_s_x_as_ref_s_starts_with_a_254_seen [Cow]", || { let v = Has { x: Cow::Borrowed("ab"), n: 1 }; let r = format!("{:?}", v.astr_let_s_x_as_ref_s_starts_with_a_254_seen()); r });
    t.one("g0::Has::astr_let_s_x_as_ref_s_starts_with_a_254_seen [Box]", || { let v = Has { x: Box::<str>::from("ab"), n: 1 }; let r = format!("{:?}", v.astr_let_s_x_as_ref_s_starts_with_a_254_seen()); r });
    t.one("g0::astr_x_as_ref_parse_i32_is_err_262_own [str]", || {  let r = format!("{:?}", astr_x_as_ref_parse_i32_is_err_262_own("ab")); r });
    t.one("g0::astr_x_as_ref_parse_i32_is_err_262_own [String]", || {  let r = format!("{:?}", astr_x_as_ref_parse_i32_is_err_262_own("ab".to_string())); r });
    t.one("g0::astr_x_as_ref_parse_i32_is_err_262_own [ref]", || {  let r = format!("{:?}", astr_x_as_ref_parse_i32_is_err_262_own(&"ab".to_string())); r });
    t.one("g0::astr_x_as_ref_parse_i32_is_err_262_own [Cow]", || {  let r = format!("{:?}", astr_x_as_ref_parse_i32_is_err_262_own(Cow::Borrowed("ab"))); r });
    t.one("g0::astr_x_as_ref_parse_i32_is_err_262_own [Box]", || {  let r = format!("{:?}", astr_x_as_ref_parse_i32_is_err_262_own(Box::<str>::from("ab"))); r });
    t.one("g0::apath_x_as_ref_to_path_buf_266_impl [str]", || {  let r = format!("{:?}", apath_x_as_ref_to_path_buf_266_impl(1, "/no/a.b")); r });
    t.one("g0::apath_x_as_ref_to_path_buf_266_impl [String]", || {  let r = format!("{:?}", apath_x_as_ref_to_path_buf_266_impl(1, "/no/a.b".to_string())); r });
    t.one("g0::apath_x_as_ref_to_path_buf_266_impl [PathBuf]", || {  let r = format!("{:?}", apath_x_as_ref_to_path_buf_266_impl(1, PathBuf::from("/no/a.b"))); r });
    t.one("g0::apath_x_as_ref_to_path_buf_266_impl [Path]", || {  let r = format!("{:?}", apath_x_as_ref_to_path_buf_266_impl(1, Path::new("/no/a.b"))); r });
    t.one("g0::apath_x_as_ref_to_path_buf_266_impl [ref]", || {  let r = format!("{:?}", apath_x_as_ref_to_path_buf_266_impl(1, &PathBuf::from("/no/a.b"))); r });
    t.one("g0::apath_x_as_ref_join_c_270_ref [str]", || {  let r = format!("{:?}", apath_x_as_ref_join_c_270_ref(&"/no/a.b")); r });
    t.one("g0::apath_x_as_ref_join_c_270_ref [String]", || {  let r = format!("{:?}", apath_x_as_ref_join_c_270_ref(&"/no/a.b".to_string())); r });
    t.one("g0::apath_x_as_ref_join_c_270_ref [PathBuf]", || {  let r = format!("{:?}", apath_x_as_ref_join_c_270_ref(&PathBuf::from("/no/a.b"))); r });
    t.one("g0::apath_x_as_ref_join_c_270_ref [Path]", || {  let r = format!("{:?}", apath_x_as_ref_join_c_270_ref(&Path::new("/no/a.b"))); r });
    t.one("g0::apath_x_as_ref_join_c_270_ref [ref]", || {  let r = format!("{:?}", apath_x_as_ref_join_c_270_ref(&&PathBuf::from("/no/a.b"))); r });
    t.one("g0::Has::apath_x_as_ref_exists_274_seen [str]", || { let v = Has { x: "/no/a.b", n: 1 }; let r = format!("{:?}", v.apath_x_as_ref_exists_274_seen()); r });
    t.one("g0::Has::apath_x_as_ref_exists_274_seen [String]", || { let v = Has { x: "/no/a.b".to_string(), n: 1 }; let r = format!("{:?}", v.apath_x_as_ref_exists_274_seen()); r });
    t.one("g0::Has::apath_x_as_ref_exists_274_seen [PathBuf]", || { let v = Has { x: PathBuf::from("/no/a.b"), n: 1 }; let r = format!("{:?}", v.apath_x_as_ref_exists_274_seen()); r });
    t.one("g0::Has::apath_x_as_ref_exists_274_seen [Path]", || { let v = Has { x: Path::new("/no/a.b"), n: 1 }; let r = format!("{:?}", v.apath_x_as_ref_exists_274_seen()); r });
    t.one("g0::Has::apath_x_as_ref_exists_274_seen [ref]", || { let v = Has { x: &PathBuf::from("/no/a.b"), n: 1 }; let r = format!("{:?}", v.apath_x_as_ref_exists_274_seen()); r });
    t.one("g0::apath_x_as_ref_extension_is_some_282_own [str]", || {  let r = format!("{:?}", apath_x_as_ref_extension_is_some_282_own("/no/a.b")); r });
    t.one("g0::apath_x_as_ref_extension_is_some_282_own [String]", || {  let r = format!("{:?}", apath_x_as_ref_extension_is_some_282_own("/no/a.b".to_string())); r });
    t.one("g0::apath_x_as_ref_extension_is_some_282_own [PathBuf]", || {  let r = format!("{:?}", apath_x_as_ref_extension_is_some_282_own(PathBuf::from("/no/a.b"))); r });
    t.one("g0::apath_x_as_ref_extension_is_some_282_own [Path]", || {  let r = format!("{:?}", apath_x_as_ref_extension_is_some_282_own(Path::new("/no/a.b"))); r });
    t.one("g0::apath_x_as_ref_extension_is_some_282_own [ref]", || {  let r = format!("{:?}", apath_x_as_ref_extension_is_some_282_own(&PathBuf::from("/no/a.b"))); r });
    t.one("g0::apath_std_fs_read_to_string_x_is_err_286_impl [str]", || {  let r = format!("{:?}", apath_std_fs_read_to_string_x_is_err_286_impl(1, "/no/a.b")); r });
    t.one("g0::apath_std_fs_read_to_string_x_is_err_286_impl [String]", || {  let r = format!("{:?}", apath_std_fs_read_to_string_x_is_err_286_impl(1, "/no/a.b".to_string())); r });
    t.one("g0::apath_std_fs_read_to_string_x_is_err_286_impl [PathBuf]", || {  let r = format!("{:?}", apath_std_fs_read_to_string_x_is_err_286_impl(1, PathBuf::from("/no/a.b"))); r });
    t.one("g0::apath_std_fs_read_to_string_x_is_err_286_impl [Path]", || {  let r = format!("{:?}", apath_std_fs_read_to_string_x_is_err_286_impl(1, Path::new("/no/a.b"))); r });
    t.one("g0::apath_std_fs_read_to_string_x_is_err_286_impl [ref]", || {  let r = format!("{:?}", apath_std_fs_read_to_string_x_is_err_286_impl(1, &PathBuf::from("/no/a.b"))); r });
    t.one("g0::apath_std_fs_read_to_string_x_as_ref_290_ref [str]", || {  let r = format!("{:?}", apath_std_fs_read_to_string_x_as_ref_290_ref(&"/no/a.b")); r });
    t.one("g0::apath_std_fs_read_to_string_x_as_ref_290_ref [String]", || {  let r = format!("{:?}", apath_std_fs_read_to_string_x_as_ref_290_ref(&"/no/a.b".to_string())); r });
    t.one("g0::apath_std_fs_read_to_string_x_as_ref_290_ref [PathBuf]", || {  let r = format!("{:?}", apath_std_fs_read_to_string_x_as_ref_290_ref(&PathBuf::from("/no/a.b"))); r });
    t.one("g0::apath_std_fs_read_to_string_x_as_ref_290_ref [Path]", || {  let r = format!("{:?}", apath_std_fs_read_to_string_x_as_ref_290_ref(&Path::new("/no/a.b"))); r });
    t.one("g0::apath_std_fs_read_to_string_x_as_ref_290_ref [ref]", || {  let r = format!("{:?}", apath_std_fs_read_to_string_x_as_ref_290_ref(&&PathBuf::from("/no/a.b"))); r });
    t.one("g0::abytes_x_as_ref_0_297_own [str]", || {  let r = format!("{:?}", abytes_x_as_ref_0_297_own("ab")); r });
    t.one("g0::abytes_x_as_ref_0_297_own [String]", || {  let r = format!("{:?}", abytes_x_as_ref_0_297_own("ab".to_string())); r });
    t.one("g0::abytes_x_as_ref_0_297_own [Vec]", || {  let r = format!("{:?}", abytes_x_as_ref_0_297_own(vec![1u8, 2])); r });
    t.one("g0::abytes_x_as_ref_0_297_own [slice]", || {  let r = format!("{:?}", abytes_x_as_ref_0_297_own(&[3u8, 4][..])); r });
    t.one("g0::abytes_x_as_ref_0_297_own [arr]", || {  let r = format!("{:?}", abytes_x_as_ref_0_297_own([5u8, 6])); r });
    t.one("g0::Has::abytes_x_as_ref_to_vec_300_seen [str]", || { let v = Has { x: "ab", n: 1 }; let r = format!("{:?}", v.abytes_x_as_ref_to_vec_300_seen()); r });
    t.one("g0::Has::abytes_x_as_ref_to_vec_300_seen [String]", || { let v = Has { x: "ab".to_string(), n: 1 }; let r = format!("{:?}", v.abytes_x_as_ref_to_vec_300_seen()); r });
    t.one("g0::Has::abytes_x_as_ref_to_vec_300_seen [Vec]", || { let v = Has { x: vec![1u8, 2], n: 1 }; let r = format!("{:?}", v.abytes_x_as_ref_to_vec_300_seen()); r });
    t.one("g0::Has::abytes_x_as_ref_to_vec_300_seen [slice]", || { let v = Has { x: &[3u8, 4][..], n: 1 }; let r = format!("{:?}", v.abytes_x_as_ref_to_vec_300_seen()); r });
    t.one("g0::Has::abytes_x_as_ref_to_vec_300_seen [arr]", || { let v = Has { x: [5u8, 6], n: 1 }; let r = format!("{:?}", v.abytes_x_as_ref_to_vec_300_seen()); r });
    t.one("g0::abytes_x_as_ref_first_copied_306_ref [str]", || {  let r = format!("{:?}", abytes_x_as_ref_first_copied_306_ref(&"ab")); r });
    t.one("g0::abytes_x_as_ref_first_copied_306_ref [String]", || {  let r = format!("{:?}", abytes_x_as_ref_first_copied_306_ref(&"ab".to_string())); r });
    t.one("g0::abytes_x_as_ref_first_copied_306_ref [Vec]", || {  let r = format!("{:?}", abytes_x_as_ref_first_copied_306_ref(&vec![1u8, 2])); r });
    t.one("g0::abytes_x_as_ref_first_copied_306_ref [slice]", || {  let r = format!("{:?}", abytes_x_as_ref_first_copied_306_ref(&&[3u8, 4][..])); r });
    t.one("g0::abytes_x_as_ref_first_copied_306_ref [arr]", || {  let r = format!("{:?}", abytes_x_as_ref_first_copied_306_ref(&[5u8, 6])); r });
    t.one("g0::alist_x_as_ref_iter_map_o_o_n_sum_i6_312_own [Vec]", || {  let r = format!("{:?}", alist_x_as_ref_iter_map_o_o_n_sum_i6_312_own(vec![Own::new(1, "a"), Own::new(2, "b")])); r });
    t.one("g0::alist_x_as_ref_iter_map_o_o_n_sum_i6_312_own [arr]", || {  let r = format!("{:?}", alist_x_as_ref_iter_map_o_o_n_sum_i6_312_own([Own::new(3, "a")])); r });
    t.one("g0::Has::alist_x_as_ref_first_cloned_315_seen [Vec]", || { let v = Has { x: vec![Own::new(1, "a"), Own::new(2, "b")], n: 1 }; let r = format!("{:?}", v.alist_x_as_ref_first_cloned_315_seen()); r });
    t.one("g0::Has::alist_x_as_ref_first_cloned_315_seen [arr]", || { let v = Has { x: [Own::new(3, "a")], n: 1 }; let r = format!("{:?}", v.alist_x_as_ref_first_cloned_315_seen()); r });
    t.one("g0::dstr_x_len_322_own [String]", || {  let r = format!("{:?}", dstr_x_len_322_own("ab".to_string())); r });
    t.one("g0::dstr_x_len_322_own [Cow]", || {  let r = format!("{:?}", dstr_x_len_322_own(Cow::Borrowed("ab"))); r });
    t.one("g0::dstr_x_len_322_own [Box]", || {  let r = format!("{:?}", dstr_x_len_322_own(Box::<str>::from("ab"))); r });
    t.one("g0::dstr_x_ab_326_ref [String]", || {  let r = format!("{:?}", dstr_x_ab_326_ref(&"ab".to_string())); r });
    t.one("g0::dstr_x_ab_326_ref [Cow]", || {  let r = format!("{:?}", dstr_x_ab_326_ref(&Cow::Borrowed("ab"))); r });
    t.one("g0::dstr_x_ab_326_ref [Box]", || {  let r = format!("{:?}", dstr_x_ab_326_ref(&Box::<str>::from("ab"))); r });
    t.one("g0::Has::show_x_to_string_328_seen [i32]", || { let v = Has { x: 3, n: 1 }; let r = format!("{:?}", v.show_x_to_string_328_seen()); r });
    t.one("g0::Has::show_x_to_string_328_seen [str]", || { let v = Has { x: "a", n: 1 }; let r = format!("{:?}", v.show_x_to_string_328_seen()); r });
    t.one("g0::Has::show_x_to_string_328_seen [String]", || { let v = Has { x: "b".to_string(), n: 1 }; let r = format!("{:?}", v.show_x_to_string_328_seen()); r });
    t.one("g0::Has::show_x_to_string_328_seen [f64]", || { let v = Has { x: 1.5, n: 1 }; let r = format!("{:?}", v.show_x_to_string_328_seen()); r });
    t.one("g0::Has::show_x_to_string_328_seen [char]", || { let v = Has { x: 'c', n: 1 }; let r = format!("{:?}", v.show_x_to_string_328_seen()); r });
    t.one("g0::Has::show_x_to_string_328_seen [Own]", || { let v = Has { x: Own::new(1, "o"), n: 1 }; let r = format!("{:?}", v.show_x_to_string_328_seen()); r });
    t.one("g0::Has::show_x_to_string_328_seen [box]", || { let v = Has { x: Box::new(Own::new(1, "o")), n: 1 }; let r = format!("{:?}", v.show_x_to_string_328_seen()); r });
    t.one("g0::Has::show_x_to_string_328_seen [ref]", || { let v = Has { x: &Own::new(1, "o"), n: 1 }; let r = format!("{:?}", v.show_x_to_string_328_seen()); r });
    t.one("g0::Has::show_x_to_string_328_seen [args]", || { let v = Has { x: true, n: 1 }; let r = format!("{:?}", v.show_x_to_string_328_seen()); r });
    t.one("g0::show_format_6_x_336_impl [i32]", || {  let r = format!("{:?}", show_format_6_x_336_impl(1, 3)); r });
    t.one("g0::show_format_6_x_336_impl [str]", || {  let r = format!("{:?}", show_format_6_x_336_impl(1, "a")); r });
    t.one("g0::show_format_6_x_336_impl [String]", || {  let r = format!("{:?}", show_format_6_x_336_impl(1, "b".to_string())); r });
    t.one("g0::show_format_6_x_336_impl [f64]", || {  let r = format!("{:?}", show_format_6_x_336_impl(1, 1.5)); r });
    t.one("g0::show_format_6_x_336_impl [char]", || {  let r = format!("{:?}", show_format_6_x_336_impl(1, 'c')); r });
    t.one("g0::show_format_6_x_336_impl [Own]", || {  let r = format!("{:?}", show_format_6_x_336_impl(1, Own::new(1, "o"))); r });
    t.one("g0::show_format_6_x_336_impl [box]", || {  let r = format!("{:?}", show_format_6_x_336_impl(1, Box::new(Own::new(1, "o")))); r });
    t.one("g0::show_format_6_x_336_impl [ref]", || {  let r = format!("{:?}", show_format_6_x_336_impl(1, &Own::new(1, "o"))); r });
    t.one("g0::show_format_6_x_336_impl [args]", || {  let r = format!("{:?}", show_format_6_x_336_impl(1, true)); r });
    t.one("g0::show_x_to_string_len_342_own [i32]", || {  let r = format!("{:?}", show_x_to_string_len_342_own(3)); r });
    t.one("g0::show_x_to_string_len_342_own [str]", || {  let r = format!("{:?}", show_x_to_string_len_342_own("a")); r });
    t.one("g0::show_x_to_string_len_342_own [String]", || {  let r = format!("{:?}", show_x_to_string_len_342_own("b".to_string())); r });
    t.one("g0::show_x_to_string_len_342_own [f64]", || {  let r = format!("{:?}", show_x_to_string_len_342_own(1.5)); r });
    t.one("g0::show_x_to_string_len_342_own [char]", || {  let r = format!("{:?}", show_x_to_string_len_342_own('c')); r });
    t.one("g0::show_x_to_string_len_342_own [Own]", || {  let r = format!("{:?}", show_x_to_string_len_342_own(Own::new(1, "o"))); r });
    t.one("g0::show_x_to_string_len_342_own [box]", || {  let r = format!("{:?}", show_x_to_string_len_342_own(Box::new(Own::new(1, "o")))); r });
    t.one("g0::show_x_to_string_len_342_own [ref]", || {  let r = format!("{:?}", show_x_to_string_len_342_own(&Own::new(1, "o"))); r });
    t.one("g0::show_x_to_string_len_342_own [args]", || {  let r = format!("{:?}", show_x_to_string_len_342_own(true)); r });
    t.one("g0::show_let_mut_s_string_new_s_push_st_345_ref [i32]", || {  let r = format!("{:?}", show_let_mut_s_string_new_s_push_st_345_ref(&3)); r });
    t.one("g0::show_let_mut_s_string_new_s_push_st_345_ref [str]", || {  let r = format!("{:?}", show_let_mut_s_string_new_s_push_st_345_ref(&"a")); r });
    t.one("g0::show_let_mut_s_string_new_s_push_st_345_ref [String]", || {  let r = format!("{:?}", show_let_mut_s_string_new_s_push_st_345_ref(&"b".to_string())); r });
    t.one("g0::show_let_mut_s_string_new_s_push_st_345_ref [f64]", || {  let r = format!("{:?}", show_let_mut_s_string_new_s_push_st_345_ref(&1.5)); r });
    t.one("g0::show_let_mut_s_string_new_s_push_st_345_ref [char]", || {  let r = format!("{:?}", show_let_mut_s_string_new_s_push_st_345_ref(&'c')); r });
    t.one("g0::show_let_mut_s_string_new_s_push_st_345_ref [Own]", || {  let r = format!("{:?}", show_let_mut_s_string_new_s_push_st_345_ref(&Own::new(1, "o"))); r });
    t.one("g0::show_let_mut_s_string_new_s_push_st_345_ref [box]", || {  let r = format!("{:?}", show_let_mut_s_string_new_s_push_st_345_ref(&Box::new(Own::new(1, "o")))); r });
    t.one("g0::show_let_mut_s_string_new_s_push_st_345_ref [ref]", || {  let r = format!("{:?}", show_let_mut_s_string_new_s_push_st_345_ref(&&Own::new(1, "o"))); r });
    t.one("g0::show_let_mut_s_string_new_s_push_st_345_ref [args]", || {  let r = format!("{:?}", show_let_mut_s_string_new_s_push_st_345_ref(&true)); r });
    t.one("g0::dbg_format_x_351_impl [i32]", || {  let r = format!("{:?}", dbg_format_x_351_impl(1, 3)); r });
    t.one("g0::dbg_format_x_351_impl [str]", || {  let r = format!("{:?}", dbg_format_x_351_impl(1, "a")); r });
    t.one("g0::dbg_format_x_351_impl [String]", || {  let r = format!("{:?}", dbg_format_x_351_impl(1, "b".to_string())); r });
    t.one("g0::dbg_format_x_351_impl [f64]", || {  let r = format!("{:?}", dbg_format_x_351_impl(1, 1.5)); r });
    t.one("g0::dbg_format_x_351_impl [char]", || {  let r = format!("{:?}", dbg_format_x_351_impl(1, 'c')); r });
    t.one("g0::dbg_format_x_351_impl [Own]", || {  let r = format!("{:?}", dbg_format_x_351_impl(1, Own::new(1, "o"))); r });
    t.one("g0::dbg_format_x_351_impl [box]", || {  let r = format!("{:?}", dbg_format_x_351_impl(1, Box::new(Own::new(1, "o")))); r });
    t.one("g0::dbg_format_x_351_impl [ref]", || {  let r = format!("{:?}", dbg_format_x_351_impl(1, &Own::new(1, "o"))); r });
    t.one("g0::dbg_format_x_351_impl [args]", || {  let r = format!("{:?}", dbg_format_x_351_impl(1, true)); r });
    t.one("g0::dbg_format_x_351_impl [vec]", || {  let r = format!("{:?}", dbg_format_x_351_impl(1, vec![1, 2])); r });
    t.one("g0::dbg_format_x_351_impl [opt]", || {  let r = format!("{:?}", dbg_format_x_351_impl(1, Some(Own::new(1, "o")))); r });
    t.one("g0::dbg_format_x_351_impl [pair]", || {  let r = format!("{:?}", dbg_format_x_351_impl(1, Pair(1, 2))); r });
    t.one("g0::dbg_format_x_351_impl [kind]", || {  let r = format!("{:?}", dbg_format_x_351_impl(1, Kind::Two(2))); r });
    t.one("g0::dbg_format_x_351_impl [tup]", || {  let r = format!("{:?}", dbg_format_x_351_impl(1, (1, "a".to_string()))); r });
    t.one("g0::dbg_let_l_vec_x_format_l_357_own [i32]", || {  let r = format!("{:?}", dbg_let_l_vec_x_format_l_357_own(3)); r });
    t.one("g0::dbg_let_l_vec_x_format_l_357_own [str]", || {  let r = format!("{:?}", dbg_let_l_vec_x_format_l_357_own("a")); r });
    t.one("g0::dbg_let_l_vec_x_format_l_357_own [String]", || {  let r = format!("{:?}", dbg_let_l_vec_x_format_l_357_own("b".to_string())); r });
    t.one("g0::dbg_let_l_vec_x_format_l_357_own [f64]", || {  let r = format!("{:?}", dbg_let_l_vec_x_format_l_357_own(1.5)); r });
    t.one("g0::dbg_let_l_vec_x_format_l_357_own [char]", || {  let r = format!("{:?}", dbg_let_l_vec_x_format_l_357_own('c')); r });
    t.one("g0::dbg_let_l_vec_x_format_l_357_own [Own]", || {  let r = format!("{:?}", dbg_let_l_vec_x_format_l_357_own(Own::new(1, "o"))); r });
    t.one("g0::dbg_let_l_vec_x_format_l_357_own [box]", || {  let r = format!("{:?}", dbg_let_l_vec_x_format_l_357_own(Box::new(Own::new(1, "o")))); r });
    t.one("g0::dbg_let_l_vec_x_format_l_357_own [ref]", || {  let r = format!("{:?}", dbg_let_l_vec_x_format_l_357_own(&Own::new(1, "o"))); r });
    t.one("g0::dbg_let_l_vec_x_format_l_357_own [args]", || {  let r = format!("{:?}", dbg_let_l_vec_x_format_l_357_own(true)); r });
    t.one("g0::dbg_let_l_vec_x_format_l_357_own [vec]", || {  let r = format!("{:?}", dbg_let_l_vec_x_format_l_357_own(vec![1, 2])); r });
    t.one("g0::dbg_let_l_vec_x_format_l_357_own [opt]", || {  let r = format!("{:?}", dbg_let_l_vec_x_format_l_357_own(Some(Own::new(1, "o")))); r });
    t.one("g0::dbg_let_l_vec_x_format_l_357_own [pair]", || {  let r = format!("{:?}", dbg_let_l_vec_x_format_l_357_own(Pair(1, 2))); r });
    t.one("g0::dbg_let_l_vec_x_format_l_357_own [kind]", || {  let r = format!("{:?}", dbg_let_l_vec_x_format_l_357_own(Kind::Two(2))); r });
    t.one("g0::dbg_let_l_vec_x_format_l_357_own [tup]", || {  let r = format!("{:?}", dbg_let_l_vec_x_format_l_357_own((1, "a".to_string()))); r });
    t.one("g0::cln_let_l_vec_x_clone_x_clone_form_362_own [i32]", || {  let r = format!("{:?}", cln_let_l_vec_x_clone_x_clone_form_362_own(3)); r });
    t.one("g0::cln_let_l_vec_x_clone_x_clone_form_362_own [str]", || {  let r = format!("{:?}", cln_let_l_vec_x_clone_x_clone_form_362_own("a")); r });
    t.one("g0::cln_let_l_vec_x_clone_x_clone_form_362_own [String]", || {  let r = format!("{:?}", cln_let_l_vec_x_clone_x_clone_form_362_own("b".to_string())); r });
    t.one("g0::cln_let_l_vec_x_clone_x_clone_form_362_own [f64]", || {  let r = format!("{:?}", cln_let_l_vec_x_clone_x_clone_form_362_own(1.5)); r });
    t.one("g0::cln_let_l_vec_x_clone_x_clone_form_362_own [char]", || {  let r = format!("{:?}", cln_let_l_vec_x_clone_x_clone_form_362_own('c')); r });
    t.one("g0::cln_let_l_vec_x_clone_x_clone_form_362_own [Own]", || {  let r = format!("{:?}", cln_let_l_vec_x_clone_x_clone_form_362_own(Own::new(1, "o"))); r });
    t.one("g0::cln_let_l_vec_x_clone_x_clone_form_362_own [box]", || {  let r = format!("{:?}", cln_let_l_vec_x_clone_x_clone_form_362_own(Box::new(Own::new(1, "o")))); r });
    t.one("g0::cln_let_l_vec_x_clone_x_clone_form_362_own [ref]", || {  let r = format!("{:?}", cln_let_l_vec_x_clone_x_clone_form_362_own(&Own::new(1, "o"))); r });
    t.one("g0::cln_let_l_vec_x_clone_x_clone_form_362_own [args]", || {  let r = format!("{:?}", cln_let_l_vec_x_clone_x_clone_form_362_own(true)); r });
    t.one("g0::cln_let_l_vec_x_clone_x_clone_form_362_own [vec]", || {  let r = format!("{:?}", cln_let_l_vec_x_clone_x_clone_form_362_own(vec![1, 2])); r });
    t.one("g0::cln_let_l_vec_x_clone_x_clone_form_362_own [opt]", || {  let r = format!("{:?}", cln_let_l_vec_x_clone_x_clone_form_362_own(Some(Own::new(1, "o")))); r });
    t.one("g0::cln_let_l_vec_x_clone_x_clone_form_362_own [pair]", || {  let r = format!("{:?}", cln_let_l_vec_x_clone_x_clone_form_362_own(Pair(1, 2))); r });
    t.one("g0::cln_let_l_vec_x_clone_x_clone_form_362_own [kind]", || {  let r = format!("{:?}", cln_let_l_vec_x_clone_x_clone_form_362_own(Kind::Two(2))); r });
    t.one("g0::cln_let_l_vec_x_clone_x_clone_form_362_own [tup]", || {  let r = format!("{:?}", cln_let_l_vec_x_clone_x_clone_form_362_own((1, "a".to_string()))); r });
    t.one("g0::Has::cln_format_some_x_clone_365_seen [i32]", || { let v = Has { x: 3, n: 1 }; let r = format!("{:?}", v.cln_format_some_x_clone_365_seen()); r });
    t.one("g0::Has::cln_format_some_x_clone_365_seen [str]", || { let v = Has { x: "a", n: 1 }; let r = format!("{:?}", v.cln_format_some_x_clone_365_seen()); r });
    t.one("g0::Has::cln_format_some_x_clone_365_seen [String]", || { let v = Has { x: "b".to_string(), n: 1 }; let r = format!("{:?}", v.cln_format_some_x_clone_365_seen()); r });
    t.one("g0::Has::cln_format_some_x_clone_365_seen [f64]", || { let v = Has { x: 1.5, n: 1 }; let r = format!("{:?}", v.cln_format_some_x_clone_365_seen()); r });
    t.one("g0::Has::cln_format_some_x_clone_365_seen [char]", || { let v = Has { x: 'c', n: 1 }; let r = format!("{:?}", v.cln_format_some_x_clone_365_seen()); r });
    t.one("g0::Has::cln_format_some_x_clone_365_seen [Own]", || { let v = Has { x: Own::new(1, "o"), n: 1 }; let r = format!("{:?}", v.cln_format_some_x_clone_365_seen()); r });
    t.one("g0::Has::cln_format_some_x_clone_365_seen [box]", || { let v = Has { x: Box::new(Own::new(1, "o")), n: 1 }; let r = format!("{:?}", v.cln_format_some_x_clone_365_seen()); r });
    t.one("g0::Has::cln_format_some_x_clone_365_seen [ref]", || { let v = Has { x: &Own::new(1, "o"), n: 1 }; let r = format!("{:?}", v.cln_format_some_x_clone_365_seen()); r });
    t.one("g0::Has::cln_format_some_x_clone_365_seen [args]", || { let v = Has { x: true, n: 1 }; let r = format!("{:?}", v.cln_format_some_x_clone_365_seen()); r });
    t.one("g0::Has::cln_format_some_x_clone_365_seen [vec]", || { let v = Has { x: vec![1, 2], n: 1 }; let r = format!("{:?}", v.cln_format_some_x_clone_365_seen()); r });
    t.one("g0::Has::cln_format_some_x_clone_365_seen [opt]", || { let v = Has { x: Some(Own::new(1, "o")), n: 1 }; let r = format!("{:?}", v.cln_format_some_x_clone_365_seen()); r });
    t.one("g0::Has::cln_format_some_x_clone_365_seen [pair]", || { let v = Has { x: Pair(1, 2), n: 1 }; let r = format!("{:?}", v.cln_format_some_x_clone_365_seen()); r });
    t.one("g0::Has::cln_format_some_x_clone_365_seen [kind]", || { let v = Has { x: Kind::Two(2), n: 1 }; let r = format!("{:?}", v.cln_format_some_x_clone_365_seen()); r });
    t.one("g0::Has::cln_format_some_x_clone_365_seen [tup]", || { let v = Has { x: (1, "a".to_string()), n: 1 }; let r = format!("{:?}", v.cln_format_some_x_clone_365_seen()); r });
    t.one("g0::Has::trait_x_area_368_seen [Own]", || { let v = Has { x: Own::new(4, "o"), n: 1 }; let r = format!("{:?}", v.trait_x_area_368_seen()); r });
    t.one("g0::Has::trait_x_area_368_seen [Pair]", || { let v = Has { x: Pair(2, 3), n: 1 }; let r = format!("{:?}", v.trait_x_area_368_seen()); r });
    t.one("g0::Has::trait_x_area_368_seen [i32]", || { let v = Has { x: 5, n: 1 }; let r = format!("{:?}", v.trait_x_area_368_seen()); r });
    t.one("g0::Has::trait_x_area_368_seen [String]", || { let v = Has { x: "abc".to_string(), n: 1 }; let r = format!("{:?}", v.trait_x_area_368_seen()); r });
    t.one("g0::Has::trait_x_area_368_seen [ref]", || { let v = Has { x: &Own::new(4, "o"), n: 1 }; let r = format!("{:?}", v.trait_x_area_368_seen()); r });
    t.one("g0::Has::trait_x_area_368_seen [box]", || { let v = Has { x: Box::new(Pair(1, 2)), n: 1 }; let r = format!("{:?}", v.trait_x_area_368_seen()); r });
    t.one("g0::Has::trait_x_area_368_seen [vec]", || { let v = Has { x: vec![Pair(1, 1), Pair(2, 2)], n: 1 }; let r = format!("{:?}", v.trait_x_area_368_seen()); r });
    t.one("g0::Has::trait_x_area_1_373_seen [Own]", || { let v = Has { x: Own::new(4, "o"), n: 1 }; let r = format!("{:?}", v.trait_x_area_1_373_seen()); r });
    t.one("g0::Has::trait_x_area_1_373_seen [Pair]", || { let v = Has { x: Pair(2, 3), n: 1 }; let r = format!("{:?}", v.trait_x_area_1_373_seen()); r });
    t.one("g0::Has::trait_x_area_1_373_seen [i32]", || { let v = Has { x: 5, n: 1 }; let r = format!("{:?}", v.trait_x_area_1_373_seen()); r });
    t.one("g0::Has::trait_x_area_1_373_seen [String]", || { let v = Has { x: "abc".to_string(), n: 1 }; let r = format!("{:?}", v.trait_x_area_1_373_seen()); r });
    t.one("g0::Has::trait_x_area_1_373_seen [ref]", || { let v = Has { x: &Own::new(4, "o"), n: 1 }; let r = format!("{:?}", v.trait_x_area_1_373_seen()); r });
    t.one("g0::Has::trait_x_area_1_373_seen [box]", || { let v = Has { x: Box::new(Pair(1, 2)), n: 1 }; let r = format!("{:?}", v.trait_x_area_1_373_seen()); r });
    t.one("g0::Has::trait_x_area_1_373_seen [vec]", || { let v = Has { x: vec![Pair(1, 1), Pair(2, 2)], n: 1 }; let r = format!("{:?}", v.trait_x_area_1_373_seen()); r });
    t.one("g0::Has::trait_x_name_378_seen [Own]", || { let v = Has { x: Own::new(4, "o"), n: 1 }; let r = format!("{:?}", v.trait_x_name_378_seen()); r });
    t.one("g0::Has::trait_x_name_378_seen [Pair]", || { let v = Has { x: Pair(2, 3), n: 1 }; let r = format!("{:?}", v.trait_x_name_378_seen()); r });
    t.one("g0::Has::trait_x_name_378_seen [i32]", || { let v = Has { x: 5, n: 1 }; let r = format!("{:?}", v.trait_x_name_378_seen()); r });
    t.one("g0::Has::trait_x_name_378_seen [String]", || { let v = Has { x: "abc".to_string(), n: 1 }; let r = format!("{:?}", v.trait_x_name_378_seen()); r });
    t.one("g0::Has::trait_x_name_378_seen [ref]", || { let v = Has { x: &Own::new(4, "o"), n: 1 }; let r = format!("{:?}", v.trait_x_name_378_seen()); r });
    t.one("g0::Has::trait_x_name_378_seen [box]", || { let v = Has { x: Box::new(Pair(1, 2)), n: 1 }; let r = format!("{:?}", v.trait_x_name_378_seen()); r });
    t.one("g0::Has::trait_x_name_378_seen [vec]", || { let v = Has { x: vec![Pair(1, 1), Pair(2, 2)], n: 1 }; let r = format!("{:?}", v.trait_x_name_378_seen()); r });
    t.one("g0::Has::trait_x_twice_383_seen [Own]", || { let v = Has { x: Own::new(4, "o"), n: 1 }; let r = format!("{:?}", v.trait_x_twice_383_seen()); r });
    t.one("g0::Has::trait_x_twice_383_seen [Pair]", || { let v = Has { x: Pair(2, 3), n: 1 }; let r = format!("{:?}", v.trait_x_twice_383_seen()); r });
    t.one("g0::Has::trait_x_twice_383_seen [i32]", || { let v = Has { x: 5, n: 1 }; let r = format!("{:?}", v.trait_x_twice_383_seen()); r });
    t.one("g0::Has::trait_x_twice_383_seen [String]", || { let v = Has { x: "abc".to_string(), n: 1 }; let r = format!("{:?}", v.trait_x_twice_383_seen()); r });
    t.one("g0::Has::trait_x_twice_383_seen [ref]", || { let v = Has { x: &Own::new(4, "o"), n: 1 }; let r = format!("{:?}", v.trait_x_twice_383_seen()); r });
    t.one("g0::Has::trait_x_twice_383_seen [box]", || { let v = Has { x: Box::new(Pair(1, 2)), n: 1 }; let r = format!("{:?}", v.trait_x_twice_383_seen()); r });
    t.one("g0::Has::trait_x_twice_383_seen [vec]", || { let v = Has { x: vec![Pair(1, 1), Pair(2, 2)], n: 1 }; let r = format!("{:?}", v.trait_x_twice_383_seen()); r });
    t.one("g0::Has::trait_format_x_name_x_area_388_seen [Own]", || { let v = Has { x: Own::new(4, "o"), n: 1 }; let r = format!("{:?}", v.trait_format_x_name_x_area_388_seen()); r });
    t.one("g0::Has::trait_format_x_name_x_area_388_seen [Pair]", || { let v = Has { x: Pair(2, 3), n: 1 }; let r = format!("{:?}", v.trait_format_x_name_x_area_388_seen()); r });
    t.one("g0::Has::trait_format_x_name_x_area_388_seen [i32]", || { let v = Has { x: 5, n: 1 }; let r = format!("{:?}", v.trait_format_x_name_x_area_388_seen()); r });
    t.one("g0::Has::trait_format_x_name_x_area_388_seen [String]", || { let v = Has { x: "abc".to_string(), n: 1 }; let r = format!("{:?}", v.trait_format_x_name_x_area_388_seen()); r });
    t.one("g0::Has::trait_format_x_name_x_area_388_seen [ref]", || { let v = Has { x: &Own::new(4, "o"), n: 1 }; let r = format!("{:?}", v.trait_format_x_name_x_area_388_seen()); r });
    t.one("g0::Has::trait_format_x_name_x_area_388_seen [box]", || { let v = Has { x: Box::new(Pair(1, 2)), n: 1 }; let r = format!("{:?}", v.trait_format_x_name_x_area_388_seen()); r });
    t.one("g0::Has::trait_format_x_name_x_area_388_seen [vec]", || { let v = Has { x: vec![Pair(1, 1), Pair(2, 2)], n: 1 }; let r = format!("{:?}", v.trait_format_x_name_x_area_388_seen()); r });
    t.one("g0::loud_x_loud_len_396_ref [i32]", || {  let r = format!("{:?}", loud_x_loud_len_396_ref(&3)); r });
    t.one("g0::loud_x_loud_len_396_ref [str]", || {  let r = format!("{:?}", loud_x_loud_len_396_ref(&"a")); r });
    t.one("g0::loud_x_loud_len_396_ref [String]", || {  let r = format!("{:?}", loud_x_loud_len_396_ref(&"b".to_string())); r });
    t.one("g0::loud_x_loud_len_396_ref [f64]", || {  let r = format!("{:?}", loud_x_loud_len_396_ref(&1.5)); r });
    t.one("g0::loud_x_loud_len_396_ref [char]", || {  let r = format!("{:?}", loud_x_loud_len_396_ref(&'c')); r });
    t.one("g0::loud_x_loud_len_396_ref [Own]", || {  let r = format!("{:?}", loud_x_loud_len_396_ref(&Own::new(1, "o"))); r });
    t.one("g0::ord_let_mut_l_vec_x_clone_x_l_sort_407_own [i32]", || {  let r = format!("{:?}", ord_let_mut_l_vec_x_clone_x_l_sort_407_own(3)); r });
    t.one("g0::ord_let_mut_l_vec_x_clone_x_l_sort_407_own [String]", || {  let r = format!("{:?}", ord_let_mut_l_vec_x_clone_x_l_sort_407_own("a".to_string())); r });
    t.one("g0::ord_let_mut_l_vec_x_clone_x_l_sort_407_own [Odd]", || {  let r = format!("{:?}", ord_let_mut_l_vec_x_clone_x_l_sort_407_own(Odd(3))); r });
    t.one("g0::ord_let_mut_l_vec_x_clone_x_l_sort_407_own [Own]", || {  let r = format!("{:?}", ord_let_mut_l_vec_x_clone_x_l_sort_407_own(Own::new(1, "o"))); r });
    t.one("g0::eq_vec_x_contains_x_411_ref [i32]", || {  let r = format!("{:?}", eq_vec_x_contains_x_411_ref(&3)); r });
    t.one("g0::eq_vec_x_contains_x_411_ref [f64]", || {  let r = format!("{:?}", eq_vec_x_contains_x_411_ref(&f64::NAN)); r });
    t.one("g0::eq_vec_x_contains_x_411_ref [String]", || {  let r = format!("{:?}", eq_vec_x_contains_x_411_ref(&"a".to_string())); r });
    t.one("g0::eq_vec_x_contains_x_411_ref [Odd]", || {  let r = format!("{:?}", eq_vec_x_contains_x_411_ref(&Odd(3))); r });
    t.one("g0::eq_vec_x_contains_x_411_ref [vec]", || {  let r = format!("{:?}", eq_vec_x_contains_x_411_ref(&vec![Own::new(1, "o")])); r });
    t.one("g0::Stack::m_self_items_get_i_417 [i32]", || { let mut v: Stack<i32> = Stack { items: vec![3, 1, 2], top: 3 }; let r = format!("{:?}", v.m_self_items_get_i_417(1)); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_self_items_get_i_417 [String]", || { let mut v: Stack<String> = Stack { items: vec!["cc".to_string(), "a".to_string(), "b".to_string()], top: 3 }; let r = format!("{:?}", v.m_self_items_get_i_417(1)); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_self_items_get_i_417 [Own]", || { let mut v: Stack<Own> = Stack { items: vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b")], top: 3 }; let r = format!("{:?}", v.m_self_items_get_i_417(1)); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_self_items_get_i_417 [Odd]", || { let mut v: Stack<Odd> = Stack { items: vec![Odd(3), Odd(-1), Odd(2)], top: 3 }; let r = format!("{:?}", v.m_self_items_get_i_417(1)); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_self_items_get_i_417 [opt]", || { let mut v: Stack<Option<Kind>> = Stack { items: vec![Some(Kind::Two(1)), None, Some(Kind::One)], top: 3 }; let r = format!("{:?}", v.m_self_items_get_i_417(1)); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_self_items_get_i_417 [box]", || { let mut v: Stack<Box<Own>> = Stack { items: vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b"))], top: 3 }; let r = format!("{:?}", v.m_self_items_get_i_417(1)); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_let_x_self_items_pop_self_top__422 [i32]", || { let mut v: Stack<i32> = Stack { items: vec![3, 1, 2], top: 3 }; let r = format!("{:?}", v.m_let_x_self_items_pop_self_top__422()); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_let_x_self_items_pop_self_top__422 [String]", || { let mut v: Stack<String> = Stack { items: vec!["cc".to_string(), "a".to_string(), "b".to_string()], top: 3 }; let r = format!("{:?}", v.m_let_x_self_items_pop_self_top__422()); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_let_x_self_items_pop_self_top__422 [Own]", || { let mut v: Stack<Own> = Stack { items: vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b")], top: 3 }; let r = format!("{:?}", v.m_let_x_self_items_pop_self_top__422()); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_let_x_self_items_pop_self_top__422 [Odd]", || { let mut v: Stack<Odd> = Stack { items: vec![Odd(3), Odd(-1), Odd(2)], top: 3 }; let r = format!("{:?}", v.m_let_x_self_items_pop_self_top__422()); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_let_x_self_items_pop_self_top__422 [opt]", || { let mut v: Stack<Option<Kind>> = Stack { items: vec![Some(Kind::Two(1)), None, Some(Kind::One)], top: 3 }; let r = format!("{:?}", v.m_let_x_self_items_pop_self_top__422()); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_let_x_self_items_pop_self_top__422 [box]", || { let mut v: Stack<Box<Own>> = Stack { items: vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b"))], top: 3 }; let r = format!("{:?}", v.m_let_x_self_items_pop_self_top__422()); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_self_items_clear_427 [i32]", || { let mut v: Stack<i32> = Stack { items: vec![3, 1, 2], top: 3 }; let r = format!("{:?}", v.m_self_items_clear_427()); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_self_items_clear_427 [String]", || { let mut v: Stack<String> = Stack { items: vec!["cc".to_string(), "a".to_string(), "b".to_string()], top: 3 }; let r = format!("{:?}", v.m_self_items_clear_427()); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_self_items_clear_427 [Own]", || { let mut v: Stack<Own> = Stack { items: vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b")], top: 3 }; let r = format!("{:?}", v.m_self_items_clear_427()); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_self_items_clear_427 [Odd]", || { let mut v: Stack<Odd> = Stack { items: vec![Odd(3), Odd(-1), Odd(2)], top: 3 }; let r = format!("{:?}", v.m_self_items_clear_427()); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_self_items_clear_427 [opt]", || { let mut v: Stack<Option<Kind>> = Stack { items: vec![Some(Kind::Two(1)), None, Some(Kind::One)], top: 3 }; let r = format!("{:?}", v.m_self_items_clear_427()); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_self_items_clear_427 [box]", || { let mut v: Stack<Box<Own>> = Stack { items: vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b"))], top: 3 }; let r = format!("{:?}", v.m_self_items_clear_427()); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_match_self_items_first_mut_som_432 [i32]", || { let mut v: Stack<i32> = Stack { items: vec![3, 1, 2], top: 3 }; let r = format!("{:?}", v.m_match_self_items_first_mut_som_432(1)); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_match_self_items_first_mut_som_432 [String]", || { let mut v: Stack<String> = Stack { items: vec!["cc".to_string(), "a".to_string(), "b".to_string()], top: 3 }; let r = format!("{:?}", v.m_match_self_items_first_mut_som_432("a".to_string())); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_match_self_items_first_mut_som_432 [Own]", || { let mut v: Stack<Own> = Stack { items: vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b")], top: 3 }; let r = format!("{:?}", v.m_match_self_items_first_mut_som_432(Own::new(1, "a"))); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_match_self_items_first_mut_som_432 [Odd]", || { let mut v: Stack<Odd> = Stack { items: vec![Odd(3), Odd(-1), Odd(2)], top: 3 }; let r = format!("{:?}", v.m_match_self_items_first_mut_som_432(Odd(-1))); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_match_self_items_first_mut_som_432 [opt]", || { let mut v: Stack<Option<Kind>> = Stack { items: vec![Some(Kind::Two(1)), None, Some(Kind::One)], top: 3 }; let r = format!("{:?}", v.m_match_self_items_first_mut_som_432(None)); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_match_self_items_first_mut_som_432 [box]", || { let mut v: Stack<Box<Own>> = Stack { items: vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b"))], top: 3 }; let r = format!("{:?}", v.m_match_self_items_first_mut_som_432(Box::new(Own::new(1, "a")))); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_stack_top_0_self_437 [i32]", || { let mut v: Stack<i32> = Stack { items: vec![3, 1, 2], top: 3 }; let r = format!("{:?}", v.m_stack_top_0_self_437()); r });
    t.one("g0::Stack::m_stack_top_0_self_437 [String]", || { let mut v: Stack<String> = Stack { items: vec!["cc".to_string(), "a".to_string(), "b".to_string()], top: 3 }; let r = format!("{:?}", v.m_stack_top_0_self_437()); r });
    t.one("g0::Stack::m_stack_top_0_self_437 [Own]", || { let mut v: Stack<Own> = Stack { items: vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b")], top: 3 }; let r = format!("{:?}", v.m_stack_top_0_self_437()); r });
    t.one("g0::Stack::m_stack_top_0_self_437 [Odd]", || { let mut v: Stack<Odd> = Stack { items: vec![Odd(3), Odd(-1), Odd(2)], top: 3 }; let r = format!("{:?}", v.m_stack_top_0_self_437()); r });
    t.one("g0::Stack::m_stack_top_0_self_437 [opt]", || { let mut v: Stack<Option<Kind>> = Stack { items: vec![Some(Kind::Two(1)), None, Some(Kind::One)], top: 3 }; let r = format!("{:?}", v.m_stack_top_0_self_437()); r });
    t.one("g0::Stack::m_stack_top_0_self_437 [box]", || { let mut v: Stack<Box<Own>> = Stack { items: vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b"))], top: 3 }; let r = format!("{:?}", v.m_stack_top_0_self_437()); r });
    t.one("g0::Stack::m_self_items_clone_442 [i32]", || { let mut v: Stack<i32> = Stack { items: vec![3, 1, 2], top: 3 }; let r = format!("{:?}", v.m_self_items_clone_442()); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_self_items_clone_442 [String]", || { let mut v: Stack<String> = Stack { items: vec!["cc".to_string(), "a".to_string(), "b".to_string()], top: 3 }; let r = format!("{:?}", v.m_self_items_clone_442()); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_self_items_clone_442 [Own]", || { let mut v: Stack<Own> = Stack { items: vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b")], top: 3 }; let r = format!("{:?}", v.m_self_items_clone_442()); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_self_items_clone_442 [Odd]", || { let mut v: Stack<Odd> = Stack { items: vec![Odd(3), Odd(-1), Odd(2)], top: 3 }; let r = format!("{:?}", v.m_self_items_clone_442()); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_self_items_clone_442 [opt]", || { let mut v: Stack<Option<Kind>> = Stack { items: vec![Some(Kind::Two(1)), None, Some(Kind::One)], top: 3 }; let r = format!("{:?}", v.m_self_items_clone_442()); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_self_items_clone_442 [box]", || { let mut v: Stack<Box<Own>> = Stack { items: vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b"))], top: 3 }; let r = format!("{:?}", v.m_self_items_clone_442()); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_self_items_contains_x_447 [i32]", || { let mut v: Stack<i32> = Stack { items: vec![3, 1, 2], top: 3 }; let r = format!("{:?}", v.m_self_items_contains_x_447(&1)); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_self_items_contains_x_447 [String]", || { let mut v: Stack<String> = Stack { items: vec!["cc".to_string(), "a".to_string(), "b".to_string()], top: 3 }; let r = format!("{:?}", v.m_self_items_contains_x_447(&"a".to_string())); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_self_items_contains_x_447 [Own]", || { let mut v: Stack<Own> = Stack { items: vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b")], top: 3 }; let r = format!("{:?}", v.m_self_items_contains_x_447(&Own::new(1, "a"))); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_self_items_contains_x_447 [Odd]", || { let mut v: Stack<Odd> = Stack { items: vec![Odd(3), Odd(-1), Odd(2)], top: 3 }; let r = format!("{:?}", v.m_self_items_contains_x_447(&Odd(-1))); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_self_items_contains_x_447 [opt]", || { let mut v: Stack<Option<Kind>> = Stack { items: vec![Some(Kind::Two(1)), None, Some(Kind::One)], top: 3 }; let r = format!("{:?}", v.m_self_items_contains_x_447(&None)); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_self_items_contains_x_447 [box]", || { let mut v: Stack<Box<Own>> = Stack { items: vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b"))], top: 3 }; let r = format!("{:?}", v.m_self_items_contains_x_447(&Box::new(Own::new(1, "a")))); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_let_mut_a_self_items_clone_a_s_452 [i32]", || { let mut v: Stack<i32> = Stack { items: vec![3, 1, 2], top: 3 }; let r = format!("{:?}", v.m_let_mut_a_self_items_clone_a_s_452()); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_let_mut_a_self_items_clone_a_s_452 [String]", || { let mut v: Stack<String> = Stack { items: vec!["cc".to_string(), "a".to_string(), "b".to_string()], top: 3 }; let r = format!("{:?}", v.m_let_mut_a_self_items_clone_a_s_452()); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_let_mut_a_self_items_clone_a_s_452 [Own]", || { let mut v: Stack<Own> = Stack { items: vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b")], top: 3 }; let r = format!("{:?}", v.m_let_mut_a_self_items_clone_a_s_452()); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_let_mut_a_self_items_clone_a_s_452 [Odd]", || { let mut v: Stack<Odd> = Stack { items: vec![Odd(3), Odd(-1), Odd(2)], top: 3 }; let r = format!("{:?}", v.m_let_mut_a_self_items_clone_a_s_452()); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_let_mut_a_self_items_clone_a_s_452 [opt]", || { let mut v: Stack<Option<Kind>> = Stack { items: vec![Some(Kind::Two(1)), None, Some(Kind::One)], top: 3 }; let r = format!("{:?}", v.m_let_mut_a_self_items_clone_a_s_452()); r + &format!(" | {:?}", v) });
    t.one("g0::Stack::m_let_mut_a_self_items_clone_a_s_452 [box]", || { let mut v: Stack<Box<Own>> = Stack { items: vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b"))], top: 3 }; let r = format!("{:?}", v.m_let_mut_a_self_items_clone_a_s_452()); r + &format!(" | {:?}", v) });
    t.one("g0::Table::m_self_map_get_k_457 [i32]", || { let mut v: Table<i32> = Table { map: BTreeMap::from([("a".to_string(), 3), ("b".to_string(), 1)]), last: Some(Box::new(2)) }; let r = format!("{:?}", v.m_self_map_get_k_457("b")); r + &format!(" | {:?}", v) });
    t.one("g0::Table::m_self_map_get_k_457 [String]", || { let mut v: Table<String> = Table { map: BTreeMap::from([("a".to_string(), "cc".to_string()), ("b".to_string(), "a".to_string())]), last: Some(Box::new("b".to_string())) }; let r = format!("{:?}", v.m_self_map_get_k_457("b")); r + &format!(" | {:?}", v) });
    t.one("g0::Table::m_self_map_get_k_457 [Own]", || { let mut v: Table<Own> = Table { map: BTreeMap::from([("a".to_string(), Own::new(3, "c")), ("b".to_string(), Own::new(1, "a"))]), last: Some(Box::new(Own::new(2, "b"))) }; let r = format!("{:?}", v.m_self_map_get_k_457("b")); r + &format!(" | {:?}", v) });
    t.one("g0::Table::m_self_map_get_k_457 [opt]", || { let mut v: Table<Option<Kind>> = Table { map: BTreeMap::from([("a".to_string(), Some(Kind::Two(1))), ("b".to_string(), None)]), last: Some(Box::new(Some(Kind::One))) }; let r = format!("{:?}", v.m_self_map_get_k_457("b")); r + &format!(" | {:?}", v) });
    t.one("g0::Table::m_self_map_insert_k_x_462 [i32]", || { let mut v: Table<i32> = Table { map: BTreeMap::from([("a".to_string(), 3), ("b".to_string(), 1)]), last: Some(Box::new(2)) }; let r = format!("{:?}", v.m_self_map_insert_k_x_462("z".to_string(), 1)); r + &format!(" | {:?}", v) });
    t.one("g0::Table::m_self_map_insert_k_x_462 [String]", || { let mut v: Table<String> = Table { map: BTreeMap::from([("a".to_string(), "cc".to_string()), ("b".to_string(), "a".to_string())]), last: Some(Box::new("b".to_string())) }; let r = format!("{:?}", v.m_self_map_insert_k_x_462("z".to_string(), "a".to_string())); r + &format!(" | {:?}", v) });
    t.one("g0::Table::m_self_map_insert_k_x_462 [Own]", || { let mut v: Table<Own> = Table { map: BTreeMap::from([("a".to_string(), Own::new(3, "c")), ("b".to_string(), Own::new(1, "a"))]), last: Some(Box::new(Own::new(2, "b"))) }; let r = format!("{:?}", v.m_self_map_insert_k_x_462("z".to_string(), Own::new(1, "a"))); r + &format!(" | {:?}", v) });
    t.one("g0::Table::m_self_map_insert_k_x_462 [opt]", || { let mut v: Table<Option<Kind>> = Table { map: BTreeMap::from([("a".to_string(), Some(Kind::Two(1))), ("b".to_string(), None)]), last: Some(Box::new(Some(Kind::One))) }; let r = format!("{:?}", v.m_self_map_insert_k_x_462("z".to_string(), None)); r + &format!(" | {:?}", v) });
    t.one("g0::Table::m_self_last_take_map_b_b_467 [i32]", || { let mut v: Table<i32> = Table { map: BTreeMap::from([("a".to_string(), 3), ("b".to_string(), 1)]), last: Some(Box::new(2)) }; let r = format!("{:?}", v.m_self_last_take_map_b_b_467()); r + &format!(" | {:?}", v) });
    t.one("g0::Table::m_self_last_take_map_b_b_467 [String]", || { let mut v: Table<String> = Table { map: BTreeMap::from([("a".to_string(), "cc".to_string()), ("b".to_string(), "a".to_string())]), last: Some(Box::new("b".to_string())) }; let r = format!("{:?}", v.m_self_last_take_map_b_b_467()); r + &format!(" | {:?}", v) });
    t.one("g0::Table::m_self_last_take_map_b_b_467 [Own]", || { let mut v: Table<Own> = Table { map: BTreeMap::from([("a".to_string(), Own::new(3, "c")), ("b".to_string(), Own::new(1, "a"))]), last: Some(Box::new(Own::new(2, "b"))) }; let r = format!("{:?}", v.m_self_last_take_map_b_b_467()); r + &format!(" | {:?}", v) });
    t.one("g0::Table::m_self_last_take_map_b_b_467 [opt]", || { let mut v: Table<Option<Kind>> = Table { map: BTreeMap::from([("a".to_string(), Some(Kind::Two(1))), ("b".to_string(), None)]), last: Some(Box::new(Some(Kind::One))) }; let r = format!("{:?}", v.m_self_last_take_map_b_b_467()); r + &format!(" | {:?}", v) });
    t.one("g0::Table::m_self_map_entry_k_or_default_472 [i32]", || { let mut v: Table<i32> = Table { map: BTreeMap::from([("a".to_string(), 3), ("b".to_string(), 1)]), last: Some(Box::new(2)) }; let r = format!("{:?}", v.m_self_map_entry_k_or_default_472("z".to_string())); r + &format!(" | {:?}", v) });
    t.one("g0::Table::m_self_map_entry_k_or_default_472 [String]", || { let mut v: Table<String> = Table { map: BTreeMap::from([("a".to_string(), "cc".to_string()), ("b".to_string(), "a".to_string())]), last: Some(Box::new("b".to_string())) }; let r = format!("{:?}", v.m_self_map_entry_k_or_default_472("z".to_string())); r + &format!(" | {:?}", v) });
    t.one("g0::Table::m_self_map_entry_k_or_default_472 [Own]", || { let mut v: Table<Own> = Table { map: BTreeMap::from([("a".to_string(), Own::new(3, "c")), ("b".to_string(), Own::new(1, "a"))]), last: Some(Box::new(Own::new(2, "b"))) }; let r = format!("{:?}", v.m_self_map_entry_k_or_default_472("z".to_string())); r + &format!(" | {:?}", v) });
    t.one("g0::Table::m_self_map_entry_k_or_default_472 [opt]", || { let mut v: Table<Option<Kind>> = Table { map: BTreeMap::from([("a".to_string(), Some(Kind::Two(1))), ("b".to_string(), None)]), last: Some(Box::new(Some(Kind::One))) }; let r = format!("{:?}", v.m_self_map_entry_k_or_default_472("z".to_string())); r + &format!(" | {:?}", v) });
    t.one("g0::Only::m_self_0_x_477 [i32]", || { let mut v: Only<i32> = Only(3); let r = format!("{:?}", v.m_self_0_x_477(1)); r + &format!(" | {:?}", v) });
    t.one("g0::Only::m_self_0_x_477 [String]", || { let mut v: Only<String> = Only("cc".to_string()); let r = format!("{:?}", v.m_self_0_x_477("a".to_string())); r + &format!(" | {:?}", v) });
    t.one("g0::Only::m_self_0_x_477 [Own]", || { let mut v: Only<Own> = Only(Own::new(3, "c")); let r = format!("{:?}", v.m_self_0_x_477(Own::new(1, "a"))); r + &format!(" | {:?}", v) });
    t.one("g0::Only::m_self_0_x_477 [Odd]", || { let mut v: Only<Odd> = Only(Odd(3)); let r = format!("{:?}", v.m_self_0_x_477(Odd(-1))); r + &format!(" | {:?}", v) });
    t.one("g0::Only::m_self_0_x_477 [opt]", || { let mut v: Only<Option<Kind>> = Only(Some(Kind::Two(1))); let r = format!("{:?}", v.m_self_0_x_477(None)); r + &format!(" | {:?}", v) });
    t.one("g0::Only::m_self_0_x_477 [box]", || { let mut v: Only<Box<Own>> = Only(Box::new(Own::new(3, "c"))); let r = format!("{:?}", v.m_self_0_x_477(Box::new(Own::new(1, "a")))); r + &format!(" | {:?}", v) });
    t.one("g0::Only::m_only_only_self_0_482 [i32]", || { let mut v: Only<i32> = Only(3); let r = format!("{:?}", v.m_only_only_self_0_482()); r });
    t.one("g0::Only::m_only_only_self_0_482 [String]", || { let mut v: Only<String> = Only("cc".to_string()); let r = format!("{:?}", v.m_only_only_self_0_482()); r });
    t.one("g0::Only::m_only_only_self_0_482 [Own]", || { let mut v: Only<Own> = Only(Own::new(3, "c")); let r = format!("{:?}", v.m_only_only_self_0_482()); r });
    t.one("g0::Only::m_only_only_self_0_482 [Odd]", || { let mut v: Only<Odd> = Only(Odd(3)); let r = format!("{:?}", v.m_only_only_self_0_482()); r });
    t.one("g0::Only::m_only_only_self_0_482 [opt]", || { let mut v: Only<Option<Kind>> = Only(Some(Kind::Two(1))); let r = format!("{:?}", v.m_only_only_self_0_482()); r });
    t.one("g0::Only::m_only_only_self_0_482 [box]", || { let mut v: Only<Box<Own>> = Only(Box::new(Own::new(3, "c"))); let r = format!("{:?}", v.m_only_only_self_0_482()); r });
    t.one("g0::Only::join [i32]", || {  let r = format!("{:?}", Only(3).join(Only(1))); r });
    t.one("g0::Only::join [String]", || {  let r = format!("{:?}", Only("cc".to_string()).join(Only("a".to_string()))); r });
    t.one("g0::far::Far::meet [String]", || {  let r = format!("{:?}", far::Far { at: "cc".to_string(), on: true }.meet(far::Far { at: "a".to_string(), on: true }, &Nix)); r });
    t.one("g0::Only::join [Own]", || {  let r = format!("{:?}", Only(Own::new(3, "c")).join(Only(Own::new(1, "a")))); r });
    t.one("g0::far::Far::pair [nums]", || {  let r = format!("{:?}", far::Far { at: (1, 2u8), on: true }.pair()); r });
    t.one("g0::far::Far::pair [mixed]", || {  let r = format!("{:?}", far::Far { at: (Own::new(1, "o"), "s".to_string()), on: true }.pair()); r });
    t.one("g0::far::Far::pair [val]", || {  let r = format!("{:?}", far::Far { at: (Val::Nil, vec![Val::Num(1)]), on: true }.pair()); r });
    t.one("g0::from_all [i32]", || {  let r = format!("{:?}", from_all(vec![1, 2])); r });
    t.one("g0::from_all [str]", || {  let r = format!("{:?}", from_all(vec!["a"])); r });
    t.one("g0::from_all [Val]", || {  let r = format!("{:?}", from_all(vec![Val::Nil])); r });
    t.one("g0::biggest [i32]", || {  let r = format!("{:?}", biggest(&[1, 3, 2])); r });
    t.one("g0::biggest [f64]", || {  let r = format!("{:?}", biggest(&[0.5, 2.5])); r });
    t.one("g0::biggest [char]", || {  let r = format!("{:?}", biggest(&['a', 'z'])); r });
    t.one("g0::biggest [Pair]", || {  let r = format!("{:?}", biggest(&[Pair(1, 2), Pair(1, 1)])); r });
    t.one("g0::biggest [str]", || {  let r = format!("{:?}", biggest(&["b", "a"])); r });
}
