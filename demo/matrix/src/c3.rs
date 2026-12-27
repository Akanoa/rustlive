#![allow(warnings)]
use crate::kinds::*;
pub fn optref_string_if_let_some_holder_x_some_x__here_12124(_n: i32) -> (i64, Option<Holder<Option<String>>>) { let mut v: Option<Holder<Option<String>>> = Some(Holder { id: 1, x: Some("cc".to_string()), name: "n".to_string() }); let r = { let a = &v; if let Some(Holder { x: Some(x), id, .. }) = a { x.len() as i64 + *id as i64 } else { 0 } }; (r, v) }
pub fn optref_pair_a_as_ref_map_h_h_id_unwrap_o_12134(a: &Option<Holder<Option<Pair>>>) -> u32 { a.as_ref().map(|h| h.id).unwrap_or(0) }
pub fn optref_i32_if_let_some_h_a_as_mut_h_x_t_12144(a: &mut Option<Holder<Option<i32>>>) { if let Some(h) = a.as_mut() { h.x.take(); h.id += 1; } }
pub fn optref_kind_if_let_some_holder_x_some_x__in_12154(h: &mut Holder<Option<Holder<Option<Kind>>>>) { if let Some(Holder { x: Some(x), .. }) = (&mut h.x) { *x = Kind::One; } }
pub fn optref_opt_a_as_mut_and_then_h_h_x_take_in_12164(h: &mut Holder<Option<Holder<Option<Option<String>>>>>) -> Option<Option<String>> { h.x.as_mut().and_then(|h| h.x.take()) }
pub fn optref_text_a_take_map_h_h_name_12174(a: &mut Option<Holder<Option<&'static str>>>) -> Option<String> { a.take().map(|h| h.name) }
pub fn boxhold_tup_a_id_here_12184(_n: i32) -> (u32, Box<Holder<(i32, String)>>) { #[allow(unused_mut)] let mut a: Box<Holder<(i32, String)>> = Box::new(Holder { id: 1, x: (3, "c".to_string()), name: "n".to_string() }); let r = { a.id }; (r, a) }
pub fn boxhold_own_a_x_12194<'a>(a: &'a Box<Holder<Own>>) -> &'a Own { &a.x }
pub fn boxhold_pair_let_h_a_h_id_in_12204(h: &Holder<Box<Holder<Pair>>>) -> u32 { { let h = &**(&h.x); h.id } }
pub fn boxhold_own_a_id_1_12216(a: &mut Box<Holder<Own>>) { a.id += 1; }
pub fn boxhold_pair_a_name_push_12226(a: &mut Box<Holder<Pair>>) { a.name.push('!'); }
pub fn boxhold_i32_let_h_mut_a_h_x_2_h_id_0_in_12236(h: &mut Holder<Box<Holder<i32>>>) { { let h = &mut **(&mut h.x); h.x = 2; h.id = 0; } }
pub fn boxhold_kind_std_mem_replace_mut_a_x_1_in_12246(h: &mut Holder<Box<Holder<Kind>>>) -> Kind { std::mem::replace(&mut h.x.x, Kind::One) }
pub fn boxhold_boxed_a_x_12256(a: Box<Holder<Box<Own>>>) -> Box<Own> { a.x }
pub fn boxhold_pair_a_name_12266(a: Box<Holder<Pair>>) -> String { (*a).name }
pub fn rchold_i32_a_x_iter_map_x_k_sum_i64_here_12276(_n: i32) -> (i64, Rc<Holder<Vec<i32>>>) { #[allow(unused_mut)] let mut a: Rc<Holder<Vec<i32>>> = Rc::new(Holder { id: 1, x: vec![3, 1], name: "n".to_string() }); let r = { a.x.iter().map(|x| *x as i64).sum::<i64>() }; (r, a) }
pub fn rchold_f64_a_name_as_str_in_12286<'a>(h: &'a Holder<Rc<Holder<Vec<f64>>>>) -> &'a str { h.x.name.as_str() }
pub fn rchold_i32_a_x_first_in_12296<'a>(h: &'a Holder<Rc<Holder<Vec<i32>>>>) -> Option<&'a i32> { h.x.x.first() }
pub fn cellmap_f64_a_borrow_len_12306(a: &RefCell<HashMap<String, f64>>) -> usize { a.borrow().len() }
pub fn cellmap_boxed_a_borrow_contains_key_a_in_12316(h: &Holder<RefCell<HashMap<String, Box<Own>>>>) -> bool { h.x.borrow().contains_key("a") }
pub fn cellmap_text_a_borrow_get_a_map_x_k_in_12326(h: &Holder<RefCell<HashMap<String, &'static str>>>) -> Option<i64> { h.x.borrow().get("a").map(|x| x.len() as i64) }
pub fn cellmap_u64_a_borrow_a_clone_12336(a: &RefCell<HashMap<String, u64>>) -> u64 { a.borrow()["a"].clone() }
pub fn cellmap_pair_a_borrow_mut_insert_b_to_str_here_12346(_n: i32) -> (Option<Pair>, RefCell<HashMap<String, Pair>>) { #[allow(unused_mut)] let mut a: RefCell<HashMap<String, Pair>> = RefCell::new(HashMap::from([("a".to_string(), Pair(3, 1))])); let r = { a.borrow_mut().insert("b".to_string(), Pair(1, 2)) }; (r, a) }
pub fn cellmap_i32_a_borrow_mut_entry_c_into_or_here_12356(_n: i32) -> ((), RefCell<HashMap<String, i32>>) { #[allow(unused_mut)] let mut a: RefCell<HashMap<String, i32>> = RefCell::new(HashMap::from([("a".to_string(), 3)])); let r = { a.borrow_mut().entry("c".into()).or_insert(1); }; (r, a) }
pub fn cellmap_f64_let_mut_m_a_borrow_mut_if_m__here_12367(_n: i32) -> (usize, RefCell<HashMap<String, f64>>) { #[allow(unused_mut)] let mut a: RefCell<HashMap<String, f64>> = RefCell::new(HashMap::from([("a".to_string(), 3.5)])); let r = { { let mut m = a.borrow_mut(); if !m.contains_key("z") { m.insert("z".into(), 2.25); } m.len() } }; (r, a) }
pub fn cellmap_boxed_a_borrow_mut_clear_here_12377(_n: i32) -> ((), RefCell<HashMap<String, Box<Own>>>) { #[allow(unused_mut)] let mut a: RefCell<HashMap<String, Box<Own>>> = RefCell::new(HashMap::from([("a".to_string(), Box::new(Own::new(3, "c")))])); let r = { a.borrow_mut().clear(); }; (r, a) }
pub fn cellmap_kind_a_borrow_mut_values_mut_for__12387(a: &RefCell<HashMap<String, Kind>>) { a.borrow_mut().values_mut().for_each(|x| *x = Kind::One); }
pub fn cellopt_opt_a_borrow_as_ref_map_x_k_12397(a: &RefCell<Option<Option<String>>>) -> Option<i64> { a.borrow().as_ref().map(|x| x.iter().count() as i64) }
pub fn cellopt_char_a_borrow_clone_in_12407(h: &Holder<RefCell<Option<char>>>) -> Option<char> { h.x.borrow().clone() }
pub fn cellopt_kind_a_borrow_mut_some_1_12417(a: &RefCell<Option<Kind>>) { *a.borrow_mut() = Some(Kind::One); }
pub fn cellopt_opt_a_replace_none_in_12427(h: &Holder<RefCell<Option<Option<String>>>>) -> Option<Option<String>> { h.x.replace(None) }
pub fn cellopt_own_a_borrow_mut_replace_1_in_12437(h: &Holder<RefCell<Option<Own>>>) -> Option<Own> { h.x.borrow_mut().replace(Own::new(1, "a")) }
pub fn cellopt_tup_if_let_some_x_mut_a_borrow_m_12447(a: &RefCell<Option<(i32, String)>>) { if let Some(x) = &mut *a.borrow_mut() { *x = (1, "a".to_string()); } }
pub fn cellopt_string_if_let_some_x_a_borrow_as_re_here_12457(_n: i32) -> (i64, RefCell<Option<String>>) { #[allow(unused_mut)] let mut a: RefCell<Option<String>> = RefCell::new(Some("cc".to_string())); let r = { if let Some(x) = a.borrow().as_ref() { x.len() as i64 } else { 0 } }; (r, a) }
pub fn cellopt_f64_a_borrow_mut_get_or_insert_1_here_12467(_n: i32) -> ((), RefCell<Option<f64>>) { #[allow(unused_mut)] let mut a: RefCell<Option<f64>> = RefCell::new(Some(3.5)); let r = { a.borrow_mut().get_or_insert(1.0); }; (r, a) }
pub fn cellopt_i32_a_take_12477(a: &RefCell<Option<i32>>) -> Option<i32> { a.take() }
pub fn run(t: &mut Told) {
    t.one("c3::optref_string_if_let_some_holder_x_some_x__here_12124", || { let r = format!("{:?}", { optref_string_if_let_some_holder_x_some_x__here_12124(1) }); r });
    t.one("c3::optref_pair_a_as_ref_map_h_h_id_unwrap_o_12134", || { let mut p0: Option<Holder<Option<Pair>>> = Some(Holder { id: 1, x: Some(Pair(3, 1)), name: "n".to_string() }); let r = format!("{:?}", { optref_pair_a_as_ref_map_h_h_id_unwrap_o_12134(&p0) }); r });
    t.one("c3::optref_i32_if_let_some_h_a_as_mut_h_x_t_12144", || { let mut p0: Option<Holder<Option<i32>>> = Some(Holder { id: 1, x: Some(3), name: "n".to_string() }); let r = format!("{:?}", { optref_i32_if_let_some_h_a_as_mut_h_x_t_12144(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c3::optref_kind_if_let_some_holder_x_some_x__in_12154", || { let mut p0: Holder<Option<Holder<Option<Kind>>>> = Holder { id: 7, x: Some(Holder { id: 1, x: Some(Kind::Two(3)), name: "n".to_string() }), name: "h".to_string() }; let r = format!("{:?}", { optref_kind_if_let_some_holder_x_some_x__in_12154(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c3::optref_opt_a_as_mut_and_then_h_h_x_take_in_12164", || { let mut p0: Holder<Option<Holder<Option<Option<String>>>>> = Holder { id: 7, x: Some(Holder { id: 1, x: Some(Some("c".to_string())), name: "n".to_string() }), name: "h".to_string() }; let r = format!("{:?}", { optref_opt_a_as_mut_and_then_h_h_x_take_in_12164(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c3::optref_text_a_take_map_h_h_name_12174", || { let mut p0: Option<Holder<Option<&'static str>>> = Some(Holder { id: 1, x: Some("cc"), name: "n".to_string() }); let r = format!("{:?}", { optref_text_a_take_map_h_h_name_12174(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c3::boxhold_tup_a_id_here_12184", || { let r = format!("{:?}", { boxhold_tup_a_id_here_12184(1) }); r });
    t.one("c3::boxhold_own_a_x_12194", || { let mut p0: Box<Holder<Own>> = Box::new(Holder { id: 1, x: Own::new(3, "c"), name: "n".to_string() }); let r = format!("{:?}", { boxhold_own_a_x_12194(&p0) }); r });
    t.one("c3::boxhold_pair_let_h_a_h_id_in_12204", || { let mut p0: Holder<Box<Holder<Pair>>> = Holder { id: 7, x: Box::new(Holder { id: 1, x: Pair(3, 1), name: "n".to_string() }), name: "h".to_string() }; let r = format!("{:?}", { boxhold_pair_let_h_a_h_id_in_12204(&p0) }); r });
    t.one("c3::boxhold_own_a_id_1_12216", || { let mut p0: Box<Holder<Own>> = Box::new(Holder { id: 1, x: Own::new(3, "c"), name: "n".to_string() }); let r = format!("{:?}", { boxhold_own_a_id_1_12216(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c3::boxhold_pair_a_name_push_12226", || { let mut p0: Box<Holder<Pair>> = Box::new(Holder { id: 1, x: Pair(3, 1), name: "n".to_string() }); let r = format!("{:?}", { boxhold_pair_a_name_push_12226(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c3::boxhold_i32_let_h_mut_a_h_x_2_h_id_0_in_12236", || { let mut p0: Holder<Box<Holder<i32>>> = Holder { id: 7, x: Box::new(Holder { id: 1, x: 3, name: "n".to_string() }), name: "h".to_string() }; let r = format!("{:?}", { boxhold_i32_let_h_mut_a_h_x_2_h_id_0_in_12236(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c3::boxhold_kind_std_mem_replace_mut_a_x_1_in_12246", || { let mut p0: Holder<Box<Holder<Kind>>> = Holder { id: 7, x: Box::new(Holder { id: 1, x: Kind::Two(3), name: "n".to_string() }), name: "h".to_string() }; let r = format!("{:?}", { boxhold_kind_std_mem_replace_mut_a_x_1_in_12246(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c3::boxhold_boxed_a_x_12256", || { let r = format!("{:?}", { boxhold_boxed_a_x_12256(Box::new(Holder { id: 1, x: Box::new(Own::new(3, "c")), name: "n".to_string() })) }); r });
    t.one("c3::boxhold_pair_a_name_12266", || { let r = format!("{:?}", { boxhold_pair_a_name_12266(Box::new(Holder { id: 1, x: Pair(3, 1), name: "n".to_string() })) }); r });
    t.one("c3::rchold_i32_a_x_iter_map_x_k_sum_i64_here_12276", || { let r = format!("{:?}", { rchold_i32_a_x_iter_map_x_k_sum_i64_here_12276(1) }); r });
    t.one("c3::rchold_f64_a_name_as_str_in_12286", || { let mut p0: Holder<Rc<Holder<Vec<f64>>>> = Holder { id: 7, x: Rc::new(Holder { id: 1, x: vec![3.5, 1.0], name: "n".to_string() }), name: "h".to_string() }; let r = format!("{:?}", { rchold_f64_a_name_as_str_in_12286(&p0) }); r });
    t.one("c3::rchold_i32_a_x_first_in_12296", || { let mut p0: Holder<Rc<Holder<Vec<i32>>>> = Holder { id: 7, x: Rc::new(Holder { id: 1, x: vec![3, 1], name: "n".to_string() }), name: "h".to_string() }; let r = format!("{:?}", { rchold_i32_a_x_first_in_12296(&p0) }); r });
    t.one("c3::cellmap_f64_a_borrow_len_12306", || { let mut p0: RefCell<HashMap<String, f64>> = RefCell::new(HashMap::from([("a".to_string(), 3.5)])); let r = format!("{:?}", { cellmap_f64_a_borrow_len_12306(&p0) }); r });
    t.one("c3::cellmap_boxed_a_borrow_contains_key_a_in_12316", || { let mut p0: Holder<RefCell<HashMap<String, Box<Own>>>> = Holder { id: 7, x: RefCell::new(HashMap::from([("a".to_string(), Box::new(Own::new(3, "c")))])), name: "h".to_string() }; let r = format!("{:?}", { cellmap_boxed_a_borrow_contains_key_a_in_12316(&p0) }); r });
    t.one("c3::cellmap_text_a_borrow_get_a_map_x_k_in_12326", || { let mut p0: Holder<RefCell<HashMap<String, &'static str>>> = Holder { id: 7, x: RefCell::new(HashMap::from([("a".to_string(), "cc")])), name: "h".to_string() }; let r = format!("{:?}", { cellmap_text_a_borrow_get_a_map_x_k_in_12326(&p0) }); r });
    t.one("c3::cellmap_u64_a_borrow_a_clone_12336", || { let mut p0: RefCell<HashMap<String, u64>> = RefCell::new(HashMap::from([("a".to_string(), 3)])); let r = format!("{:?}", { cellmap_u64_a_borrow_a_clone_12336(&p0) }); r });
    t.one("c3::cellmap_pair_a_borrow_mut_insert_b_to_str_here_12346", || { let r = format!("{:?}", { cellmap_pair_a_borrow_mut_insert_b_to_str_here_12346(1) }); r });
    t.one("c3::cellmap_i32_a_borrow_mut_entry_c_into_or_here_12356", || { let r = format!("{:?}", { cellmap_i32_a_borrow_mut_entry_c_into_or_here_12356(1) }); r });
    t.one("c3::cellmap_f64_let_mut_m_a_borrow_mut_if_m__here_12367", || { let r = format!("{:?}", { cellmap_f64_let_mut_m_a_borrow_mut_if_m__here_12367(1) }); r });
    t.one("c3::cellmap_boxed_a_borrow_mut_clear_here_12377", || { let r = format!("{:?}", { cellmap_boxed_a_borrow_mut_clear_here_12377(1) }); r });
    t.one("c3::cellmap_kind_a_borrow_mut_values_mut_for__12387", || { let mut p0: RefCell<HashMap<String, Kind>> = RefCell::new(HashMap::from([("a".to_string(), Kind::Two(3))])); let r = format!("{:?}", { cellmap_kind_a_borrow_mut_values_mut_for__12387(&p0) }); r });
    t.one("c3::cellopt_opt_a_borrow_as_ref_map_x_k_12397", || { let mut p0: RefCell<Option<Option<String>>> = RefCell::new(Some(Some("c".to_string()))); let r = format!("{:?}", { cellopt_opt_a_borrow_as_ref_map_x_k_12397(&p0) }); r });
    t.one("c3::cellopt_char_a_borrow_clone_in_12407", || { let mut p0: Holder<RefCell<Option<char>>> = Holder { id: 7, x: RefCell::new(Some('c')), name: "h".to_string() }; let r = format!("{:?}", { cellopt_char_a_borrow_clone_in_12407(&p0) }); r });
    t.one("c3::cellopt_kind_a_borrow_mut_some_1_12417", || { let mut p0: RefCell<Option<Kind>> = RefCell::new(Some(Kind::Two(3))); let r = format!("{:?}", { cellopt_kind_a_borrow_mut_some_1_12417(&p0) }); r });
    t.one("c3::cellopt_opt_a_replace_none_in_12427", || { let mut p0: Holder<RefCell<Option<Option<String>>>> = Holder { id: 7, x: RefCell::new(Some(Some("c".to_string()))), name: "h".to_string() }; let r = format!("{:?}", { cellopt_opt_a_replace_none_in_12427(&p0) }); r });
    t.one("c3::cellopt_own_a_borrow_mut_replace_1_in_12437", || { let mut p0: Holder<RefCell<Option<Own>>> = Holder { id: 7, x: RefCell::new(Some(Own::new(3, "c"))), name: "h".to_string() }; let r = format!("{:?}", { cellopt_own_a_borrow_mut_replace_1_in_12437(&p0) }); r });
    t.one("c3::cellopt_tup_if_let_some_x_mut_a_borrow_m_12447", || { let mut p0: RefCell<Option<(i32, String)>> = RefCell::new(Some((3, "c".to_string()))); let r = format!("{:?}", { cellopt_tup_if_let_some_x_mut_a_borrow_m_12447(&p0) }); r });
    t.one("c3::cellopt_string_if_let_some_x_a_borrow_as_re_here_12457", || { let r = format!("{:?}", { cellopt_string_if_let_some_x_a_borrow_as_re_here_12457(1) }); r });
    t.one("c3::cellopt_f64_a_borrow_mut_get_or_insert_1_here_12467", || { let r = format!("{:?}", { cellopt_f64_a_borrow_mut_get_or_insert_1_here_12467(1) }); r });
    t.one("c3::cellopt_i32_a_take_12477", || { let mut p0: RefCell<Option<i32>> = RefCell::new(Some(3)); let r = format!("{:?}", { cellopt_i32_a_take_12477(&p0) }); r });
}
