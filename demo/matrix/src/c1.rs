#![allow(warnings)]
use crate::kinds::*;
pub fn ok_opt_if_let_err_e_a_e_push_in_3218(h: &mut Holder<Result<Option<String>, String>>) { if let Err(e) = (&mut h.x) { e.push('!'); } }
pub fn hmap_own_a_is_empty_3226(a: &HashMap<String, Own>) -> bool { a.is_empty() }
pub fn hmap_pair_a_get_b_3234<'a>(a: &'a HashMap<String, Pair>) -> Option<&'a Pair> { a.get("b") }
pub fn hmap_i32_a_get_z_is_none_3242(a: &HashMap<String, i32>) -> bool { a.get("z").is_none() }
pub fn hmap_text_a_contains_key_b_here_3250(_n: i32) -> (bool, HashMap<String, &'static str>) { #[allow(unused_mut)] let mut a: HashMap<String, &'static str> = HashMap::from([("a".to_string(), "cc"), ("b".to_string(), "a"), ("c".to_string(), "bé"), ("d".to_string(), "a")]); let r = { a.contains_key("b") }; (r, a) }
pub fn hmap_tup_a_get_b_map_x_k_unwrap_or_0_here_3258(_n: i32) -> (i64, HashMap<String, (i32, String)>) { #[allow(unused_mut)] let mut a: HashMap<String, (i32, String)> = HashMap::from([("a".to_string(), (3, "c".to_string())), ("b".to_string(), (1, "a".to_string())), ("c".to_string(), (2, "b".to_string())), ("d".to_string(), (1, "a".to_string()))]); let r = { a.get("b").map(|x| x.0 as i64).unwrap_or(0) }; (r, a) }
pub fn hmap_string_a_values_map_x_k_sum_i64_3266(a: &HashMap<String, String>) -> i64 { a.values().map(|x| x.len() as i64).sum::<i64>() }
pub fn hmap_kind_a_keys_count_in_3274(h: &Holder<HashMap<String, Kind>>) -> usize { h.x.keys().count() }
pub fn hmap_opt_a_iter_map___x_k_max_3282(a: &HashMap<String, Option<String>>) -> Option<i64> { a.iter().map(|(_, x)| x.iter().count() as i64).max() }
pub fn hmap_string_a_iter_filter___x_let_x_x_p__here_3290(_n: i32) -> (usize, HashMap<String, String>) { #[allow(unused_mut)] let mut a: HashMap<String, String> = HashMap::from([("a".to_string(), "cc".to_string()), ("b".to_string(), "a".to_string()), ("c".to_string(), "bé".to_string()), ("d".to_string(), "a".to_string())]); let r = { a.iter().filter(|(_, x)| {let x = *x; x.len() > 1}).count() }; (r, a) }
pub fn hmap_kind_a_values_any_x_p_in_3298(h: &Holder<HashMap<String, Kind>>) -> bool { h.x.values().any(|x| !matches!(x, Kind::One)) }
pub fn hmap_opt_a_iter_max_by_key___x_let_x__3306(a: &HashMap<String, Option<String>>) -> bool { a.iter().max_by_key(|(_, x)| {let x = *x; x.iter().count() as i64}).is_some() }
pub fn hmap_string_let_mut_l_vec___a_keys_clone_here_3314(_n: i32) -> (usize, HashMap<String, String>) { #[allow(unused_mut)] let mut a: HashMap<String, String> = HashMap::from([("a".to_string(), "cc".to_string()), ("b".to_string(), "a".to_string()), ("c".to_string(), "bé".to_string()), ("d".to_string(), "a".to_string())]); let r = { { let mut l: Vec<_> = a.keys().cloned().collect(); l.sort(); l.len() } }; (r, a) }
pub fn hmap_f64_let_mut_l_vec___a_iter_colle_3322(a: &HashMap<String, f64>) -> usize { { let mut l: Vec<_> = a.iter().collect(); l.sort_by(|x, y| x.0.cmp(y.0)); l.len() } }
pub fn hmap_opt_let_mut_n_0_for___x_in_a_n_k_in_3330(h: &Holder<HashMap<String, Option<String>>>) -> i64 { { let mut n = 0; for (_, x) in (&h.x) { n += x.iter().count() as i64; } n } }
pub fn hmap_own_let_mut_n_0_for_x_in_a_value_3338(a: &HashMap<String, Own>) -> i64 { { let mut n = 0; for x in a.values() { n += x.n; } n } }
pub fn hmap_f64_if_let_some_x_a_get_b_k_else_here_3346(_n: i32) -> (i64, HashMap<String, f64>) { #[allow(unused_mut)] let mut a: HashMap<String, f64> = HashMap::from([("a".to_string(), 3.5), ("b".to_string(), 1.0), ("c".to_string(), 2.25), ("d".to_string(), 1.0)]); let r = { if let Some(x) = a.get("b") { *x as i64 } else { 0 } }; (r, a) }
pub fn hmap_u64_a_clone_in_3354(h: &Holder<HashMap<String, u64>>) -> HashMap<String, u64> { h.x.clone() }
pub fn hmap_string_a_values_cloned_collect_vec__3362(a: &HashMap<String, String>) -> usize { a.values().cloned().collect::<Vec<_>>().len() }
pub fn hmap_kind_a_get_b_some_1_here_3370(_n: i32) -> (bool, HashMap<String, Kind>) { #[allow(unused_mut)] let mut a: HashMap<String, Kind> = HashMap::from([("a".to_string(), Kind::Two(3)), ("b".to_string(), Kind::One), ("c".to_string(), Kind::Named { a: 2, b: "b".to_string() }), ("d".to_string(), Kind::One)]); let r = { a.get("b") == Some(&Kind::One) }; (r, a) }
pub fn hmap_u8_a_a_clone_3378(a: &HashMap<String, u8>) -> bool { *a == a.clone() }
pub fn hmap_list_a_values_filter_x_x_1_count_in_3386(h: &Holder<HashMap<String, Vec<i32>>>) -> usize { h.x.values().filter(|x| **x == vec![1]).count() }
pub fn hmap_opt_a_insert_new_to_string_2_3394(a: &mut HashMap<String, Option<String>>) -> Option<Option<String>> { a.insert("new".to_string(), Some("b".to_string())) }
pub fn hmap_string_a_insert_b_to_string_2_here_3402(_n: i32) -> (Option<String>, HashMap<String, String>) { #[allow(unused_mut)] let mut a: HashMap<String, String> = HashMap::from([("a".to_string(), "cc".to_string()), ("b".to_string(), "a".to_string()), ("c".to_string(), "bé".to_string()), ("d".to_string(), "a".to_string())]); let r = { a.insert("b".to_string(), "bé".to_string()) }; (r, a) }
pub fn hmap_kind_a_remove_b_in_3410(h: &mut Holder<HashMap<String, Kind>>) -> Option<Kind> { h.x.remove("b") }
pub fn hmap_opt_a_clear_3418(a: &mut HashMap<String, Option<String>>) { a.clear(); }
pub fn hmap_string_a_retain___x_let_x_x_p_here_3426(_n: i32) -> ((), HashMap<String, String>) { #[allow(unused_mut)] let mut a: HashMap<String, String> = HashMap::from([("a".to_string(), "cc".to_string()), ("b".to_string(), "a".to_string()), ("c".to_string(), "bé".to_string()), ("d".to_string(), "a".to_string())]); let r = { a.retain(|_, x| {let x = &*x; x.len() > 1}); }; (r, a) }
pub fn hmap_f64_a_entry_new_to_string_or_ins_3434(a: &mut HashMap<String, f64>) { a.entry("new".to_string()).or_insert(1.0); }
pub fn hmap_opt_a_entry_b_to_string_or_inser_in_3442(h: &mut Holder<HashMap<String, Option<String>>>) { h.x.entry("b".to_string()).or_insert(Some("b".to_string())); }
pub fn hmap_own_a_entry_new_to_string_or_ins_3450(a: &mut HashMap<String, Own>) { a.entry("new".to_string()).or_insert_with(|| Own::new(1, "a")); }
pub fn hmap_f64_a_entry_b_to_string_or_inser_here_3458(_n: i32) -> ((), HashMap<String, f64>) { let mut v: HashMap<String, f64> = HashMap::from([("a".to_string(), 3.5), ("b".to_string(), 1.0), ("c".to_string(), 2.25), ("d".to_string(), 1.0)]); let r = { let a = &mut v; *a.entry("b".to_string()).or_insert(1.0) = 3.5; }; (r, v) }
pub fn hmap_opt_a_entry_b_to_string_and_modi_in_3466(h: &mut Holder<HashMap<String, Option<String>>>) { h.x.entry("b".to_string()).and_modify(|x| *x = Some("c".to_string())).or_insert(None); }
pub fn hmap_own_for_x_in_a_values_mut_x_1_3474(a: &mut HashMap<String, Own>) { for x in a.values_mut() { *x = Own::new(1, "a"); } }
pub fn hmap_f64_for___x_in_a_iter_mut_x_1_here_3482(_n: i32) -> ((), HashMap<String, f64>) { #[allow(unused_mut)] let mut a: HashMap<String, f64> = HashMap::from([("a".to_string(), 3.5), ("b".to_string(), 1.0), ("c".to_string(), 2.25), ("d".to_string(), 1.0)]); let r = { for (_, x) in a.iter_mut() { *x = 1.0; } }; (r, a) }
pub fn hmap_boxed_a_extend_new_to_string_1_3490(a: &mut HashMap<String, Box<Own>>) { a.extend([("new".to_string(), Box::new(Own::new(1, "a")))]); }
pub fn hmap_own_a_remove_entry_b_is_some_in_3498(h: &mut Holder<HashMap<String, Own>>) -> bool { h.x.remove_entry("b").is_some() }
pub fn hmap_pair_std_mem_take_mut_a_len_3506(a: &mut HashMap<String, Pair>) -> usize { std::mem::take(&mut *a).len() }
pub fn hmap_boxed_match_a_entry_new_to_string__here_3514(_n: i32) -> ((), HashMap<String, Box<Own>>) { #[allow(unused_mut)] let mut a: HashMap<String, Box<Own>> = HashMap::from([("a".to_string(), Box::new(Own::new(3, "c"))), ("b".to_string(), Box::new(Own::new(1, "a"))), ("c".to_string(), Box::new(Own::new(2, "b"))), ("d".to_string(), Box::new(Own::new(1, "a")))]); let r = { match a.entry("new".to_string()) { hash_map::Entry::Occupied(e) => { e.remove(); } hash_map::Entry::Vacant(e) => { e.insert(Box::new(Own::new(1, "a"))); } } }; (r, a) }
pub fn hmap_own_if_a_contains_key_z_a_insert_in_3522(h: &mut Holder<HashMap<String, Own>>) { if !h.x.contains_key("z") { h.x.insert("new".to_string(), Own::new(3, "c")); } }
pub fn hmap_u8_a_entry_b_to_string_or_inser_3530(a: &mut HashMap<String, u8>) { *a.entry("b".to_string()).or_insert(1) += 2; }
pub fn hmap_i32_a_entry_new_to_string_or_def_here_3538(_n: i32) -> ((), HashMap<String, i32>) { let mut v: HashMap<String, i32> = HashMap::from([("a".to_string(), 3), ("b".to_string(), 1), ("c".to_string(), 2), ("d".to_string(), 1)]); let r = { let a = &mut v; *a.entry("new".to_string()).or_default() += 2; }; (r, v) }
pub fn hmap_kind_a_into_iter_map___x_let_x_x__3546(a: HashMap<String, Kind>) -> i64 { a.into_iter().map(|(_, x)| {let x = &x; x.size()}).sum::<i64>() }
pub fn hmap_boxed_let_mut_n_0_for___x_in_a_let_here_3554(_n: i32) -> i64 { #[allow(unused_mut)] let mut a: HashMap<String, Box<Own>> = HashMap::from([("a".to_string(), Box::new(Own::new(3, "c"))), ("b".to_string(), Box::new(Own::new(1, "a"))), ("c".to_string(), Box::new(Own::new(2, "b"))), ("d".to_string(), Box::new(Own::new(1, "a")))]); { let mut n = 0; for (_, x) in a { let x = &x; n += x.n; } n } }
pub fn bmap_f64_a_len_here_3562(_n: i32) -> (usize, BTreeMap<i32, f64>) { #[allow(unused_mut)] let mut a: BTreeMap<i32, f64> = BTreeMap::from([(4, 3.5), (1, 1.0), (3, 2.25), (2, 1.0)]); let r = { a.len() }; (r, a) }
pub fn bmap_boxed_a_is_empty_3570(a: &BTreeMap<i32, Box<Own>>) -> bool { a.is_empty() }
pub fn bmap_text_a_get_1_3578<'a>(a: &'a BTreeMap<i32, &'static str>) -> Option<&'a &'static str> { a.get(&1) }
pub fn bmap_pair_a_get_9_is_none_in_3586(h: &Holder<BTreeMap<i32, Pair>>) -> bool { h.x.get(&9).is_none() }
pub fn bmap_i32_a_1_3594<'a>(a: &'a BTreeMap<i32, i32>) -> &'a i32 { &a[&1] }
pub fn bmap_kind_a_get_1_map_x_k_unwrap_or_0_in_3602(h: &Holder<BTreeMap<i32, Kind>>) -> i64 { h.x.get(&1).map(|x| x.size()).unwrap_or(0) }
pub fn bmap_opt_a_values_map_x_k_sum_i64_3610(a: &BTreeMap<i32, Option<String>>) -> i64 { a.values().map(|x| x.iter().count() as i64).sum::<i64>() }
pub fn bmap_string_a_keys_count_here_3618(_n: i32) -> (usize, BTreeMap<i32, String>) { #[allow(unused_mut)] let mut a: BTreeMap<i32, String> = BTreeMap::from([(4, "cc".to_string()), (1, "a".to_string()), (3, "bé".to_string()), (2, "a".to_string())]); let r = { a.keys().count() }; (r, a) }
pub fn bmap_kind_a_iter_map___x_k_max_in_3626(h: &Holder<BTreeMap<i32, Kind>>) -> Option<i64> { h.x.iter().map(|(_, x)| x.size()).max() }
pub fn bmap_opt_a_values_any_x_p_3634(a: &BTreeMap<i32, Option<String>>) -> bool { a.values().any(|x| x.is_some()) }
pub fn bmap_string_a_get_key_value_1_is_some_here_3642(_n: i32) -> (bool, BTreeMap<i32, String>) { #[allow(unused_mut)] let mut a: BTreeMap<i32, String> = BTreeMap::from([(4, "cc".to_string()), (1, "a".to_string()), (3, "bé".to_string()), (2, "a".to_string())]); let r = { a.get_key_value(&1).is_some() }; (r, a) }
pub fn bmap_f64_a_iter_max_by_key___x_let_x__3650(a: &BTreeMap<i32, f64>) -> bool { a.iter().max_by_key(|(_, x)| {let x = *x; *x as i64}).is_some() }
pub fn bmap_opt_let_mut_l_vec___a_keys_clone_in_3658(h: &Holder<BTreeMap<i32, Option<String>>>) -> usize { { let mut l: Vec<_> = h.x.keys().cloned().collect(); l.sort(); l.len() } }
pub fn bmap_own_let_mut_l_vec___a_iter_colle_3666(a: &BTreeMap<i32, Own>) -> usize { { let mut l: Vec<_> = a.iter().collect(); l.sort_by(|x, y| x.0.cmp(y.0)); l.len() } }
pub fn bmap_f64_let_mut_n_0_for___x_in_a_n_k_here_3674(_n: i32) -> (i64, BTreeMap<i32, f64>) { let mut v: BTreeMap<i32, f64> = BTreeMap::from([(4, 3.5), (1, 1.0), (3, 2.25), (2, 1.0)]); let r = { let a = &v; { let mut n = 0; for (_, x) in a { n += *x as i64; } n } }; (r, v) }
pub fn bmap_opt_let_mut_n_0_for_x_in_a_value_in_3682(h: &Holder<BTreeMap<i32, Option<String>>>) -> i64 { { let mut n = 0; for x in h.x.values() { n += x.iter().count() as i64; } n } }
pub fn bmap_pair_a_clone_3690(a: &BTreeMap<i32, Pair>) -> BTreeMap<i32, Pair> { a.clone() }
pub fn bmap_tup_a_get_1_cloned_here_3698(_n: i32) -> (Option<(i32, String)>, BTreeMap<i32, (i32, String)>) { #[allow(unused_mut)] let mut a: BTreeMap<i32, (i32, String)> = BTreeMap::from([(4, (3, "c".to_string())), (1, (1, "a".to_string())), (3, (2, "b".to_string())), (2, (1, "a".to_string()))]); let r = { a.get(&1).cloned() }; (r, a) }
pub fn bmap_rc_a_values_cloned_collect_vec__3706(a: &BTreeMap<i32, Rc<Own>>) -> usize { a.values().cloned().collect::<Vec<_>>().len() }
pub fn bmap_arr_a_get_1_some_1_in_3714(h: &Holder<BTreeMap<i32, [u8; 2]>>) -> bool { h.x.get(&1) == Some(&[1, 0]) }
pub fn bmap_bool_a_a_clone_3722(a: &BTreeMap<i32, bool>) -> bool { *a == a.clone() }
pub fn bmap_usize_a_values_filter_x_x_1_count_here_3730(_n: i32) -> (usize, BTreeMap<i32, usize>) { #[allow(unused_mut)] let mut a: BTreeMap<i32, usize> = BTreeMap::from([(4, 3), (1, 1), (3, 2), (2, 1)]); let r = { a.values().filter(|x| **x == 1).count() }; (r, a) }
pub fn bmap_f64_a_insert_1_2_3739(a: &mut BTreeMap<i32, f64>) -> Option<f64> { a.insert(1, 2.25) }
pub fn bmap_opt_a_remove_1_here_3747(_n: i32) -> (Option<Option<String>>, BTreeMap<i32, Option<String>>) { #[allow(unused_mut)] let mut a: BTreeMap<i32, Option<String>> = BTreeMap::from([(4, Some("c".to_string())), (1, None), (3, Some("b".to_string())), (2, None)]); let r = { a.remove(&1) }; (r, a) }
pub fn bmap_own_a_remove_9_is_none_3755(a: &mut BTreeMap<i32, Own>) -> bool { a.remove(&9).is_none() }
pub fn bmap_f64_a_clear_in_3763(h: &mut Holder<BTreeMap<i32, f64>>) { h.x.clear(); }
pub fn bmap_boxed_a_retain___x_let_x_x_p_3771(a: &mut BTreeMap<i32, Box<Own>>) { a.retain(|_, x| {let x = &*x; x.n > 1}); }
pub fn bmap_own_a_entry_7_or_insert_1_here_3779(_n: i32) -> ((), BTreeMap<i32, Own>) { #[allow(unused_mut)] let mut a: BTreeMap<i32, Own> = BTreeMap::from([(4, Own::new(3, "c")), (1, Own::new(1, "a")), (3, Own::new(2, "b")), (2, Own::new(1, "a"))]); let r = { a.entry(7).or_insert(Own::new(1, "a")); }; (r, a) }
pub fn bmap_pair_a_entry_7_or_insert_with_1_3788(a: &mut BTreeMap<i32, Pair>) { a.entry(7).or_insert_with(|| Pair(1, 2)); }
pub fn bmap_boxed_a_entry_1_or_insert_1_0_here_3796(_n: i32) -> ((), BTreeMap<i32, Box<Own>>) { let mut v: BTreeMap<i32, Box<Own>> = BTreeMap::from([(4, Box::new(Own::new(3, "c"))), (1, Box::new(Own::new(1, "a"))), (3, Box::new(Own::new(2, "b"))), (2, Box::new(Own::new(1, "a")))]); let r = { let a = &mut v; *a.entry(1).or_insert(Box::new(Own::new(1, "a"))) = Box::new(Own::new(3, "c")); }; (r, v) }
pub fn bmap_text_a_entry_1_and_modify_x_x_0_o_3804(a: &mut BTreeMap<i32, &'static str>) { a.entry(1).and_modify(|x| *x = "cc").or_insert("a"); }
pub fn bmap_pair_if_let_some_x_a_get_mut_1_x__in_3812(h: &mut Holder<BTreeMap<i32, Pair>>) { if let Some(x) = h.x.get_mut(&1) { *x = Pair(3, 1); } }
pub fn bmap_i32_for_x_in_a_values_mut_x_1_3820(a: &mut BTreeMap<i32, i32>) { for x in a.values_mut() { *x = 1; } }
pub fn bmap_text_for___x_in_a_iter_mut_x_1_here_3828(_n: i32) -> ((), BTreeMap<i32, &'static str>) { #[allow(unused_mut)] let mut a: BTreeMap<i32, &'static str> = BTreeMap::from([(4, "cc"), (1, "a"), (3, "bé"), (2, "a")]); let r = { for (_, x) in a.iter_mut() { *x = "a"; } }; (r, a) }
pub fn bmap_pair_a_extend_7_1_in_3836(h: &mut Holder<BTreeMap<i32, Pair>>) { h.x.extend([(7, Pair(1, 2))]); }
pub fn bmap_i32_std_mem_take_mut_a_len_3844(a: &mut BTreeMap<i32, i32>) -> usize { std::mem::take(&mut *a).len() }
pub fn bmap_text_match_a_entry_7_btree_map_en_here_3852(_n: i32) -> ((), BTreeMap<i32, &'static str>) { #[allow(unused_mut)] let mut a: BTreeMap<i32, &'static str> = BTreeMap::from([(4, "cc"), (1, "a"), (3, "bé"), (2, "a")]); let r = { match a.entry(7) { btree_map::Entry::Occupied(e) => { e.remove(); } btree_map::Entry::Vacant(e) => { e.insert("a"); } } }; (r, a) }
pub fn bmap_tup_if_a_contains_key_9_a_insert_3860(a: &mut BTreeMap<i32, (i32, String)>) { if !a.contains_key(&9) { a.insert(7, (3, "c".to_string())); } }
pub fn bmap_usize_a_entry_7_or_default_in_3868(h: &mut Holder<BTreeMap<i32, usize>>) { h.x.entry(7).or_default(); }
pub fn bmap_usize_a_entry_1_or_insert_1_2_3876(a: &mut BTreeMap<i32, usize>) { *a.entry(1).or_insert(1) += 2; }
pub fn bmap_u8_a_entry_7_or_default_2_here_3884(_n: i32) -> ((), BTreeMap<i32, u8>) { let mut v: BTreeMap<i32, u8> = BTreeMap::from([(4, 3), (1, 1), (3, 2), (2, 1)]); let r = { let a = &mut v; *a.entry(7).or_default() += 2; }; (r, v) }
pub fn bmap_text_a_into_keys_count_3892(a: BTreeMap<i32, &'static str>) -> usize { a.into_keys().count() }
pub fn bmap_opt_a_into_iter_filter___x_p_col_3900(a: BTreeMap<i32, Option<String>>) -> BTreeMap<i32, Option<String>> { a.into_iter().filter(|(_, x)| x.is_some()).collect::<BTreeMap<i32, Option<String>>>() }
pub fn bmap_text_a_first_key_value_map_k_x_k__3908(a: &BTreeMap<i32, &'static str>) -> Option<i64> { a.first_key_value().map(|(k, x)| *k as i64 * (x.len() as i64)) }
pub fn bmap_pair_a_last_key_value_map_k___k_here_3916(_n: i32) -> (Option<i32>, BTreeMap<i32, Pair>) { #[allow(unused_mut)] let mut a: BTreeMap<i32, Pair> = BTreeMap::from([(4, Pair(3, 1)), (1, Pair(1, 2)), (3, Pair(2, 2)), (2, Pair(1, 2))]); let r = { a.last_key_value().map(|(k, _)| *k) }; (r, a) }
pub fn bmap_boxed_a_range_2_map___x_k_collect__in_3924(h: &Holder<BTreeMap<i32, Box<Own>>>) -> Vec<i64> { h.x.range(2..).map(|(_, x)| x.n).collect::<Vec<_>>() }
pub fn bmap_text_a_iter_map_k_x_k_as_i64_k_co_3932(a: &BTreeMap<i32, &'static str>) -> Vec<i64> { a.iter().map(|(k, x)| *k as i64 + x.len() as i64).collect::<Vec<_>>() }
pub fn bmap_pair_a_iter_rev_next_map_k___k_here_3940(_n: i32) -> (Option<i32>, BTreeMap<i32, Pair>) { #[allow(unused_mut)] let mut a: BTreeMap<i32, Pair> = BTreeMap::from([(4, Pair(3, 1)), (1, Pair(1, 2)), (3, Pair(2, 2)), (2, Pair(1, 2))]); let r = { a.iter().rev().next().map(|(k, _)| *k) }; (r, a) }
pub fn bmap_i32_a_keys_copied_collect_vec_3948(a: &BTreeMap<i32, i32>) -> Vec<i32> { a.keys().copied().collect::<Vec<_>>() }
pub fn bmap_kind_a_values_collect_vec_3956<'a>(a: &'a BTreeMap<i32, Kind>) -> Vec<&'a Kind> { a.values().collect::<Vec<_>>() }
pub fn bmap_tup_a_pop_first_in_3964(h: &mut Holder<BTreeMap<i32, (i32, String)>>) -> Option<(i32, (i32, String))> { h.x.pop_first() }
pub fn bmap_string_a_split_off_3_3972(a: &mut BTreeMap<i32, String>) -> BTreeMap<i32, String> { a.split_off(&3) }
pub fn bmap_f64_a_first_entry_map_e_e_key_3980(a: &mut BTreeMap<i32, f64>) -> Option<i32> { a.first_entry().map(|e| *e.key()) }
pub fn bmap_opt_a_append_mut_btreemap_from_9_in_3988(h: &mut Holder<BTreeMap<i32, Option<String>>>) { h.x.append(&mut BTreeMap::from([(9, Some("c".to_string()))])); }
pub fn bmap_own_a_into_iter_collect_vec_here_3996(_n: i32) -> Vec<(i32, Own)> { #[allow(unused_mut)] let mut a: BTreeMap<i32, Own> = BTreeMap::from([(4, Own::new(3, "c")), (1, Own::new(1, "a")), (3, Own::new(2, "b")), (2, Own::new(1, "a"))]); a.into_iter().collect::<Vec<_>>() }
pub fn bmap_tup_a_into_values_collect_vec_here_4004(_n: i32) -> Vec<(i32, String)> { #[allow(unused_mut)] let mut a: BTreeMap<i32, (i32, String)> = BTreeMap::from([(4, (3, "c".to_string())), (1, (1, "a".to_string())), (3, (2, "b".to_string())), (2, (1, "a".to_string()))]); a.into_values().collect::<Vec<_>>() }
pub fn kmap_i32_a_get_2_4012<'a>(a: &'a HashMap<i32, i32>) -> Option<&'a i32> { a.get(&2) }
pub fn kmap_bool_a_get_2_in_4020<'a>(h: &'a Holder<HashMap<bool, i32>>) -> Option<&'a i32> { h.x.get(&true) }
pub fn kmap_own_a_get_2_in_4028<'a>(h: &'a Holder<HashMap<Own, i32>>) -> Option<&'a i32> { h.x.get(&Own::new(2, "b")) }
pub fn kmap_tup_a_contains_key_1_4036(a: &HashMap<(i32, String), i32>) -> bool { a.contains_key(&(1, "a".to_string())) }
pub fn kmap_list_a_contains_key_1_in_4044(h: &Holder<HashMap<Vec<i32>, i32>>) -> bool { h.x.contains_key(&vec![1]) }
pub fn kmap_arr_a_contains_key_1_here_4052(_n: i32) -> (bool, HashMap<[u8; 2], i32>) { #[allow(unused_mut)] let mut a: HashMap<[u8; 2], i32> = HashMap::from([([3, 1], 0), ([1, 0], 1), ([2, 9], 2), ([1, 0], 3)]); let r = { a.contains_key(&[1, 0]) }; (r, a) }
pub fn kmap_u8_a_0_in_4060(h: &Holder<HashMap<u8, i32>>) -> i32 { h.x[&3] }
pub fn kmap_bool_a_0_here_4068(_n: i32) -> (i32, HashMap<bool, i32>) { #[allow(unused_mut)] let mut a: HashMap<bool, i32> = HashMap::from([(true, 0), (false, 1), (true, 2), (false, 3)]); let r = { a[&true] }; (r, a) }
pub fn kmap_text_a_0_4076(a: &HashMap<&'static str, i32>) -> i32 { a[&"cc"] }
pub fn kmap_kind_a_iter_map_x_n_k_n_as_i64_su_here_4084(_n: i32) -> (i64, HashMap<Kind, i32>) { #[allow(unused_mut)] let mut a: HashMap<Kind, i32> = HashMap::from([(Kind::Two(3), 0), (Kind::One, 1), (Kind::Named { a: 2, b: "b".to_string() }, 2), (Kind::One, 3)]); let r = { a.iter().map(|(x, n)| (x.size()) * *n as i64).sum::<i64>() }; (r, a) }
pub fn kmap_opt_a_iter_map_x_n_k_n_as_i64_su_4092(a: &HashMap<Option<String>, i32>) -> i64 { a.iter().map(|(x, n)| (x.iter().count() as i64) * *n as i64).sum::<i64>() }
pub fn kmap_boxed_a_iter_map_x_n_k_n_as_i64_su_in_4100(h: &Holder<HashMap<Box<Own>, i32>>) -> i64 { h.x.iter().map(|(x, n)| (x.n) * *n as i64).sum::<i64>() }
pub fn kmap_i32_a_keys_filter_x_let_x_x_p_co_4108(a: &HashMap<i32, i32>) -> usize { a.keys().filter(|x| {let x = *x; *x > 1}).count() }
pub fn kmap_usize_a_keys_filter_x_let_x_x_p_co_in_4116(h: &Holder<HashMap<usize, i32>>) -> usize { h.x.keys().filter(|x| {let x = *x; *x > 1}).count() }
pub fn kmap_char_a_keys_filter_x_let_x_x_p_co_here_4124(_n: i32) -> (usize, HashMap<char, i32>) { #[allow(unused_mut)] let mut a: HashMap<char, i32> = HashMap::from([('c', 0), ('a', 1), ('ß', 2), ('a', 3)]); let r = { a.keys().filter(|x| {let x = *x; *x != 'a'}).count() }; (r, a) }
pub fn kmap_own_a_values_sum_i32_in_4132(h: &Holder<HashMap<Own, i32>>) -> i32 { h.x.values().sum::<i32>() }
pub fn kmap_odd_a_values_sum_i32_here_4140(_n: i32) -> (i32, HashMap<Odd, i32>) { #[allow(unused_mut)] let mut a: HashMap<Odd, i32> = HashMap::from([(Odd(3), 0), (Odd(-1), 1), (Odd(2), 2), (Odd(1), 3)]); let r = { a.values().sum::<i32>() }; (r, a) }
pub fn kmap_list_a_values_sum_i32_4148(a: &HashMap<Vec<i32>, i32>) -> i32 { a.values().sum::<i32>() }
pub fn kmap_u8_a_keys_any_x_x_2_4156(a: &HashMap<u8, i32>) -> bool { a.keys().any(|x| *x == 2) }
pub fn kmap_bool_a_keys_any_x_x_2_4164(a: &HashMap<bool, i32>) -> bool { a.keys().any(|x| *x == true) }
pub fn kmap_string_a_keys_any_x_x_2_in_4172(h: &Holder<HashMap<String, i32>>) -> bool { h.x.keys().any(|x| *x == "bé".to_string()) }
pub fn kmap_rc_a_len_here_4180(_n: i32) -> (usize, HashMap<Rc<Own>, i32>) { #[allow(unused_mut)] let mut a: HashMap<Rc<Own>, i32> = HashMap::from([(Rc::new(Own::new(3, "c")), 0), (Rc::new(Own::new(1, "a")), 1), (Rc::new(Own::new(2, "b")), 2), (Rc::new(Own::new(1, "a")), 3)]); let r = { a.len() }; (r, a) }
pub fn kmap_i32_a_len_in_4188(h: &Holder<HashMap<i32, i32>>) -> usize { h.x.len() }
pub fn kmap_u64_a_len_here_4196(_n: i32) -> (usize, HashMap<u64, i32>) { #[allow(unused_mut)] let mut a: HashMap<u64, i32> = HashMap::from([(3, 0), (18446744073709551615, 1), (2, 2), (1, 3)]); let r = { a.len() }; (r, a) }
pub fn kmap_string_a_insert_2_9_4204(a: &mut HashMap<String, i32>) -> Option<i32> { a.insert("bé".to_string(), 9) }
pub fn kmap_pair_a_insert_2_9_here_4212(_n: i32) -> (Option<i32>, HashMap<Pair, i32>) { #[allow(unused_mut)] let mut a: HashMap<Pair, i32> = HashMap::from([(Pair(3, 1), 0), (Pair(1, 2), 1), (Pair(2, 2), 2), (Pair(1, 2), 3)]); let r = { a.insert(Pair(2, 2), 9) }; (r, a) }
pub fn kmap_tup_a_insert_2_9_here_4221(_n: i32) -> (Option<i32>, HashMap<(i32, String), i32>) { #[allow(unused_mut)] let mut a: HashMap<(i32, String), i32> = HashMap::from([((3, "c".to_string()), 0), ((1, "a".to_string()), 1), ((2, "b".to_string()), 2), ((1, "a".to_string()), 3)]); let r = { a.insert((2, "b".to_string()), 9) }; (r, a) }
pub fn kmap_boxed_a_remove_2_4229(a: &mut HashMap<Box<Own>, i32>) -> Option<i32> { a.remove(&Box::new(Own::new(2, "b"))) }
pub fn kmap_dur_a_remove_2_here_4237(_n: i32) -> (Option<i32>, HashMap<Duration, i32>) { #[allow(unused_mut)] let mut a: HashMap<Duration, i32> = HashMap::from([(Duration::from_millis(3), 0), (Duration::from_millis(1), 1), (Duration::from_millis(2), 2), (Duration::from_millis(1), 3)]); let r = { a.remove(&Duration::from_millis(2)) }; (r, a) }
pub fn kmap_usize_a_remove_2_4245(a: &mut HashMap<usize, i32>) -> Option<i32> { a.remove(&2) }
pub fn kmap_bool_a_remove_2_in_4253(h: &mut Holder<HashMap<bool, i32>>) -> Option<i32> { h.x.remove(&true) }
pub fn kmap_own_a_entry_2_or_insert_0_5_4261(a: &mut HashMap<Own, i32>) { *a.entry(Own::new(2, "b")).or_insert(0) += 5; }
pub fn kmap_odd_a_entry_2_or_insert_0_5_4270(a: &mut HashMap<Odd, i32>) { *a.entry(Odd(2)).or_insert(0) += 5; }
pub fn kmap_opt_a_entry_2_or_insert_0_5_in_4278(h: &mut Holder<HashMap<Option<String>, i32>>) { *h.x.entry(Some("b".to_string())).or_insert(0) += 5; }
pub fn kmap_arr_a_entry_0_or_default_5_4286(a: &mut HashMap<[u8; 2], i32>) { *a.entry([3, 1]).or_default() += 5; }
pub fn kmap_i32_a_entry_0_or_default_5_in_4294(h: &mut Holder<HashMap<i32, i32>>) { *h.x.entry(3).or_default() += 5; }
pub fn kmap_u64_a_entry_0_or_default_5_here_4302(_n: i32) -> ((), HashMap<u64, i32>) { let mut v: HashMap<u64, i32> = HashMap::from([(3, 0), (18446744073709551615, 1), (2, 2), (1, 3)]); let r = { let a = &mut v; *a.entry(3).or_default() += 5; }; (r, v) }
pub fn kmap_string_a_retain_x_n_p_n_0_in_4310(h: &mut Holder<HashMap<String, i32>>) { h.x.retain(|x, n| x.len() > 1 && *n >= 0); }
pub fn kmap_pair_a_retain_x_n_p_n_0_here_4318(_n: i32) -> ((), HashMap<Pair, i32>) { #[allow(unused_mut)] let mut a: HashMap<Pair, i32> = HashMap::from([(Pair(3, 1), 0), (Pair(1, 2), 1), (Pair(2, 2), 2), (Pair(1, 2), 3)]); let r = { a.retain(|x, n| x.0 > 1 && *n >= 0); }; (r, a) }
pub fn kmap_tup_a_retain_x_n_p_n_0_4326(a: &mut HashMap<(i32, String), i32>) { a.retain(|x, n| x.0 > 1 && *n >= 0); }
pub fn kmap_boxed_if_let_some_n_a_get_mut_0_n__here_4334(_n: i32) -> ((), HashMap<Box<Own>, i32>) { #[allow(unused_mut)] let mut a: HashMap<Box<Own>, i32> = HashMap::from([(Box::new(Own::new(3, "c")), 0), (Box::new(Own::new(1, "a")), 1), (Box::new(Own::new(2, "b")), 2), (Box::new(Own::new(1, "a")), 3)]); let r = { if let Some(n) = a.get_mut(&Box::new(Own::new(3, "c"))) { *n *= 2; } }; (r, a) }
pub fn kmap_dur_if_let_some_n_a_get_mut_0_n__4342(a: &mut HashMap<Duration, i32>) { if let Some(n) = a.get_mut(&Duration::from_millis(3)) { *n *= 2; } }
pub fn kmap_u8_if_let_some_n_a_get_mut_0_n__in_4350(h: &mut Holder<HashMap<u8, i32>>) { if let Some(n) = h.x.get_mut(&3) { *n *= 2; } }
pub fn kmap_char_a_into_iter_map_x_n_let_x_x__here_4358(_n: i32) -> i64 { #[allow(unused_mut)] let mut a: HashMap<char, i32> = HashMap::from([('c', 0), ('a', 1), ('ß', 2), ('a', 3)]); a.into_iter().map(|(x, n)| {let x = &x; *x as i64} + n as i64).sum::<i64>() }
pub fn kmap_pair_a_into_keys_count_here_4366(_n: i32) -> usize { #[allow(unused_mut)] let mut a: HashMap<Pair, i32> = HashMap::from([(Pair(3, 1), 0), (Pair(1, 2), 1), (Pair(2, 2), 2), (Pair(1, 2), 3)]); a.into_keys().count() }
pub fn kmap_list_a_into_keys_count_4374(a: HashMap<Vec<i32>, i32>) -> usize { a.into_keys().count() }
pub fn kbmap_u64_a_get_2_in_4382<'a>(h: &'a Holder<BTreeMap<u64, i32>>) -> Option<&'a i32> { h.x.get(&2) }
pub fn kbmap_text_a_get_2_in_4390<'a>(h: &'a Holder<BTreeMap<&'static str, i32>>) -> Option<&'a i32> { h.x.get(&"bé") }
pub fn kbmap_odd_a_contains_key_1_here_4398(_n: i32) -> (bool, BTreeMap<Odd, i32>) { #[allow(unused_mut)] let mut a: BTreeMap<Odd, i32> = BTreeMap::from([(Odd(3), 0), (Odd(-1), 1), (Odd(2), 2), (Odd(1), 3)]); let r = { a.contains_key(&Odd(-1)) }; (r, a) }
pub fn kbmap_list_a_contains_key_1_4406(a: &BTreeMap<Vec<i32>, i32>) -> bool { a.contains_key(&vec![1]) }
pub fn kbmap_rc_a_contains_key_1_in_4414(h: &Holder<BTreeMap<Rc<Own>, i32>>) -> bool { h.x.contains_key(&Rc::new(Own::new(1, "a"))) }
pub fn kbmap_u8_a_0_4422(a: &BTreeMap<u8, i32>) -> i32 { a[&3] }
pub fn kbmap_u64_a_0_in_4430(h: &Holder<BTreeMap<u64, i32>>) -> i32 { h.x[&3] }
pub fn kbmap_string_a_0_here_4438(_n: i32) -> (i32, BTreeMap<String, i32>) { #[allow(unused_mut)] let mut a: BTreeMap<String, i32> = BTreeMap::from([("cc".to_string(), 0), ("a".to_string(), 1), ("bé".to_string(), 2), ("a".to_string(), 3)]); let r = { a[&"cc".to_string()] }; (r, a) }
pub fn kbmap_pair_a_iter_map_x_n_k_n_as_i64_su_in_4446(h: &Holder<BTreeMap<Pair, i32>>) -> i64 { h.x.iter().map(|(x, n)| (x.0 as i64) * *n as i64).sum::<i64>() }
pub fn kbmap_tup_a_iter_map_x_n_k_n_as_i64_su_here_4454(_n: i32) -> (i64, BTreeMap<(i32, String), i32>) { #[allow(unused_mut)] let mut a: BTreeMap<(i32, String), i32> = BTreeMap::from([((3, "c".to_string()), 0), ((1, "a".to_string()), 1), ((2, "b".to_string()), 2), ((1, "a".to_string()), 3)]); let r = { a.iter().map(|(x, n)| (x.0 as i64) * *n as i64).sum::<i64>() }; (r, a) }
pub fn kbmap_boxed_a_iter_map_x_n_k_n_as_i64_su_4462(a: &BTreeMap<Box<Own>, i32>) -> i64 { a.iter().map(|(x, n)| (x.n) * *n as i64).sum::<i64>() }
pub fn kbmap_dur_a_keys_filter_x_let_x_x_p_co_4470(a: &BTreeMap<Duration, i32>) -> usize { a.keys().filter(|x| {let x = *x; x.as_millis() > 1}).count() }
pub fn kbmap_usize_a_keys_filter_x_let_x_x_p_co_4478(a: &BTreeMap<usize, i32>) -> usize { a.keys().filter(|x| {let x = *x; *x > 1}).count() }
pub fn kbmap_bool_a_keys_filter_x_let_x_x_p_co_in_4486(h: &Holder<BTreeMap<bool, i32>>) -> usize { h.x.keys().filter(|x| {let x = *x; *x}).count() }
pub fn kbmap_text_a_values_sum_i32_here_4494(_n: i32) -> (i32, BTreeMap<&'static str, i32>) { #[allow(unused_mut)] let mut a: BTreeMap<&'static str, i32> = BTreeMap::from([("cc", 0), ("a", 1), ("bé", 2), ("a", 3)]); let r = { a.values().sum::<i32>() }; (r, a) }
pub fn kbmap_kind_a_values_sum_i32_in_4502(h: &Holder<BTreeMap<Kind, i32>>) -> i32 { h.x.values().sum::<i32>() }
pub fn kbmap_opt_a_values_sum_i32_here_4510(_n: i32) -> (i32, BTreeMap<Option<String>, i32>) { #[allow(unused_mut)] let mut a: BTreeMap<Option<String>, i32> = BTreeMap::from([(Some("c".to_string()), 0), (None, 1), (Some("b".to_string()), 2), (None, 3)]); let r = { a.values().sum::<i32>() }; (r, a) }
pub fn kbmap_i32_a_keys_any_x_x_2_4518(a: &BTreeMap<i32, i32>) -> bool { a.keys().any(|x| *x == 2) }
pub fn kbmap_u64_a_keys_any_x_x_2_here_4526(_n: i32) -> (bool, BTreeMap<u64, i32>) { #[allow(unused_mut)] let mut a: BTreeMap<u64, i32> = BTreeMap::from([(3, 0), (18446744073709551615, 1), (2, 2), (1, 3)]); let r = { a.keys().any(|x| *x == 2) }; (r, a) }
pub fn kbmap_string_a_keys_any_x_x_2_4534(a: &BTreeMap<String, i32>) -> bool { a.keys().any(|x| *x == "bé".to_string()) }
pub fn kbmap_own_a_keys_any_x_x_2_in_4542(h: &Holder<BTreeMap<Own, i32>>) -> bool { h.x.keys().any(|x| *x == Own::new(2, "b")) }
pub fn kbmap_i32_a_len_4550(a: &BTreeMap<i32, i32>) -> usize { a.len() }
pub fn kbmap_usize_a_len_in_4558(h: &Holder<BTreeMap<usize, i32>>) -> usize { h.x.len() }
pub fn kbmap_char_a_len_here_4566(_n: i32) -> (usize, BTreeMap<char, i32>) { #[allow(unused_mut)] let mut a: BTreeMap<char, i32> = BTreeMap::from([('c', 0), ('a', 1), ('ß', 2), ('a', 3)]); let r = { a.len() }; (r, a) }
pub fn kbmap_own_a_insert_2_9_in_4574(h: &mut Holder<BTreeMap<Own, i32>>) -> Option<i32> { h.x.insert(Own::new(2, "b"), 9) }
pub fn kbmap_odd_a_insert_2_9_in_4583(h: &mut Holder<BTreeMap<Odd, i32>>) -> Option<i32> { h.x.insert(Odd(2), 9) }
pub fn kbmap_list_a_insert_2_9_here_4591(_n: i32) -> (Option<i32>, BTreeMap<Vec<i32>, i32>) { #[allow(unused_mut)] let mut a: BTreeMap<Vec<i32>, i32> = BTreeMap::from([(vec![3, 1], 0), (vec![1], 1), (vec![2, 2, 2], 2), (vec![1], 3)]); let r = { a.insert(vec![2, 2, 2], 9) }; (r, a) }
pub fn kbmap_arr_a_remove_2_in_4599(h: &mut Holder<BTreeMap<[u8; 2], i32>>) -> Option<i32> { h.x.remove(&[2, 9]) }
pub fn kbmap_u8_a_remove_2_here_4607(_n: i32) -> (Option<i32>, BTreeMap<u8, i32>) { #[allow(unused_mut)] let mut a: BTreeMap<u8, i32> = BTreeMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]); let r = { a.remove(&2) }; (r, a) }
pub fn kbmap_bool_a_remove_2_4615(a: &mut BTreeMap<bool, i32>) -> Option<i32> { a.remove(&true) }
pub fn kbmap_text_a_entry_2_or_insert_0_5_here_4623(_n: i32) -> ((), BTreeMap<&'static str, i32>) { let mut v: BTreeMap<&'static str, i32> = BTreeMap::from([("cc", 0), ("a", 1), ("bé", 2), ("a", 3)]); let r = { let a = &mut v; *a.entry("bé").or_insert(0) += 5; }; (r, v) }
pub fn kbmap_kind_a_entry_2_or_insert_0_5_4631(a: &mut BTreeMap<Kind, i32>) { *a.entry(Kind::Named { a: 2, b: "b".to_string() }).or_insert(0) += 5; }
pub fn kbmap_opt_a_entry_2_or_insert_0_5_4640(a: &mut BTreeMap<Option<String>, i32>) { *a.entry(Some("b".to_string())).or_insert(0) += 5; }
pub fn kbmap_rc_a_entry_0_or_default_5_here_4648(_n: i32) -> ((), BTreeMap<Rc<Own>, i32>) { let mut v: BTreeMap<Rc<Own>, i32> = BTreeMap::from([(Rc::new(Own::new(3, "c")), 0), (Rc::new(Own::new(1, "a")), 1), (Rc::new(Own::new(2, "b")), 2), (Rc::new(Own::new(1, "a")), 3)]); let r = { let a = &mut v; *a.entry(Rc::new(Own::new(3, "c"))).or_default() += 5; }; (r, v) }
pub fn kbmap_i32_a_entry_0_or_default_5_4656(a: &mut BTreeMap<i32, i32>) { *a.entry(3).or_default() += 5; }
pub fn kbmap_usize_a_entry_0_or_default_5_in_4664(h: &mut Holder<BTreeMap<usize, i32>>) { *h.x.entry(3).or_default() += 5; }
pub fn kbmap_string_a_retain_x_n_p_n_0_4672(a: &mut BTreeMap<String, i32>) { a.retain(|x, n| x.len() > 1 && *n >= 0); }
pub fn kbmap_own_a_retain_x_n_p_n_0_in_4680(h: &mut Holder<BTreeMap<Own, i32>>) { h.x.retain(|x, n| x.n > 1 && *n >= 0); }
pub fn kbmap_odd_a_retain_x_n_p_n_0_here_4688(_n: i32) -> ((), BTreeMap<Odd, i32>) { #[allow(unused_mut)] let mut a: BTreeMap<Odd, i32> = BTreeMap::from([(Odd(3), 0), (Odd(-1), 1), (Odd(2), 2), (Odd(1), 3)]); let r = { a.retain(|x, n| x.0 > 1 && *n >= 0); }; (r, a) }
pub fn kbmap_list_if_let_some_n_a_get_mut_0_n__in_4696(h: &mut Holder<BTreeMap<Vec<i32>, i32>>) { if let Some(n) = h.x.get_mut(&vec![3, 1]) { *n *= 2; } }
pub fn kbmap_arr_if_let_some_n_a_get_mut_0_n__here_4704(_n: i32) -> ((), BTreeMap<[u8; 2], i32>) { #[allow(unused_mut)] let mut a: BTreeMap<[u8; 2], i32> = BTreeMap::from([([3, 1], 0), ([1, 0], 1), ([2, 9], 2), ([1, 0], 3)]); let r = { if let Some(n) = a.get_mut(&[3, 1]) { *n *= 2; } }; (r, a) }
pub fn kbmap_u8_if_let_some_n_a_get_mut_0_n__4712(a: &mut BTreeMap<u8, i32>) { if let Some(n) = a.get_mut(&3) { *n *= 2; } }
pub fn kbmap_bool_a_into_iter_map_x_n_let_x_x__4720(a: BTreeMap<bool, i32>) -> i64 { a.into_iter().map(|(x, n)| {let x = &x; *x as i64} + n as i64).sum::<i64>() }
pub fn kbmap_own_a_into_iter_map_x_n_let_x_x__here_4728(_n: i32) -> i64 { #[allow(unused_mut)] let mut a: BTreeMap<Own, i32> = BTreeMap::from([(Own::new(3, "c"), 0), (Own::new(1, "a"), 1), (Own::new(2, "b"), 2), (Own::new(1, "a"), 3)]); a.into_iter().map(|(x, n)| {let x = &x; x.n} + n as i64).sum::<i64>() }
pub fn kbmap_opt_a_into_keys_count_4736(a: BTreeMap<Option<String>, i32>) -> usize { a.into_keys().count() }
pub fn kbmap_dur_a_keys_next_in_4744<'a>(h: &'a Holder<BTreeMap<Duration, i32>>) -> Option<&'a Duration> { h.x.keys().next() }
pub fn kbmap_u64_a_keys_next_in_4752<'a>(h: &'a Holder<BTreeMap<u64, i32>>) -> Option<&'a u64> { h.x.keys().next() }
pub fn kbmap_text_a_iter_map_x___k_collect_vec_in_4760(h: &Holder<BTreeMap<&'static str, i32>>) -> Vec<i64> { h.x.iter().map(|(x, _)| x.len() as i64).collect::<Vec<_>>() }
pub fn kbmap_kind_a_iter_map_x___k_collect_vec_here_4768(_n: i32) -> (Vec<i64>, BTreeMap<Kind, i32>) { #[allow(unused_mut)] let mut a: BTreeMap<Kind, i32> = BTreeMap::from([(Kind::Two(3), 0), (Kind::One, 1), (Kind::Named { a: 2, b: "b".to_string() }, 2), (Kind::One, 3)]); let r = { a.iter().map(|(x, _)| x.size()).collect::<Vec<_>>() }; (r, a) }
pub fn kbmap_opt_a_iter_map_x___k_collect_vec_4776(a: &BTreeMap<Option<String>, i32>) -> Vec<i64> { a.iter().map(|(x, _)| x.iter().count() as i64).collect::<Vec<_>>() }
pub fn kbmap_rc_a_last_key_value_map_x_x_1_4784(a: &BTreeMap<Rc<Own>, i32>) -> Option<i32> { a.last_key_value().map(|x| *x.1) }
pub fn kbmap_i32_a_last_key_value_map_x_x_1_4792(a: &BTreeMap<i32, i32>) -> Option<i32> { a.last_key_value().map(|x| *x.1) }
pub fn kbmap_usize_a_last_key_value_map_x_x_1_in_4800(h: &Holder<BTreeMap<usize, i32>>) -> Option<i32> { h.x.last_key_value().map(|x| *x.1) }
pub fn kbmap_char_a_range_1_count_here_4808(_n: i32) -> (usize, BTreeMap<char, i32>) { #[allow(unused_mut)] let mut a: BTreeMap<char, i32> = BTreeMap::from([('c', 0), ('a', 1), ('ß', 2), ('a', 3)]); let r = { a.range('a'..).count() }; (r, a) }
pub fn kbmap_own_a_range_1_count_in_4816(h: &Holder<BTreeMap<Own, i32>>) -> usize { h.x.range(Own::new(1, "a")..).count() }
pub fn kbmap_odd_a_range_1_count_here_4824(_n: i32) -> (usize, BTreeMap<Odd, i32>) { #[allow(unused_mut)] let mut a: BTreeMap<Odd, i32> = BTreeMap::from([(Odd(3), 0), (Odd(-1), 1), (Odd(2), 2), (Odd(1), 3)]); let r = { a.range(Odd(-1)..).count() }; (r, a) }
pub fn hset_boxed_a_contains_2_4832(a: &HashSet<Box<Own>>) -> bool { a.contains(&Box::new(Own::new(2, "b"))) }
pub fn hset_dur_a_contains_2_here_4840(_n: i32) -> (bool, HashSet<Duration>) { #[allow(unused_mut)] let mut a: HashSet<Duration> = HashSet::from([Duration::from_millis(3), Duration::from_millis(1), Duration::from_millis(2), Duration::from_millis(1)]); let r = { a.contains(&Duration::from_millis(2)) }; (r, a) }
pub fn hset_usize_a_len_in_4848(h: &Holder<HashSet<usize>>) -> usize { h.x.len() }
pub fn hset_char_a_len_here_4856(_n: i32) -> (usize, HashSet<char>) { #[allow(unused_mut)] let mut a: HashSet<char> = HashSet::from(['c', 'a', 'ß', 'a']); let r = { a.len() }; (r, a) }
pub fn hset_own_a_iter_map_x_k_sum_i64_in_4864(h: &Holder<HashSet<Own>>) -> i64 { h.x.iter().map(|x| x.n).sum::<i64>() }
pub fn hset_odd_a_iter_any_x_p_here_4872(_n: i32) -> (bool, HashSet<Odd>) { #[allow(unused_mut)] let mut a: HashSet<Odd> = HashSet::from([Odd(3), Odd(-1), Odd(2), Odd(1)]); let r = { a.iter().any(|x| x.0 > 1) }; (r, a) }
pub fn hset_list_a_iter_any_x_p_in_4880(h: &Holder<HashSet<Vec<i32>>>) -> bool { h.x.iter().any(|x| x.len() > 1) }
pub fn hset_dur_a_get_0_in_4888<'a>(h: &'a Holder<HashSet<Duration>>) -> Option<&'a Duration> { h.x.get(&Duration::from_millis(3)) }
pub fn hset_u64_a_is_subset_hashset_from_0_2_in_4896(h: &Holder<HashSet<u64>>) -> bool { h.x.is_subset(&HashSet::from([3, 2])) }
pub fn hset_string_a_is_subset_hashset_from_0_2_here_4904(_n: i32) -> (bool, HashSet<String>) { #[allow(unused_mut)] let mut a: HashSet<String> = HashSet::from(["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()]); let r = { a.is_subset(&HashSet::from(["cc".to_string(), "bé".to_string()])) }; (r, a) }
pub fn hset_pair_a_is_disjoint_hashset_from_0_in_4912(h: &Holder<HashSet<Pair>>) -> bool { h.x.is_disjoint(&HashSet::from([Pair(3, 1), Pair(2, 2)])) }
pub fn hset_opt_a_intersection_hashset_from__4921(a: &HashSet<Option<String>>) -> usize { a.intersection(&HashSet::from([Some("c".to_string()), Some("b".to_string())])).count() }
pub fn hset_rc_a_intersection_hashset_from__4929(a: &HashSet<Rc<Own>>) -> usize { a.intersection(&HashSet::from([Rc::new(Own::new(3, "c")), Rc::new(Own::new(2, "b"))])).count() }
pub fn hset_i32_a_union_hashset_from_0_2_cou_here_4937(_n: i32) -> (usize, HashSet<i32>) { #[allow(unused_mut)] let mut a: HashSet<i32> = HashSet::from([3, 1, 2, 1]); let r = { a.union(&HashSet::from([3, 2])).count() }; (r, a) }
pub fn hset_u64_a_difference_hashset_from_0__4945(a: &HashSet<u64>) -> usize { a.difference(&HashSet::from([3, 2])).count() }
pub fn hset_string_a_difference_hashset_from_0__here_4953(_n: i32) -> (usize, HashSet<String>) { #[allow(unused_mut)] let mut a: HashSet<String> = HashSet::from(["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()]); let r = { a.difference(&HashSet::from(["cc".to_string(), "bé".to_string()])).count() }; (r, a) }
pub fn hset_u8_a_intersection_hashset_from__in_4961(h: &Holder<HashSet<u8>>) -> HashSet<u8> { h.x.intersection(&HashSet::from([3, 2])).cloned().collect::<HashSet<u8>>() }
pub fn hset_bool_a_intersection_hashset_from__here_4969(_n: i32) -> (HashSet<bool>, HashSet<bool>) { #[allow(unused_mut)] let mut a: HashSet<bool> = HashSet::from([true, false, true, false]); let r = { a.intersection(&HashSet::from([true, true])).cloned().collect::<HashSet<bool>>() }; (r, a) }
pub fn hset_own_a_hashset_from_0_2_4977(a: &HashSet<Own>) -> HashSet<Own> { a & &HashSet::from([Own::new(3, "c"), Own::new(2, "b")]) }
pub fn hset_odd_a_clone_4985(a: &HashSet<Odd>) -> HashSet<Odd> { a.clone() }
pub fn hset_list_a_clone_4993(a: &HashSet<Vec<i32>>) -> HashSet<Vec<i32>> { a.clone() }
pub fn hset_kind_let_mut_n_0_for_x_in_a_n_k_n_here_5001(_n: i32) -> (i64, HashSet<Kind>) { let mut v: HashSet<Kind> = HashSet::from([Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]); let r = { let a = &v; { let mut n = 0; for x in a { n += x.size(); } n } }; (r, v) }
pub fn hset_opt_a_insert_2_5009(a: &mut HashSet<Option<String>>) -> bool { a.insert(Some("b".to_string())) }
pub fn hset_rc_a_insert_2_here_5017(_n: i32) -> (bool, HashSet<Rc<Own>>) { #[allow(unused_mut)] let mut a: HashSet<Rc<Own>> = HashSet::from([Rc::new(Own::new(3, "c")), Rc::new(Own::new(1, "a")), Rc::new(Own::new(2, "b")), Rc::new(Own::new(1, "a"))]); let r = { a.insert(Rc::new(Own::new(2, "b"))) }; (r, a) }
pub fn hset_i32_a_insert_0_in_5025(h: &mut Holder<HashSet<i32>>) -> bool { h.x.insert(3) }
pub fn hset_u64_a_insert_0_here_5033(_n: i32) -> (bool, HashSet<u64>) { #[allow(unused_mut)] let mut a: HashSet<u64> = HashSet::from([3, 18446744073709551615, 2, 1]); let r = { a.insert(3) }; (r, a) }
pub fn hset_string_a_remove_2_in_5041(h: &mut Holder<HashSet<String>>) -> bool { h.x.remove(&"bé".to_string()) }
pub fn hset_pair_a_take_2_here_5049(_n: i32) -> (Option<Pair>, HashSet<Pair>) { #[allow(unused_mut)] let mut a: HashSet<Pair> = HashSet::from([Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]); let r = { a.take(&Pair(2, 2)) }; (r, a) }
pub fn hset_opt_a_take_2_5058(a: &mut HashSet<Option<String>>) -> Option<Option<String>> { a.take(&Some("b".to_string())) }
pub fn hset_rc_a_retain_x_p_here_5066(_n: i32) -> ((), HashSet<Rc<Own>>) { #[allow(unused_mut)] let mut a: HashSet<Rc<Own>> = HashSet::from([Rc::new(Own::new(3, "c")), Rc::new(Own::new(1, "a")), Rc::new(Own::new(2, "b")), Rc::new(Own::new(1, "a"))]); let r = { a.retain(|x| x.n > 1); }; (r, a) }
pub fn hset_i32_a_extend_0_2_5074(a: &mut HashSet<i32>) { a.extend([3, 2]); }
pub fn hset_u64_a_extend_0_2_here_5082(_n: i32) -> ((), HashSet<u64>) { #[allow(unused_mut)] let mut a: HashSet<u64> = HashSet::from([3, 18446744073709551615, 2, 1]); let r = { a.extend([3, 2]); }; (r, a) }
pub fn hset_string_a_replace_2_in_5090(h: &mut Holder<HashSet<String>>) -> Option<String> { h.x.replace("bé".to_string()) }
pub fn hset_pair_a_replace_2_in_5098(h: &mut Holder<HashSet<Pair>>) -> Option<Pair> { h.x.replace(Pair(2, 2)) }
pub fn hset_opt_a_clear_5106(a: &mut HashSet<Option<String>>) { a.clear(); }
pub fn hset_rc_if_a_insert_1_a_clear_5114(a: &mut HashSet<Rc<Own>>) { if a.insert(Rc::new(Own::new(1, "a"))) { a.clear(); } }
pub fn hset_i32_if_a_insert_1_a_clear_5122(a: &mut HashSet<i32>) { if a.insert(1) { a.clear(); } }
pub fn hset_bool_a_into_iter_map_x_let_x_x_k__5130(a: HashSet<bool>) -> i64 { a.into_iter().map(|x| {let x = &x; *x as i64}).sum::<i64>() }
pub fn hset_own_a_into_iter_filter_x_p_count_here_5138(_n: i32) -> usize { #[allow(unused_mut)] let mut a: HashSet<Own> = HashSet::from([Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]); a.into_iter().filter(|x| x.n > 1).count() }
pub fn hset_odd_a_hashset_from_0_2_5146(a: HashSet<Odd>) -> bool { a == HashSet::from([Odd(3), Odd(2)]) }
pub fn bset_rc_a_contains_2_5154(a: &BTreeSet<Rc<Own>>) -> bool { a.contains(&Rc::new(Own::new(2, "b"))) }
pub fn bset_i32_a_contains_2_5162(a: &BTreeSet<i32>) -> bool { a.contains(&2) }
pub fn bset_u64_a_len_here_5170(_n: i32) -> (usize, BTreeSet<u64>) { #[allow(unused_mut)] let mut a: BTreeSet<u64> = BTreeSet::from([3, 18446744073709551615, 2, 1]); let r = { a.len() }; (r, a) }
pub fn bset_string_a_iter_map_x_k_sum_i64_5178(a: &BTreeSet<String>) -> i64 { a.iter().map(|x| x.len() as i64).sum::<i64>() }
pub fn bset_pair_a_iter_map_x_k_sum_i64_here_5186(_n: i32) -> (i64, BTreeSet<Pair>) { #[allow(unused_mut)] let mut a: BTreeSet<Pair> = BTreeSet::from([Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]); let r = { a.iter().map(|x| x.0 as i64).sum::<i64>() }; (r, a) }
pub fn bset_tup_a_iter_any_x_p_in_5194(h: &Holder<BTreeSet<(i32, String)>>) -> bool { h.x.iter().any(|x| x.0 > 1) }
pub fn bset_boxed_a_iter_any_x_p_here_5202(_n: i32) -> (bool, BTreeSet<Box<Own>>) { #[allow(unused_mut)] let mut a: BTreeSet<Box<Own>> = BTreeSet::from([Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]); let r = { a.iter().any(|x| x.n > 1) }; (r, a) }
pub fn bset_i32_a_get_0_in_5210<'a>(h: &'a Holder<BTreeSet<i32>>) -> Option<&'a i32> { h.x.get(&3) }
pub fn bset_bool_a_is_subset_btreeset_from_0__here_5218(_n: i32) -> (bool, BTreeSet<bool>) { #[allow(unused_mut)] let mut a: BTreeSet<bool> = BTreeSet::from([true, false, true, false]); let r = { a.is_subset(&BTreeSet::from([true, true])) }; (r, a) }
pub fn bset_text_a_is_disjoint_btreeset_from__5226(a: &BTreeSet<&'static str>) -> bool { a.is_disjoint(&BTreeSet::from(["cc", "bé"])) }
pub fn bset_kind_a_is_disjoint_btreeset_from__here_5234(_n: i32) -> (bool, BTreeSet<Kind>) { #[allow(unused_mut)] let mut a: BTreeSet<Kind> = BTreeSet::from([Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]); let r = { a.is_disjoint(&BTreeSet::from([Kind::Two(3), Kind::Named { a: 2, b: "b".to_string() }])) }; (r, a) }
pub fn bset_list_a_intersection_btreeset_from_5243(a: &BTreeSet<Vec<i32>>) -> usize { a.intersection(&BTreeSet::from([vec![3, 1], vec![2, 2, 2]])).count() }
pub fn bset_rc_a_intersection_btreeset_from_in_5251(h: &Holder<BTreeSet<Rc<Own>>>) -> usize { h.x.intersection(&BTreeSet::from([Rc::new(Own::new(3, "c")), Rc::new(Own::new(2, "b"))])).count() }
pub fn bset_u8_a_union_btreeset_from_0_2_co_5259(a: &BTreeSet<u8>) -> usize { a.union(&BTreeSet::from([3, 2])).count() }
pub fn bset_bool_a_difference_btreeset_from_0_5267(a: &BTreeSet<bool>) -> usize { a.difference(&BTreeSet::from([true, true])).count() }
pub fn bset_text_a_difference_btreeset_from_0_5275(a: &BTreeSet<&'static str>) -> usize { a.difference(&BTreeSet::from(["cc", "bé"])).count() }
pub fn bset_usize_a_intersection_btreeset_from_here_5283(_n: i32) -> (BTreeSet<usize>, BTreeSet<usize>) { #[allow(unused_mut)] let mut a: BTreeSet<usize> = BTreeSet::from([3, 1, 2, 1]); let r = { a.intersection(&BTreeSet::from([3, 2])).cloned().collect::<BTreeSet<usize>>() }; (r, a) }
pub fn bset_char_a_btreeset_from_0_2_5291(a: &BTreeSet<char>) -> BTreeSet<char> { a & &BTreeSet::from(['c', 'ß']) }
pub fn bset_own_a_btreeset_from_0_2_in_5299(h: &Holder<BTreeSet<Own>>) -> BTreeSet<Own> { (&h.x) & &BTreeSet::from([Own::new(3, "c"), Own::new(2, "b")]) }
pub fn bset_tup_a_clone_5307(a: &BTreeSet<(i32, String)>) -> BTreeSet<(i32, String)> { a.clone() }
pub fn bset_list_a_clone_in_5315(h: &Holder<BTreeSet<Vec<i32>>>) -> BTreeSet<Vec<i32>> { h.x.clone() }
pub fn bset_odd_let_mut_n_0_for_x_in_a_n_k_n_5323(a: &BTreeSet<Odd>) -> i64 { { let mut n = 0; for x in a { n += x.0 as i64; } n } }
pub fn bset_list_a_insert_2_5331(a: &mut BTreeSet<Vec<i32>>) -> bool { a.insert(vec![2, 2, 2]) }
pub fn bset_arr_a_insert_2_5339(a: &mut BTreeSet<[u8; 2]>) -> bool { a.insert([2, 9]) }
pub fn bset_u8_a_insert_0_here_5347(_n: i32) -> (bool, BTreeSet<u8>) { #[allow(unused_mut)] let mut a: BTreeSet<u8> = BTreeSet::from([3, 1, 2, 1]); let r = { a.insert(3) }; (r, a) }
pub fn bset_bool_a_remove_2_5355(a: &mut BTreeSet<bool>) -> bool { a.remove(&true) }
pub fn bset_text_a_remove_2_here_5363(_n: i32) -> (bool, BTreeSet<&'static str>) { #[allow(unused_mut)] let mut a: BTreeSet<&'static str> = BTreeSet::from(["cc", "a", "bé", "a"]); let r = { a.remove(&"bé") }; (r, a) }
pub fn bset_odd_a_take_2_5372(a: &mut BTreeSet<Odd>) -> Option<Odd> { a.take(&Odd(2)) }
pub fn bset_opt_a_take_2_in_5380(h: &mut Holder<BTreeSet<Option<String>>>) -> Option<Option<String>> { h.x.take(&Some("b".to_string())) }
pub fn bset_arr_a_retain_x_p_5388(a: &mut BTreeSet<[u8; 2]>) { a.retain(|x| x[0] > 1); }
pub fn bset_u8_a_extend_0_2_5396(a: &mut BTreeSet<u8>) { a.extend([3, 2]); }
pub fn bset_bool_a_extend_0_2_5404(a: &mut BTreeSet<bool>) { a.extend([true, true]); }
pub fn bset_text_a_replace_2_in_5412(h: &mut Holder<BTreeSet<&'static str>>) -> Option<&'static str> { h.x.replace("bé") }
pub fn bset_kind_a_clear_here_5420(_n: i32) -> ((), BTreeSet<Kind>) { #[allow(unused_mut)] let mut a: BTreeSet<Kind> = BTreeSet::from([Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]); let r = { a.clear(); }; (r, a) }
pub fn bset_opt_a_clear_in_5428(h: &mut Holder<BTreeSet<Option<String>>>) { h.x.clear(); }
pub fn bset_arr_if_a_insert_1_a_clear_5436(a: &mut BTreeSet<[u8; 2]>) { if a.insert([1, 0]) { a.clear(); } }
pub fn bset_i32_if_a_insert_1_a_clear_in_5444(h: &mut Holder<BTreeSet<i32>>) { if h.x.insert(1) { h.x.clear(); } }
pub fn bset_char_a_into_iter_map_x_let_x_x_k__5452(a: BTreeSet<char>) -> i64 { a.into_iter().map(|x| {let x = &x; *x as i64}).sum::<i64>() }
pub fn bset_pair_a_into_iter_filter_x_p_count_here_5460(_n: i32) -> usize { #[allow(unused_mut)] let mut a: BTreeSet<Pair> = BTreeSet::from([Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]); a.into_iter().filter(|x| x.0 > 1).count() }
pub fn bset_tup_a_btreeset_from_0_2_5468(a: BTreeSet<(i32, String)>) -> bool { a == BTreeSet::from([(3, "c".to_string()), (2, "b".to_string())]) }
pub fn bset_rc_a_first_in_5476<'a>(h: &'a Holder<BTreeSet<Rc<Own>>>) -> Option<&'a Rc<Own>> { h.x.first() }
pub fn bset_u8_a_first_in_5484<'a>(h: &'a Holder<BTreeSet<u8>>) -> Option<&'a u8> { h.x.first() }
pub fn bset_string_a_last_5492<'a>(a: &'a BTreeSet<String>) -> Option<&'a String> { a.last() }
pub fn bset_kind_a_last_5500<'a>(a: &'a BTreeSet<Kind>) -> Option<&'a Kind> { a.last() }
pub fn bset_list_a_iter_collect_vec_in_5508<'a>(h: &'a Holder<BTreeSet<Vec<i32>>>) -> Vec<&'a Vec<i32>> { h.x.iter().collect::<Vec<_>>() }
pub fn bset_dur_a_iter_collect_vec_in_5516<'a>(h: &'a Holder<BTreeSet<Duration>>) -> Vec<&'a Duration> { h.x.iter().collect::<Vec<_>>() }
pub fn bset_bool_a_range_1_next_5524<'a>(a: &'a BTreeSet<bool>) -> Option<&'a bool> { a.range(false..).next() }
pub fn bset_own_a_range_1_next_5532<'a>(a: &'a BTreeSet<Own>) -> Option<&'a Own> { a.range(Own::new(1, "a")..).next() }
pub fn bset_tup_a_iter_next_back_5540<'a>(a: &'a BTreeSet<(i32, String)>) -> Option<&'a (i32, String)> { a.iter().next_back() }
pub fn bset_rc_a_iter_next_back_in_5548<'a>(h: &'a Holder<BTreeSet<Rc<Own>>>) -> Option<&'a Rc<Own>> { h.x.iter().next_back() }
pub fn bset_u8_a_iter_next_back_in_5556<'a>(h: &'a Holder<BTreeSet<u8>>) -> Option<&'a u8> { h.x.iter().next_back() }
pub fn bset_char_a_pop_first_5564(a: &mut BTreeSet<char>) -> Option<char> { a.pop_first() }
pub fn bset_own_a_pop_first_5572(a: &mut BTreeSet<Own>) -> Option<Own> { a.pop_first() }
pub fn bset_kind_a_pop_first_in_5580(h: &mut Holder<BTreeSet<Kind>>) -> Option<Kind> { h.x.pop_first() }
pub fn bset_list_a_pop_last_5588(a: &mut BTreeSet<Vec<i32>>) -> Option<Vec<i32>> { a.pop_last() }
pub fn bset_rc_a_pop_last_in_5596(h: &mut Holder<BTreeSet<Rc<Own>>>) -> Option<Rc<Own>> { h.x.pop_last() }
pub fn bset_i32_a_pop_last_here_5604(_n: i32) -> (Option<i32>, BTreeSet<i32>) { #[allow(unused_mut)] let mut a: BTreeSet<i32> = BTreeSet::from([3, 1, 2, 1]); let r = { a.pop_last() }; (r, a) }
pub fn bset_bool_a_into_iter_collect_vec_here_5612(_n: i32) -> Vec<bool> { #[allow(unused_mut)] let mut a: BTreeSet<bool> = BTreeSet::from([true, false, true, false]); a.into_iter().collect::<Vec<_>>() }
pub fn bset_pair_a_into_iter_collect_vec_5620(a: BTreeSet<Pair>) -> Vec<Pair> { a.into_iter().collect::<Vec<_>>() }
pub fn box_kind_let_x_a_k_in_5628(h: &Holder<Box<Kind>>) -> i64 { { let x = &**(&h.x); x.size() } }
pub fn box_opt_a_in_5636<'a>(h: &'a Holder<Box<Option<String>>>) -> &'a Option<String> { &**(&h.x) }
pub fn box_text_a_as_ref_5644<'a>(a: &'a Box<&'static str>) -> &'a &'static str { a.as_ref() }
pub fn box_bool_a_0_in_5652(h: &Holder<Box<bool>>) -> bool { **(&h.x) == true }
pub fn box_u8_a_clone_5660(a: &Box<u8>) -> u8 { (**a).clone() }
pub fn box_f64_a_clone_5668(a: &Box<f64>) -> Box<f64> { a.clone() }
pub fn box_i32_format_a_5676(a: &Box<i32>) -> String { format!("{a}") }
pub fn box_kind_format_a_here_5687(_n: i32) -> (String, Box<Kind>) { let mut v: Box<Kind> = Box::new(Kind::Two(3)); let r = { let a = &v; format!("{a:?}") }; (r, v) }
pub fn box_odd_a_cmp_box_new_1_5698(a: &Box<Odd>) -> Ordering { a.cmp(&Box::new(Odd(-1))) }
pub fn box_u64_a_5706(a: &Box<u64>) -> u64 { **a }
pub fn box_char_a_here_5714(_n: i32) -> (char, Box<char>) { let mut v: Box<char> = Box::new('c'); let r = { let a = &v; **a }; (r, v) }
pub fn box_string_a_here_5722(_n: i32) -> Box<String> { #[allow(unused_mut)] let mut a: Box<String> = Box::new("cc".to_string()); a }
pub fn box_pair_vec_a_5730(a: Box<Pair>) -> Vec<Box<Pair>> { vec![a] }
pub fn box_i32_some_a_here_5738(_n: i32) -> Option<Box<i32>> { #[allow(unused_mut)] let mut a: Box<i32> = Box::new(3); Some(a) }
pub fn rc_f64_let_x_a_k_in_5746(h: &Holder<Rc<f64>>) -> i64 { { let x = &**(&h.x); *x as i64 } }
pub fn rc_boxed_a_5754<'a>(a: &'a Rc<Box<Own>>) -> &'a Box<Own> { &**a }
pub fn rc_text_a_as_ref_in_5762<'a>(h: &'a Holder<Rc<&'static str>>) -> &'a &'static str { h.x.as_ref() }
pub fn rc_text_a_0_in_5770(h: &Holder<Rc<&'static str>>) -> bool { **(&h.x) == "cc" }
pub fn rc_string_a_clone_here_5778(_n: i32) -> (String, Rc<String>) { let mut v: Rc<String> = Rc::new("cc".to_string()); let r = { let a = &v; (**a).clone() }; (r, v) }
pub fn rc_pair_a_clone_in_5786(h: &Holder<Rc<Pair>>) -> Pair { (**(&h.x)).clone() }
pub fn rc_opt_a_clone_5794(a: &Rc<Option<String>>) -> Rc<Option<String>> { a.clone() }
pub fn rc_string_format_a_5804(a: &Rc<String>) -> String { format!("{a}") }
pub fn rc_boxed_format_a_here_5815(_n: i32) -> (String, Rc<Box<Own>>) { let mut v: Rc<Box<Own>> = Rc::new(Box::new(Own::new(3, "c"))); let r = { let a = &v; format!("{a:?}") }; (r, v) }
pub fn rc_arr_a_cmp_rc_new_1_5824(a: &Rc<[u8; 2]>) -> Ordering { a.cmp(&Rc::new([1, 0])) }
pub fn rc_arr_a_in_5832(h: &Holder<Rc<[u8; 2]>>) -> [u8; 2] { **(&h.x) }
pub fn rc_own_a_here_5840(_n: i32) -> Rc<Own> { #[allow(unused_mut)] let mut a: Rc<Own> = Rc::new(Own::new(3, "c")); a }
pub fn rc_tup_let_x_a_k_here_5848(_n: i32) -> i64 { #[allow(unused_mut)] let mut a: Rc<(i32, String)> = Rc::new((3, "c".to_string())); { let x = &*a; x.0 as i64 } }
pub fn rc_own_some_a_5856(a: Rc<Own>) -> Option<Rc<Own>> { Some(a) }
pub fn arc_pair_let_x_a_k_here_5864(_n: i32) -> (i64, Arc<Pair>) { let mut v: Arc<Pair> = Arc::new(Pair(3, 1)); let r = { let a = &v; { let x = &**a; x.0 as i64 } }; (r, v) }
pub fn arc_boxed_let_x_a_k_in_5872(h: &Holder<Arc<Box<Own>>>) -> i64 { { let x = &**(&h.x); x.n } }
pub fn arc_kind_a_as_ref_5880<'a>(a: &'a Arc<Kind>) -> &'a Kind { a.as_ref() }
pub fn arc_kind_a_0_here_5888(_n: i32) -> (bool, Arc<Kind>) { let mut v: Arc<Kind> = Arc::new(Kind::Two(3)); let r = { let a = &v; **a == Kind::Two(3) }; (r, v) }
pub fn arc_opt_a_0_in_5896(h: &Holder<Arc<Option<String>>>) -> bool { **(&h.x) == Some("c".to_string()) }
pub fn arc_arr_a_clone_5904(a: &Arc<[u8; 2]>) -> [u8; 2] { (**a).clone() }
pub fn arc_u8_a_clone_here_5912(_n: i32) -> (Arc<u8>, Arc<u8>) { #[allow(unused_mut)] let mut a: Arc<u8> = Arc::new(3); let r = { a.clone() }; (r, a) }
pub fn arc_boxed_format_a_5921(a: &Arc<Box<Own>>) -> String { format!("{a}") }
pub fn arc_i32_format_a_here_5932(_n: i32) -> (String, Arc<i32>) { let mut v: Arc<i32> = Arc::new(3); let r = { let a = &v; format!("{a:?}") }; (r, v) }
pub fn arc_u8_a_cmp_arc_new_1_here_5942(_n: i32) -> (Ordering, Arc<u8>) { #[allow(unused_mut)] let mut a: Arc<u8> = Arc::new(3); let r = { a.cmp(&Arc::new(1)) }; (r, a) }
pub fn arc_u8_a_in_5950(h: &Holder<Arc<u8>>) -> u8 { **(&h.x) }
pub fn arc_own_a_here_5958(_n: i32) -> Arc<Own> { #[allow(unused_mut)] let mut a: Arc<Own> = Arc::new(Own::new(3, "c")); a }
pub fn arc_tup_let_x_a_k_5966(a: Arc<(i32, String)>) -> i64 { { let x = &*a; x.0 as i64 } }
pub fn arc_own_vec_a_5974(a: Arc<Own>) -> Vec<Arc<Own>> { vec![a] }
pub fn arc_tup_some_a_5982(a: Arc<(i32, String)>) -> Option<Arc<(i32, String)>> { Some(a) }
pub fn box_string_a_here_5990(_n: i32) -> String { #[allow(unused_mut)] let mut a: Box<String> = Box::new("cc".to_string()); *a }
pub fn box_pair_let_x_a_some_x_here_5998(_n: i32) -> Option<Pair> { #[allow(unused_mut)] let mut a: Box<Pair> = Box::new(Pair(3, 1)); { let x = *a; Some(x) } }
pub fn box_i32_a_1_here_6006(_n: i32) -> ((), Box<i32>) { let mut v: Box<i32> = Box::new(3); let r = { let a = &mut v; **a = 1; }; (r, v) }
pub fn box_text_a_1_in_6014(h: &mut Holder<Box<&'static str>>) { **(&mut h.x) = "a"; }
pub fn box_tup_std_mem_replace_mut_a_1_6022(a: &mut Box<(i32, String)>) -> (i32, String) { std::mem::replace(&mut **a, (1, "a".to_string())) }
pub fn box_i32_a_box_new_2_here_6030(_n: i32) -> ((), Box<i32>) { let mut v: Box<i32> = Box::new(3); let r = { let a = &mut v; *a = Box::new(2); }; (r, v) }
pub fn rc_text_rc_strong_count_a_in_6038(h: &Holder<Rc<&'static str>>) -> usize { Rc::strong_count((&h.x)) }
pub fn rc_tup_rc_ptr_eq_a_a_clone_6046(a: &Rc<(i32, String)>) -> bool { Rc::ptr_eq(a, &a.clone()) }
pub fn rc_i32_rc_downgrade_a_upgrade_is_so_here_6054(_n: i32) -> (bool, Rc<i32>) { let mut v: Rc<i32> = Rc::new(3); let r = { let a = &v; Rc::downgrade(a).upgrade().is_some() }; (r, v) }
pub fn rc_kind_rc_into_inner_a_here_6062(_n: i32) -> Option<Kind> { #[allow(unused_mut)] let mut a: Rc<Kind> = Rc::new(Kind::Two(3)); Rc::into_inner(a) }
pub fn rc_boxed_rc_get_mut_a_unwrap_1_6070(a: &mut Rc<Box<Own>>) { *Rc::get_mut(a).unwrap() = Box::new(Own::new(1, "a")); }
pub fn rc_f64_rc_make_mut_a_1_6078(a: &mut Rc<f64>) { *Rc::make_mut(a) = 1.0; }
pub fn arc_string_arc_strong_count_a_6086(a: &Arc<String>) -> usize { Arc::strong_count(a) }
pub fn arc_kind_arc_ptr_eq_a_arc_clone_a_here_6094(_n: i32) -> (bool, Arc<Kind>) { let mut v: Arc<Kind> = Arc::new(Kind::Two(3)); let r = { let a = &v; Arc::ptr_eq(a, &Arc::clone(a)) }; (r, v) }
pub fn arc_text_arc_make_mut_a_1_6102(a: &mut Arc<&'static str>) { *Arc::make_mut(a) = "a"; }
pub fn arc_opt_arc_get_mut_a_unwrap_2_in_6110(h: &mut Holder<Arc<Option<String>>>) { *Arc::get_mut((&mut h.x)).unwrap() = Some("b".to_string()); }
pub fn arc_own_arc_try_unwrap_a_ok_here_6118(_n: i32) -> Option<Own> { #[allow(unused_mut)] let mut a: Arc<Own> = Arc::new(Own::new(3, "c")); Arc::try_unwrap(a).ok() }
pub fn cell_pair_let_x_a_borrow_k_in_6126(h: &Holder<RefCell<Pair>>) -> i64 { { let x = &*h.x.borrow(); x.0 as i64 } }
pub fn cell_i32_a_borrow_mut_1_6134(a: &RefCell<i32>) { *a.borrow_mut() = 1; }
pub fn cell_text_std_mem_replace_mut_a_borrow_6142(a: &RefCell<&'static str>) -> &'static str { std::mem::replace(&mut *a.borrow_mut(), "a") }
pub fn cell_pair_a_borrow_clone_6150(a: &RefCell<Pair>) -> Pair { a.borrow().clone() }
pub fn cell_tup_a_borrow_clone_here_6158(_n: i32) -> ((i32, String), RefCell<(i32, String)>) { #[allow(unused_mut)] let mut a: RefCell<(i32, String)> = RefCell::new((3, "c".to_string())); let r = { a.borrow().clone() }; (r, a) }
pub fn cell_rc_a_borrow_0_in_6166(h: &Holder<RefCell<Rc<Own>>>) -> bool { *h.x.borrow() == Rc::new(Own::new(3, "c")) }
pub fn cell_char_std_mem_take_mut_a_borrow_mu_6174(a: &RefCell<char>) -> char { std::mem::take(&mut *a.borrow_mut()) }
pub fn cell_tup_let_mut_g_a_borrow_mut_g_2_l_6182(a: &RefCell<(i32, String)>) -> i64 { { { let mut g = a.borrow_mut(); *g = (2, "b".to_string()); } let g = a.borrow(); let x = &*g; x.0 as i64 } }
pub fn cell_f64_a_borrow_mut_2_6190(a: &RefCell<f64>) { *a.borrow_mut() += 2.25; }
pub fn cell_usize_a_borrow_mut_2_here_6198(_n: i32) -> ((), RefCell<usize>) { let mut v: RefCell<usize> = RefCell::new(3); let r = { let a = &v; *a.borrow_mut() += 2; }; (r, v) }
pub fn rcell_own_let_x_a_borrow_k_in_6206(h: &Holder<Rc<RefCell<Own>>>) -> i64 { { let x = &*h.x.borrow(); x.n } }
pub fn rcell_pair_a_borrow_mut_1_6214(a: &Rc<RefCell<Pair>>) { *a.borrow_mut() = Pair(1, 2); }
pub fn rcell_boxed_std_mem_replace_mut_a_borrow_6222(a: &Rc<RefCell<Box<Own>>>) -> Box<Own> { std::mem::replace(&mut *a.borrow_mut(), Box::new(Own::new(1, "a"))) }
pub fn rcell_opt_a_borrow_clone_6230(a: &Rc<RefCell<Option<String>>>) -> Option<String> { a.borrow().clone() }
pub fn rcell_rc_a_borrow_clone_here_6238(_n: i32) -> (Rc<Own>, Rc<RefCell<Rc<Own>>>) { #[allow(unused_mut)] let mut a: Rc<RefCell<Rc<Own>>> = Rc::new(RefCell::new(Rc::new(Own::new(3, "c")))); let r = { a.borrow().clone() }; (r, a) }
pub fn rcell_u8_a_borrow_0_in_6246(h: &Holder<Rc<RefCell<u8>>>) -> bool { *h.x.borrow() == 3 }
pub fn rcell_pair_std_mem_take_mut_a_borrow_mu_here_6254(_n: i32) -> (Pair, Rc<RefCell<Pair>>) { let mut v: Rc<RefCell<Pair>> = Rc::new(RefCell::new(Pair(3, 1))); let r = { let a = &v; std::mem::take(&mut *a.borrow_mut()) }; (r, v) }
pub fn rcell_text_let_mut_g_a_borrow_mut_g_2_l_in_6262(h: &Holder<Rc<RefCell<&'static str>>>) -> i64 { { { let mut g = h.x.borrow_mut(); *g = "bé"; } let g = h.x.borrow(); let x = &*g; x.len() as i64 } }
pub fn rcell_i32_a_borrow_mut_2_6271(a: &Rc<RefCell<i32>>) { *a.borrow_mut() += 2; }
pub fn mutex_pair_let_x_a_lock_unwrap_k_6279(a: &Mutex<Pair>) -> i64 { { let x = &*a.lock().unwrap(); x.0 as i64 } }
pub fn mutex_boxed_let_x_a_lock_unwrap_k_here_6287(_n: i32) -> (i64, Mutex<Box<Own>>) { let mut v: Mutex<Box<Own>> = Mutex::new(Box::new(Own::new(3, "c"))); let r = { let a = &v; { let x = &*a.lock().unwrap(); x.n } }; (r, v) }
pub fn mutex_own_a_lock_unwrap_1_in_6295(h: &Holder<Mutex<Own>>) { *h.x.lock().unwrap() = Own::new(1, "a"); }
pub fn mutex_pair_std_mem_replace_mut_a_lock_u_6303(a: &Mutex<Pair>) -> Pair { std::mem::replace(&mut *a.lock().unwrap(), Pair(1, 2)) }
pub fn mutex_dur_a_lock_unwrap_clone_6311(a: &Mutex<Duration>) -> Duration { a.lock().unwrap().clone() }
pub fn mutex_u64_a_lock_unwrap_0_6319(a: &Mutex<u64>) -> bool { *a.lock().unwrap() == 3 }
pub fn mutex_char_a_lock_unwrap_0_here_6327(_n: i32) -> (bool, Mutex<char>) { let mut v: Mutex<char> = Mutex::new('c'); let r = { let a = &v; *a.lock().unwrap() == 'c' }; (r, v) }
pub fn mutex_opt_std_mem_take_mut_a_lock_unwr_in_6335(h: &Holder<Mutex<Option<String>>>) -> Option<String> { std::mem::take(&mut *h.x.lock().unwrap()) }
pub fn mutex_i32_let_mut_g_a_lock_unwrap_g_2__6343(a: &Mutex<i32>) -> i64 { { { let mut g = a.lock().unwrap(); *g = 2; } let g = a.lock().unwrap(); let x = &*g; *x as i64 } }
pub fn mutex_i32_a_lock_unwrap_2_6351(a: &Mutex<i32>) { *a.lock().unwrap() += 2; }
pub fn cell_own_a_replace_1_6359(a: &RefCell<Own>) -> Own { a.replace(Own::new(1, "a")) }
pub fn cell_f64_a_try_borrow_is_ok_here_6367(_n: i32) -> (bool, RefCell<f64>) { #[allow(unused_mut)] let mut a: RefCell<f64> = RefCell::new(3.5); let r = { a.try_borrow().is_ok() }; (r, a) }
pub fn cell_rc_a_take_6375(a: &RefCell<Rc<Own>>) -> Rc<Own> { a.take() }
pub fn cell_boxed_a_swap_refcell_new_2_in_6383(h: &Holder<RefCell<Box<Own>>>) { h.x.swap(&RefCell::new(Box::new(Own::new(2, "b")))); }
pub fn cell_kind_a_into_inner_6391(a: RefCell<Kind>) -> Kind { a.into_inner() }
pub fn cell_tup_a_get_mut_1_in_6399(h: &mut Holder<RefCell<(i32, String)>>) { *h.x.get_mut() = (1, "a".to_string()); }
pub fn mutex_own_a_try_lock_is_ok_6407(a: &Mutex<Own>) -> bool { a.try_lock().is_ok() }
pub fn optbox_pair_a_as_ref_map_x_let_x_x_k_6415(a: &Option<Box<Pair>>) -> Option<i64> { a.as_ref().map(|x| {let x = &**x; x.0 as i64}) }
pub fn optbox_boxed_a_as_deref_map_x_k_6423(a: &Option<Box<Box<Own>>>) -> Option<i64> { a.as_deref().map(|x| x.n) }
pub fn optbox_own_a_as_deref_6431<'a>(a: &'a Option<Box<Own>>) -> Option<&'a Own> { a.as_deref() }
pub fn optbox_pair_if_let_some_x_a_let_x_x_k_el_here_6439(_n: i32) -> (i64, Option<Box<Pair>>) { let mut v: Option<Box<Pair>> = Some(Box::new(Pair(3, 1))); let r = { let a = &v; if let Some(x) = a { let x = &**x; x.0 as i64 } else { 0 } }; (r, v) }
pub fn run(t: &mut Told) {
    t.one("c1::ok_opt_if_let_err_e_a_e_push_in_3218", || { let mut p0: Holder<Result<Option<String>, String>> = Holder { id: 7, x: Ok(Some("c".to_string())), name: "h".to_string() }; let r = format!("{:?}", { ok_opt_if_let_err_e_a_e_push_in_3218(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::hmap_own_a_is_empty_3226", || { let mut p0: HashMap<String, Own> = HashMap::from([("a".to_string(), Own::new(3, "c")), ("b".to_string(), Own::new(1, "a")), ("c".to_string(), Own::new(2, "b")), ("d".to_string(), Own::new(1, "a"))]); let r = format!("{:?}", { hmap_own_a_is_empty_3226(&p0) }); r });
    t.one("c1::hmap_pair_a_get_b_3234", || { let mut p0: HashMap<String, Pair> = HashMap::from([("a".to_string(), Pair(3, 1)), ("b".to_string(), Pair(1, 2)), ("c".to_string(), Pair(2, 2)), ("d".to_string(), Pair(1, 2))]); let r = format!("{:?}", { hmap_pair_a_get_b_3234(&p0) }); r });
    t.one("c1::hmap_i32_a_get_z_is_none_3242", || { let mut p0: HashMap<String, i32> = HashMap::from([("a".to_string(), 3), ("b".to_string(), 1), ("c".to_string(), 2), ("d".to_string(), 1)]); let r = format!("{:?}", { hmap_i32_a_get_z_is_none_3242(&p0) }); r });
    t.one("c1::hmap_text_a_contains_key_b_here_3250", || { let r = format!("{:?}", { hmap_text_a_contains_key_b_here_3250(1) }); r });
    t.one("c1::hmap_tup_a_get_b_map_x_k_unwrap_or_0_here_3258", || { let r = format!("{:?}", { hmap_tup_a_get_b_map_x_k_unwrap_or_0_here_3258(1) }); r });
    t.one("c1::hmap_string_a_values_map_x_k_sum_i64_3266", || { let mut p0: HashMap<String, String> = HashMap::from([("a".to_string(), "cc".to_string()), ("b".to_string(), "a".to_string()), ("c".to_string(), "bé".to_string()), ("d".to_string(), "a".to_string())]); let r = format!("{:?}", { hmap_string_a_values_map_x_k_sum_i64_3266(&p0) }); r });
    t.one("c1::hmap_kind_a_keys_count_in_3274", || { let mut p0: Holder<HashMap<String, Kind>> = Holder { id: 7, x: HashMap::from([("a".to_string(), Kind::Two(3)), ("b".to_string(), Kind::One), ("c".to_string(), Kind::Named { a: 2, b: "b".to_string() }), ("d".to_string(), Kind::One)]), name: "h".to_string() }; let r = format!("{:?}", { hmap_kind_a_keys_count_in_3274(&p0) }); r });
    t.one("c1::hmap_opt_a_iter_map___x_k_max_3282", || { let mut p0: HashMap<String, Option<String>> = HashMap::from([("a".to_string(), Some("c".to_string())), ("b".to_string(), None), ("c".to_string(), Some("b".to_string())), ("d".to_string(), None)]); let r = format!("{:?}", { hmap_opt_a_iter_map___x_k_max_3282(&p0) }); r });
    t.one("c1::hmap_string_a_iter_filter___x_let_x_x_p__here_3290", || { let r = format!("{:?}", { hmap_string_a_iter_filter___x_let_x_x_p__here_3290(1) }); r });
    t.one("c1::hmap_kind_a_values_any_x_p_in_3298", || { let mut p0: Holder<HashMap<String, Kind>> = Holder { id: 7, x: HashMap::from([("a".to_string(), Kind::Two(3)), ("b".to_string(), Kind::One), ("c".to_string(), Kind::Named { a: 2, b: "b".to_string() }), ("d".to_string(), Kind::One)]), name: "h".to_string() }; let r = format!("{:?}", { hmap_kind_a_values_any_x_p_in_3298(&p0) }); r });
    t.one("c1::hmap_opt_a_iter_max_by_key___x_let_x__3306", || { let mut p0: HashMap<String, Option<String>> = HashMap::from([("a".to_string(), Some("c".to_string())), ("b".to_string(), None), ("c".to_string(), Some("b".to_string())), ("d".to_string(), None)]); let r = format!("{:?}", { hmap_opt_a_iter_max_by_key___x_let_x__3306(&p0) }); r });
    t.one("c1::hmap_string_let_mut_l_vec___a_keys_clone_here_3314", || { let r = format!("{:?}", { hmap_string_let_mut_l_vec___a_keys_clone_here_3314(1) }); r });
    t.one("c1::hmap_f64_let_mut_l_vec___a_iter_colle_3322", || { let mut p0: HashMap<String, f64> = HashMap::from([("a".to_string(), 3.5), ("b".to_string(), 1.0), ("c".to_string(), 2.25), ("d".to_string(), 1.0)]); let r = format!("{:?}", { hmap_f64_let_mut_l_vec___a_iter_colle_3322(&p0) }); r });
    t.one("c1::hmap_opt_let_mut_n_0_for___x_in_a_n_k_in_3330", || { let mut p0: Holder<HashMap<String, Option<String>>> = Holder { id: 7, x: HashMap::from([("a".to_string(), Some("c".to_string())), ("b".to_string(), None), ("c".to_string(), Some("b".to_string())), ("d".to_string(), None)]), name: "h".to_string() }; let r = format!("{:?}", { hmap_opt_let_mut_n_0_for___x_in_a_n_k_in_3330(&p0) }); r });
    t.one("c1::hmap_own_let_mut_n_0_for_x_in_a_value_3338", || { let mut p0: HashMap<String, Own> = HashMap::from([("a".to_string(), Own::new(3, "c")), ("b".to_string(), Own::new(1, "a")), ("c".to_string(), Own::new(2, "b")), ("d".to_string(), Own::new(1, "a"))]); let r = format!("{:?}", { hmap_own_let_mut_n_0_for_x_in_a_value_3338(&p0) }); r });
    t.one("c1::hmap_f64_if_let_some_x_a_get_b_k_else_here_3346", || { let r = format!("{:?}", { hmap_f64_if_let_some_x_a_get_b_k_else_here_3346(1) }); r });
    t.one("c1::hmap_u64_a_clone_in_3354", || { let mut p0: Holder<HashMap<String, u64>> = Holder { id: 7, x: HashMap::from([("a".to_string(), 3), ("b".to_string(), 18446744073709551615), ("c".to_string(), 2), ("d".to_string(), 1)]), name: "h".to_string() }; let r = format!("{:?}", { hmap_u64_a_clone_in_3354(&p0) }); r });
    t.one("c1::hmap_string_a_values_cloned_collect_vec__3362", || { let mut p0: HashMap<String, String> = HashMap::from([("a".to_string(), "cc".to_string()), ("b".to_string(), "a".to_string()), ("c".to_string(), "bé".to_string()), ("d".to_string(), "a".to_string())]); let r = format!("{:?}", { hmap_string_a_values_cloned_collect_vec__3362(&p0) }); r });
    t.one("c1::hmap_kind_a_get_b_some_1_here_3370", || { let r = format!("{:?}", { hmap_kind_a_get_b_some_1_here_3370(1) }); r });
    t.one("c1::hmap_u8_a_a_clone_3378", || { let mut p0: HashMap<String, u8> = HashMap::from([("a".to_string(), 3), ("b".to_string(), 1), ("c".to_string(), 2), ("d".to_string(), 1)]); let r = format!("{:?}", { hmap_u8_a_a_clone_3378(&p0) }); r });
    t.one("c1::hmap_list_a_values_filter_x_x_1_count_in_3386", || { let mut p0: Holder<HashMap<String, Vec<i32>>> = Holder { id: 7, x: HashMap::from([("a".to_string(), vec![3, 1]), ("b".to_string(), vec![1]), ("c".to_string(), vec![2, 2, 2]), ("d".to_string(), vec![1])]), name: "h".to_string() }; let r = format!("{:?}", { hmap_list_a_values_filter_x_x_1_count_in_3386(&p0) }); r });
    t.one("c1::hmap_opt_a_insert_new_to_string_2_3394", || { let mut p0: HashMap<String, Option<String>> = HashMap::from([("a".to_string(), Some("c".to_string())), ("b".to_string(), None), ("c".to_string(), Some("b".to_string())), ("d".to_string(), None)]); let r = format!("{:?}", { hmap_opt_a_insert_new_to_string_2_3394(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::hmap_string_a_insert_b_to_string_2_here_3402", || { let r = format!("{:?}", { hmap_string_a_insert_b_to_string_2_here_3402(1) }); r });
    t.one("c1::hmap_kind_a_remove_b_in_3410", || { let mut p0: Holder<HashMap<String, Kind>> = Holder { id: 7, x: HashMap::from([("a".to_string(), Kind::Two(3)), ("b".to_string(), Kind::One), ("c".to_string(), Kind::Named { a: 2, b: "b".to_string() }), ("d".to_string(), Kind::One)]), name: "h".to_string() }; let r = format!("{:?}", { hmap_kind_a_remove_b_in_3410(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::hmap_opt_a_clear_3418", || { let mut p0: HashMap<String, Option<String>> = HashMap::from([("a".to_string(), Some("c".to_string())), ("b".to_string(), None), ("c".to_string(), Some("b".to_string())), ("d".to_string(), None)]); let r = format!("{:?}", { hmap_opt_a_clear_3418(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::hmap_string_a_retain___x_let_x_x_p_here_3426", || { let r = format!("{:?}", { hmap_string_a_retain___x_let_x_x_p_here_3426(1) }); r });
    t.one("c1::hmap_f64_a_entry_new_to_string_or_ins_3434", || { let mut p0: HashMap<String, f64> = HashMap::from([("a".to_string(), 3.5), ("b".to_string(), 1.0), ("c".to_string(), 2.25), ("d".to_string(), 1.0)]); let r = format!("{:?}", { hmap_f64_a_entry_new_to_string_or_ins_3434(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::hmap_opt_a_entry_b_to_string_or_inser_in_3442", || { let mut p0: Holder<HashMap<String, Option<String>>> = Holder { id: 7, x: HashMap::from([("a".to_string(), Some("c".to_string())), ("b".to_string(), None), ("c".to_string(), Some("b".to_string())), ("d".to_string(), None)]), name: "h".to_string() }; let r = format!("{:?}", { hmap_opt_a_entry_b_to_string_or_inser_in_3442(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::hmap_own_a_entry_new_to_string_or_ins_3450", || { let mut p0: HashMap<String, Own> = HashMap::from([("a".to_string(), Own::new(3, "c")), ("b".to_string(), Own::new(1, "a")), ("c".to_string(), Own::new(2, "b")), ("d".to_string(), Own::new(1, "a"))]); let r = format!("{:?}", { hmap_own_a_entry_new_to_string_or_ins_3450(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::hmap_f64_a_entry_b_to_string_or_inser_here_3458", || { let r = format!("{:?}", { hmap_f64_a_entry_b_to_string_or_inser_here_3458(1) }); r });
    t.one("c1::hmap_opt_a_entry_b_to_string_and_modi_in_3466", || { let mut p0: Holder<HashMap<String, Option<String>>> = Holder { id: 7, x: HashMap::from([("a".to_string(), Some("c".to_string())), ("b".to_string(), None), ("c".to_string(), Some("b".to_string())), ("d".to_string(), None)]), name: "h".to_string() }; let r = format!("{:?}", { hmap_opt_a_entry_b_to_string_and_modi_in_3466(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::hmap_own_for_x_in_a_values_mut_x_1_3474", || { let mut p0: HashMap<String, Own> = HashMap::from([("a".to_string(), Own::new(3, "c")), ("b".to_string(), Own::new(1, "a")), ("c".to_string(), Own::new(2, "b")), ("d".to_string(), Own::new(1, "a"))]); let r = format!("{:?}", { hmap_own_for_x_in_a_values_mut_x_1_3474(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::hmap_f64_for___x_in_a_iter_mut_x_1_here_3482", || { let r = format!("{:?}", { hmap_f64_for___x_in_a_iter_mut_x_1_here_3482(1) }); r });
    t.one("c1::hmap_boxed_a_extend_new_to_string_1_3490", || { let mut p0: HashMap<String, Box<Own>> = HashMap::from([("a".to_string(), Box::new(Own::new(3, "c"))), ("b".to_string(), Box::new(Own::new(1, "a"))), ("c".to_string(), Box::new(Own::new(2, "b"))), ("d".to_string(), Box::new(Own::new(1, "a")))]); let r = format!("{:?}", { hmap_boxed_a_extend_new_to_string_1_3490(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::hmap_own_a_remove_entry_b_is_some_in_3498", || { let mut p0: Holder<HashMap<String, Own>> = Holder { id: 7, x: HashMap::from([("a".to_string(), Own::new(3, "c")), ("b".to_string(), Own::new(1, "a")), ("c".to_string(), Own::new(2, "b")), ("d".to_string(), Own::new(1, "a"))]), name: "h".to_string() }; let r = format!("{:?}", { hmap_own_a_remove_entry_b_is_some_in_3498(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::hmap_pair_std_mem_take_mut_a_len_3506", || { let mut p0: HashMap<String, Pair> = HashMap::from([("a".to_string(), Pair(3, 1)), ("b".to_string(), Pair(1, 2)), ("c".to_string(), Pair(2, 2)), ("d".to_string(), Pair(1, 2))]); let r = format!("{:?}", { hmap_pair_std_mem_take_mut_a_len_3506(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::hmap_boxed_match_a_entry_new_to_string__here_3514", || { let r = format!("{:?}", { hmap_boxed_match_a_entry_new_to_string__here_3514(1) }); r });
    t.one("c1::hmap_own_if_a_contains_key_z_a_insert_in_3522", || { let mut p0: Holder<HashMap<String, Own>> = Holder { id: 7, x: HashMap::from([("a".to_string(), Own::new(3, "c")), ("b".to_string(), Own::new(1, "a")), ("c".to_string(), Own::new(2, "b")), ("d".to_string(), Own::new(1, "a"))]), name: "h".to_string() }; let r = format!("{:?}", { hmap_own_if_a_contains_key_z_a_insert_in_3522(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::hmap_u8_a_entry_b_to_string_or_inser_3530", || { let mut p0: HashMap<String, u8> = HashMap::from([("a".to_string(), 3), ("b".to_string(), 1), ("c".to_string(), 2), ("d".to_string(), 1)]); let r = format!("{:?}", { hmap_u8_a_entry_b_to_string_or_inser_3530(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::hmap_i32_a_entry_new_to_string_or_def_here_3538", || { let r = format!("{:?}", { hmap_i32_a_entry_new_to_string_or_def_here_3538(1) }); r });
    t.one("c1::hmap_kind_a_into_iter_map___x_let_x_x__3546", || { let r = format!("{:?}", { hmap_kind_a_into_iter_map___x_let_x_x__3546(HashMap::from([("a".to_string(), Kind::Two(3)), ("b".to_string(), Kind::One), ("c".to_string(), Kind::Named { a: 2, b: "b".to_string() }), ("d".to_string(), Kind::One)])) }); r });
    t.one("c1::hmap_boxed_let_mut_n_0_for___x_in_a_let_here_3554", || { let r = format!("{:?}", { hmap_boxed_let_mut_n_0_for___x_in_a_let_here_3554(1) }); r });
    t.one("c1::bmap_f64_a_len_here_3562", || { let r = format!("{:?}", { bmap_f64_a_len_here_3562(1) }); r });
    t.one("c1::bmap_boxed_a_is_empty_3570", || { let mut p0: BTreeMap<i32, Box<Own>> = BTreeMap::from([(4, Box::new(Own::new(3, "c"))), (1, Box::new(Own::new(1, "a"))), (3, Box::new(Own::new(2, "b"))), (2, Box::new(Own::new(1, "a")))]); let r = format!("{:?}", { bmap_boxed_a_is_empty_3570(&p0) }); r });
    t.one("c1::bmap_text_a_get_1_3578", || { let mut p0: BTreeMap<i32, &'static str> = BTreeMap::from([(4, "cc"), (1, "a"), (3, "bé"), (2, "a")]); let r = format!("{:?}", { bmap_text_a_get_1_3578(&p0) }); r });
    t.one("c1::bmap_pair_a_get_9_is_none_in_3586", || { let mut p0: Holder<BTreeMap<i32, Pair>> = Holder { id: 7, x: BTreeMap::from([(4, Pair(3, 1)), (1, Pair(1, 2)), (3, Pair(2, 2)), (2, Pair(1, 2))]), name: "h".to_string() }; let r = format!("{:?}", { bmap_pair_a_get_9_is_none_in_3586(&p0) }); r });
    t.one("c1::bmap_i32_a_1_3594", || { let mut p0: BTreeMap<i32, i32> = BTreeMap::from([(4, 3), (1, 1), (3, 2), (2, 1)]); let r = format!("{:?}", { bmap_i32_a_1_3594(&p0) }); r });
    t.one("c1::bmap_kind_a_get_1_map_x_k_unwrap_or_0_in_3602", || { let mut p0: Holder<BTreeMap<i32, Kind>> = Holder { id: 7, x: BTreeMap::from([(4, Kind::Two(3)), (1, Kind::One), (3, Kind::Named { a: 2, b: "b".to_string() }), (2, Kind::One)]), name: "h".to_string() }; let r = format!("{:?}", { bmap_kind_a_get_1_map_x_k_unwrap_or_0_in_3602(&p0) }); r });
    t.one("c1::bmap_opt_a_values_map_x_k_sum_i64_3610", || { let mut p0: BTreeMap<i32, Option<String>> = BTreeMap::from([(4, Some("c".to_string())), (1, None), (3, Some("b".to_string())), (2, None)]); let r = format!("{:?}", { bmap_opt_a_values_map_x_k_sum_i64_3610(&p0) }); r });
    t.one("c1::bmap_string_a_keys_count_here_3618", || { let r = format!("{:?}", { bmap_string_a_keys_count_here_3618(1) }); r });
    t.one("c1::bmap_kind_a_iter_map___x_k_max_in_3626", || { let mut p0: Holder<BTreeMap<i32, Kind>> = Holder { id: 7, x: BTreeMap::from([(4, Kind::Two(3)), (1, Kind::One), (3, Kind::Named { a: 2, b: "b".to_string() }), (2, Kind::One)]), name: "h".to_string() }; let r = format!("{:?}", { bmap_kind_a_iter_map___x_k_max_in_3626(&p0) }); r });
    t.one("c1::bmap_opt_a_values_any_x_p_3634", || { let mut p0: BTreeMap<i32, Option<String>> = BTreeMap::from([(4, Some("c".to_string())), (1, None), (3, Some("b".to_string())), (2, None)]); let r = format!("{:?}", { bmap_opt_a_values_any_x_p_3634(&p0) }); r });
    t.one("c1::bmap_string_a_get_key_value_1_is_some_here_3642", || { let r = format!("{:?}", { bmap_string_a_get_key_value_1_is_some_here_3642(1) }); r });
    t.one("c1::bmap_f64_a_iter_max_by_key___x_let_x__3650", || { let mut p0: BTreeMap<i32, f64> = BTreeMap::from([(4, 3.5), (1, 1.0), (3, 2.25), (2, 1.0)]); let r = format!("{:?}", { bmap_f64_a_iter_max_by_key___x_let_x__3650(&p0) }); r });
    t.one("c1::bmap_opt_let_mut_l_vec___a_keys_clone_in_3658", || { let mut p0: Holder<BTreeMap<i32, Option<String>>> = Holder { id: 7, x: BTreeMap::from([(4, Some("c".to_string())), (1, None), (3, Some("b".to_string())), (2, None)]), name: "h".to_string() }; let r = format!("{:?}", { bmap_opt_let_mut_l_vec___a_keys_clone_in_3658(&p0) }); r });
    t.one("c1::bmap_own_let_mut_l_vec___a_iter_colle_3666", || { let mut p0: BTreeMap<i32, Own> = BTreeMap::from([(4, Own::new(3, "c")), (1, Own::new(1, "a")), (3, Own::new(2, "b")), (2, Own::new(1, "a"))]); let r = format!("{:?}", { bmap_own_let_mut_l_vec___a_iter_colle_3666(&p0) }); r });
    t.one("c1::bmap_f64_let_mut_n_0_for___x_in_a_n_k_here_3674", || { let r = format!("{:?}", { bmap_f64_let_mut_n_0_for___x_in_a_n_k_here_3674(1) }); r });
    t.one("c1::bmap_opt_let_mut_n_0_for_x_in_a_value_in_3682", || { let mut p0: Holder<BTreeMap<i32, Option<String>>> = Holder { id: 7, x: BTreeMap::from([(4, Some("c".to_string())), (1, None), (3, Some("b".to_string())), (2, None)]), name: "h".to_string() }; let r = format!("{:?}", { bmap_opt_let_mut_n_0_for_x_in_a_value_in_3682(&p0) }); r });
    t.one("c1::bmap_pair_a_clone_3690", || { let mut p0: BTreeMap<i32, Pair> = BTreeMap::from([(4, Pair(3, 1)), (1, Pair(1, 2)), (3, Pair(2, 2)), (2, Pair(1, 2))]); let r = format!("{:?}", { bmap_pair_a_clone_3690(&p0) }); r });
    t.one("c1::bmap_tup_a_get_1_cloned_here_3698", || { let r = format!("{:?}", { bmap_tup_a_get_1_cloned_here_3698(1) }); r });
    t.one("c1::bmap_rc_a_values_cloned_collect_vec__3706", || { let mut p0: BTreeMap<i32, Rc<Own>> = BTreeMap::from([(4, Rc::new(Own::new(3, "c"))), (1, Rc::new(Own::new(1, "a"))), (3, Rc::new(Own::new(2, "b"))), (2, Rc::new(Own::new(1, "a")))]); let r = format!("{:?}", { bmap_rc_a_values_cloned_collect_vec__3706(&p0) }); r });
    t.one("c1::bmap_arr_a_get_1_some_1_in_3714", || { let mut p0: Holder<BTreeMap<i32, [u8; 2]>> = Holder { id: 7, x: BTreeMap::from([(4, [3, 1]), (1, [1, 0]), (3, [2, 9]), (2, [1, 0])]), name: "h".to_string() }; let r = format!("{:?}", { bmap_arr_a_get_1_some_1_in_3714(&p0) }); r });
    t.one("c1::bmap_bool_a_a_clone_3722", || { let mut p0: BTreeMap<i32, bool> = BTreeMap::from([(4, true), (1, false), (3, true), (2, false)]); let r = format!("{:?}", { bmap_bool_a_a_clone_3722(&p0) }); r });
    t.one("c1::bmap_usize_a_values_filter_x_x_1_count_here_3730", || { let r = format!("{:?}", { bmap_usize_a_values_filter_x_x_1_count_here_3730(1) }); r });
    t.one("c1::bmap_f64_a_insert_1_2_3739", || { let mut p0: BTreeMap<i32, f64> = BTreeMap::from([(4, 3.5), (1, 1.0), (3, 2.25), (2, 1.0)]); let r = format!("{:?}", { bmap_f64_a_insert_1_2_3739(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bmap_opt_a_remove_1_here_3747", || { let r = format!("{:?}", { bmap_opt_a_remove_1_here_3747(1) }); r });
    t.one("c1::bmap_own_a_remove_9_is_none_3755", || { let mut p0: BTreeMap<i32, Own> = BTreeMap::from([(4, Own::new(3, "c")), (1, Own::new(1, "a")), (3, Own::new(2, "b")), (2, Own::new(1, "a"))]); let r = format!("{:?}", { bmap_own_a_remove_9_is_none_3755(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bmap_f64_a_clear_in_3763", || { let mut p0: Holder<BTreeMap<i32, f64>> = Holder { id: 7, x: BTreeMap::from([(4, 3.5), (1, 1.0), (3, 2.25), (2, 1.0)]), name: "h".to_string() }; let r = format!("{:?}", { bmap_f64_a_clear_in_3763(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bmap_boxed_a_retain___x_let_x_x_p_3771", || { let mut p0: BTreeMap<i32, Box<Own>> = BTreeMap::from([(4, Box::new(Own::new(3, "c"))), (1, Box::new(Own::new(1, "a"))), (3, Box::new(Own::new(2, "b"))), (2, Box::new(Own::new(1, "a")))]); let r = format!("{:?}", { bmap_boxed_a_retain___x_let_x_x_p_3771(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bmap_own_a_entry_7_or_insert_1_here_3779", || { let r = format!("{:?}", { bmap_own_a_entry_7_or_insert_1_here_3779(1) }); r });
    t.one("c1::bmap_pair_a_entry_7_or_insert_with_1_3788", || { let mut p0: BTreeMap<i32, Pair> = BTreeMap::from([(4, Pair(3, 1)), (1, Pair(1, 2)), (3, Pair(2, 2)), (2, Pair(1, 2))]); let r = format!("{:?}", { bmap_pair_a_entry_7_or_insert_with_1_3788(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bmap_boxed_a_entry_1_or_insert_1_0_here_3796", || { let r = format!("{:?}", { bmap_boxed_a_entry_1_or_insert_1_0_here_3796(1) }); r });
    t.one("c1::bmap_text_a_entry_1_and_modify_x_x_0_o_3804", || { let mut p0: BTreeMap<i32, &'static str> = BTreeMap::from([(4, "cc"), (1, "a"), (3, "bé"), (2, "a")]); let r = format!("{:?}", { bmap_text_a_entry_1_and_modify_x_x_0_o_3804(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bmap_pair_if_let_some_x_a_get_mut_1_x__in_3812", || { let mut p0: Holder<BTreeMap<i32, Pair>> = Holder { id: 7, x: BTreeMap::from([(4, Pair(3, 1)), (1, Pair(1, 2)), (3, Pair(2, 2)), (2, Pair(1, 2))]), name: "h".to_string() }; let r = format!("{:?}", { bmap_pair_if_let_some_x_a_get_mut_1_x__in_3812(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bmap_i32_for_x_in_a_values_mut_x_1_3820", || { let mut p0: BTreeMap<i32, i32> = BTreeMap::from([(4, 3), (1, 1), (3, 2), (2, 1)]); let r = format!("{:?}", { bmap_i32_for_x_in_a_values_mut_x_1_3820(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bmap_text_for___x_in_a_iter_mut_x_1_here_3828", || { let r = format!("{:?}", { bmap_text_for___x_in_a_iter_mut_x_1_here_3828(1) }); r });
    t.one("c1::bmap_pair_a_extend_7_1_in_3836", || { let mut p0: Holder<BTreeMap<i32, Pair>> = Holder { id: 7, x: BTreeMap::from([(4, Pair(3, 1)), (1, Pair(1, 2)), (3, Pair(2, 2)), (2, Pair(1, 2))]), name: "h".to_string() }; let r = format!("{:?}", { bmap_pair_a_extend_7_1_in_3836(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bmap_i32_std_mem_take_mut_a_len_3844", || { let mut p0: BTreeMap<i32, i32> = BTreeMap::from([(4, 3), (1, 1), (3, 2), (2, 1)]); let r = format!("{:?}", { bmap_i32_std_mem_take_mut_a_len_3844(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bmap_text_match_a_entry_7_btree_map_en_here_3852", || { let r = format!("{:?}", { bmap_text_match_a_entry_7_btree_map_en_here_3852(1) }); r });
    t.one("c1::bmap_tup_if_a_contains_key_9_a_insert_3860", || { let mut p0: BTreeMap<i32, (i32, String)> = BTreeMap::from([(4, (3, "c".to_string())), (1, (1, "a".to_string())), (3, (2, "b".to_string())), (2, (1, "a".to_string()))]); let r = format!("{:?}", { bmap_tup_if_a_contains_key_9_a_insert_3860(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bmap_usize_a_entry_7_or_default_in_3868", || { let mut p0: Holder<BTreeMap<i32, usize>> = Holder { id: 7, x: BTreeMap::from([(4, 3), (1, 1), (3, 2), (2, 1)]), name: "h".to_string() }; let r = format!("{:?}", { bmap_usize_a_entry_7_or_default_in_3868(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bmap_usize_a_entry_1_or_insert_1_2_3876", || { let mut p0: BTreeMap<i32, usize> = BTreeMap::from([(4, 3), (1, 1), (3, 2), (2, 1)]); let r = format!("{:?}", { bmap_usize_a_entry_1_or_insert_1_2_3876(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bmap_u8_a_entry_7_or_default_2_here_3884", || { let r = format!("{:?}", { bmap_u8_a_entry_7_or_default_2_here_3884(1) }); r });
    t.one("c1::bmap_text_a_into_keys_count_3892", || { let r = format!("{:?}", { bmap_text_a_into_keys_count_3892(BTreeMap::from([(4, "cc"), (1, "a"), (3, "bé"), (2, "a")])) }); r });
    t.one("c1::bmap_opt_a_into_iter_filter___x_p_col_3900", || { let r = format!("{:?}", { bmap_opt_a_into_iter_filter___x_p_col_3900(BTreeMap::from([(4, Some("c".to_string())), (1, None), (3, Some("b".to_string())), (2, None)])) }); r });
    t.one("c1::bmap_text_a_first_key_value_map_k_x_k__3908", || { let mut p0: BTreeMap<i32, &'static str> = BTreeMap::from([(4, "cc"), (1, "a"), (3, "bé"), (2, "a")]); let r = format!("{:?}", { bmap_text_a_first_key_value_map_k_x_k__3908(&p0) }); r });
    t.one("c1::bmap_pair_a_last_key_value_map_k___k_here_3916", || { let r = format!("{:?}", { bmap_pair_a_last_key_value_map_k___k_here_3916(1) }); r });
    t.one("c1::bmap_boxed_a_range_2_map___x_k_collect__in_3924", || { let mut p0: Holder<BTreeMap<i32, Box<Own>>> = Holder { id: 7, x: BTreeMap::from([(4, Box::new(Own::new(3, "c"))), (1, Box::new(Own::new(1, "a"))), (3, Box::new(Own::new(2, "b"))), (2, Box::new(Own::new(1, "a")))]), name: "h".to_string() }; let r = format!("{:?}", { bmap_boxed_a_range_2_map___x_k_collect__in_3924(&p0) }); r });
    t.one("c1::bmap_text_a_iter_map_k_x_k_as_i64_k_co_3932", || { let mut p0: BTreeMap<i32, &'static str> = BTreeMap::from([(4, "cc"), (1, "a"), (3, "bé"), (2, "a")]); let r = format!("{:?}", { bmap_text_a_iter_map_k_x_k_as_i64_k_co_3932(&p0) }); r });
    t.one("c1::bmap_pair_a_iter_rev_next_map_k___k_here_3940", || { let r = format!("{:?}", { bmap_pair_a_iter_rev_next_map_k___k_here_3940(1) }); r });
    t.one("c1::bmap_i32_a_keys_copied_collect_vec_3948", || { let mut p0: BTreeMap<i32, i32> = BTreeMap::from([(4, 3), (1, 1), (3, 2), (2, 1)]); let r = format!("{:?}", { bmap_i32_a_keys_copied_collect_vec_3948(&p0) }); r });
    t.one("c1::bmap_kind_a_values_collect_vec_3956", || { let mut p0: BTreeMap<i32, Kind> = BTreeMap::from([(4, Kind::Two(3)), (1, Kind::One), (3, Kind::Named { a: 2, b: "b".to_string() }), (2, Kind::One)]); let r = format!("{:?}", { bmap_kind_a_values_collect_vec_3956(&p0) }); r });
    t.one("c1::bmap_tup_a_pop_first_in_3964", || { let mut p0: Holder<BTreeMap<i32, (i32, String)>> = Holder { id: 7, x: BTreeMap::from([(4, (3, "c".to_string())), (1, (1, "a".to_string())), (3, (2, "b".to_string())), (2, (1, "a".to_string()))]), name: "h".to_string() }; let r = format!("{:?}", { bmap_tup_a_pop_first_in_3964(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bmap_string_a_split_off_3_3972", || { let mut p0: BTreeMap<i32, String> = BTreeMap::from([(4, "cc".to_string()), (1, "a".to_string()), (3, "bé".to_string()), (2, "a".to_string())]); let r = format!("{:?}", { bmap_string_a_split_off_3_3972(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bmap_f64_a_first_entry_map_e_e_key_3980", || { let mut p0: BTreeMap<i32, f64> = BTreeMap::from([(4, 3.5), (1, 1.0), (3, 2.25), (2, 1.0)]); let r = format!("{:?}", { bmap_f64_a_first_entry_map_e_e_key_3980(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bmap_opt_a_append_mut_btreemap_from_9_in_3988", || { let mut p0: Holder<BTreeMap<i32, Option<String>>> = Holder { id: 7, x: BTreeMap::from([(4, Some("c".to_string())), (1, None), (3, Some("b".to_string())), (2, None)]), name: "h".to_string() }; let r = format!("{:?}", { bmap_opt_a_append_mut_btreemap_from_9_in_3988(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bmap_own_a_into_iter_collect_vec_here_3996", || { let r = format!("{:?}", { bmap_own_a_into_iter_collect_vec_here_3996(1) }); r });
    t.one("c1::bmap_tup_a_into_values_collect_vec_here_4004", || { let r = format!("{:?}", { bmap_tup_a_into_values_collect_vec_here_4004(1) }); r });
    t.one("c1::kmap_i32_a_get_2_4012", || { let mut p0: HashMap<i32, i32> = HashMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]); let r = format!("{:?}", { kmap_i32_a_get_2_4012(&p0) }); r });
    t.one("c1::kmap_bool_a_get_2_in_4020", || { let mut p0: Holder<HashMap<bool, i32>> = Holder { id: 7, x: HashMap::from([(true, 0), (false, 1), (true, 2), (false, 3)]), name: "h".to_string() }; let r = format!("{:?}", { kmap_bool_a_get_2_in_4020(&p0) }); r });
    t.one("c1::kmap_own_a_get_2_in_4028", || { let mut p0: Holder<HashMap<Own, i32>> = Holder { id: 7, x: HashMap::from([(Own::new(3, "c"), 0), (Own::new(1, "a"), 1), (Own::new(2, "b"), 2), (Own::new(1, "a"), 3)]), name: "h".to_string() }; let r = format!("{:?}", { kmap_own_a_get_2_in_4028(&p0) }); r });
    t.one("c1::kmap_tup_a_contains_key_1_4036", || { let mut p0: HashMap<(i32, String), i32> = HashMap::from([((3, "c".to_string()), 0), ((1, "a".to_string()), 1), ((2, "b".to_string()), 2), ((1, "a".to_string()), 3)]); let r = format!("{:?}", { kmap_tup_a_contains_key_1_4036(&p0) }); r });
    t.one("c1::kmap_list_a_contains_key_1_in_4044", || { let mut p0: Holder<HashMap<Vec<i32>, i32>> = Holder { id: 7, x: HashMap::from([(vec![3, 1], 0), (vec![1], 1), (vec![2, 2, 2], 2), (vec![1], 3)]), name: "h".to_string() }; let r = format!("{:?}", { kmap_list_a_contains_key_1_in_4044(&p0) }); r });
    t.one("c1::kmap_arr_a_contains_key_1_here_4052", || { let r = format!("{:?}", { kmap_arr_a_contains_key_1_here_4052(1) }); r });
    t.one("c1::kmap_u8_a_0_in_4060", || { let mut p0: Holder<HashMap<u8, i32>> = Holder { id: 7, x: HashMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]), name: "h".to_string() }; let r = format!("{:?}", { kmap_u8_a_0_in_4060(&p0) }); r });
    t.one("c1::kmap_bool_a_0_here_4068", || { let r = format!("{:?}", { kmap_bool_a_0_here_4068(1) }); r });
    t.one("c1::kmap_text_a_0_4076", || { let mut p0: HashMap<&'static str, i32> = HashMap::from([("cc", 0), ("a", 1), ("bé", 2), ("a", 3)]); let r = format!("{:?}", { kmap_text_a_0_4076(&p0) }); r });
    t.one("c1::kmap_kind_a_iter_map_x_n_k_n_as_i64_su_here_4084", || { let r = format!("{:?}", { kmap_kind_a_iter_map_x_n_k_n_as_i64_su_here_4084(1) }); r });
    t.one("c1::kmap_opt_a_iter_map_x_n_k_n_as_i64_su_4092", || { let mut p0: HashMap<Option<String>, i32> = HashMap::from([(Some("c".to_string()), 0), (None, 1), (Some("b".to_string()), 2), (None, 3)]); let r = format!("{:?}", { kmap_opt_a_iter_map_x_n_k_n_as_i64_su_4092(&p0) }); r });
    t.one("c1::kmap_boxed_a_iter_map_x_n_k_n_as_i64_su_in_4100", || { let mut p0: Holder<HashMap<Box<Own>, i32>> = Holder { id: 7, x: HashMap::from([(Box::new(Own::new(3, "c")), 0), (Box::new(Own::new(1, "a")), 1), (Box::new(Own::new(2, "b")), 2), (Box::new(Own::new(1, "a")), 3)]), name: "h".to_string() }; let r = format!("{:?}", { kmap_boxed_a_iter_map_x_n_k_n_as_i64_su_in_4100(&p0) }); r });
    t.one("c1::kmap_i32_a_keys_filter_x_let_x_x_p_co_4108", || { let mut p0: HashMap<i32, i32> = HashMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]); let r = format!("{:?}", { kmap_i32_a_keys_filter_x_let_x_x_p_co_4108(&p0) }); r });
    t.one("c1::kmap_usize_a_keys_filter_x_let_x_x_p_co_in_4116", || { let mut p0: Holder<HashMap<usize, i32>> = Holder { id: 7, x: HashMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]), name: "h".to_string() }; let r = format!("{:?}", { kmap_usize_a_keys_filter_x_let_x_x_p_co_in_4116(&p0) }); r });
    t.one("c1::kmap_char_a_keys_filter_x_let_x_x_p_co_here_4124", || { let r = format!("{:?}", { kmap_char_a_keys_filter_x_let_x_x_p_co_here_4124(1) }); r });
    t.one("c1::kmap_own_a_values_sum_i32_in_4132", || { let mut p0: Holder<HashMap<Own, i32>> = Holder { id: 7, x: HashMap::from([(Own::new(3, "c"), 0), (Own::new(1, "a"), 1), (Own::new(2, "b"), 2), (Own::new(1, "a"), 3)]), name: "h".to_string() }; let r = format!("{:?}", { kmap_own_a_values_sum_i32_in_4132(&p0) }); r });
    t.one("c1::kmap_odd_a_values_sum_i32_here_4140", || { let r = format!("{:?}", { kmap_odd_a_values_sum_i32_here_4140(1) }); r });
    t.one("c1::kmap_list_a_values_sum_i32_4148", || { let mut p0: HashMap<Vec<i32>, i32> = HashMap::from([(vec![3, 1], 0), (vec![1], 1), (vec![2, 2, 2], 2), (vec![1], 3)]); let r = format!("{:?}", { kmap_list_a_values_sum_i32_4148(&p0) }); r });
    t.one("c1::kmap_u8_a_keys_any_x_x_2_4156", || { let mut p0: HashMap<u8, i32> = HashMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]); let r = format!("{:?}", { kmap_u8_a_keys_any_x_x_2_4156(&p0) }); r });
    t.one("c1::kmap_bool_a_keys_any_x_x_2_4164", || { let mut p0: HashMap<bool, i32> = HashMap::from([(true, 0), (false, 1), (true, 2), (false, 3)]); let r = format!("{:?}", { kmap_bool_a_keys_any_x_x_2_4164(&p0) }); r });
    t.one("c1::kmap_string_a_keys_any_x_x_2_in_4172", || { let mut p0: Holder<HashMap<String, i32>> = Holder { id: 7, x: HashMap::from([("cc".to_string(), 0), ("a".to_string(), 1), ("bé".to_string(), 2), ("a".to_string(), 3)]), name: "h".to_string() }; let r = format!("{:?}", { kmap_string_a_keys_any_x_x_2_in_4172(&p0) }); r });
    t.one("c1::kmap_rc_a_len_here_4180", || { let r = format!("{:?}", { kmap_rc_a_len_here_4180(1) }); r });
    t.one("c1::kmap_i32_a_len_in_4188", || { let mut p0: Holder<HashMap<i32, i32>> = Holder { id: 7, x: HashMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]), name: "h".to_string() }; let r = format!("{:?}", { kmap_i32_a_len_in_4188(&p0) }); r });
    t.one("c1::kmap_u64_a_len_here_4196", || { let r = format!("{:?}", { kmap_u64_a_len_here_4196(1) }); r });
    t.one("c1::kmap_string_a_insert_2_9_4204", || { let mut p0: HashMap<String, i32> = HashMap::from([("cc".to_string(), 0), ("a".to_string(), 1), ("bé".to_string(), 2), ("a".to_string(), 3)]); let r = format!("{:?}", { kmap_string_a_insert_2_9_4204(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kmap_pair_a_insert_2_9_here_4212", || { let r = format!("{:?}", { kmap_pair_a_insert_2_9_here_4212(1) }); r });
    t.one("c1::kmap_tup_a_insert_2_9_here_4221", || { let r = format!("{:?}", { kmap_tup_a_insert_2_9_here_4221(1) }); r });
    t.one("c1::kmap_boxed_a_remove_2_4229", || { let mut p0: HashMap<Box<Own>, i32> = HashMap::from([(Box::new(Own::new(3, "c")), 0), (Box::new(Own::new(1, "a")), 1), (Box::new(Own::new(2, "b")), 2), (Box::new(Own::new(1, "a")), 3)]); let r = format!("{:?}", { kmap_boxed_a_remove_2_4229(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kmap_dur_a_remove_2_here_4237", || { let r = format!("{:?}", { kmap_dur_a_remove_2_here_4237(1) }); r });
    t.one("c1::kmap_usize_a_remove_2_4245", || { let mut p0: HashMap<usize, i32> = HashMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]); let r = format!("{:?}", { kmap_usize_a_remove_2_4245(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kmap_bool_a_remove_2_in_4253", || { let mut p0: Holder<HashMap<bool, i32>> = Holder { id: 7, x: HashMap::from([(true, 0), (false, 1), (true, 2), (false, 3)]), name: "h".to_string() }; let r = format!("{:?}", { kmap_bool_a_remove_2_in_4253(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kmap_own_a_entry_2_or_insert_0_5_4261", || { let mut p0: HashMap<Own, i32> = HashMap::from([(Own::new(3, "c"), 0), (Own::new(1, "a"), 1), (Own::new(2, "b"), 2), (Own::new(1, "a"), 3)]); let r = format!("{:?}", { kmap_own_a_entry_2_or_insert_0_5_4261(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kmap_odd_a_entry_2_or_insert_0_5_4270", || { let mut p0: HashMap<Odd, i32> = HashMap::from([(Odd(3), 0), (Odd(-1), 1), (Odd(2), 2), (Odd(1), 3)]); let r = format!("{:?}", { kmap_odd_a_entry_2_or_insert_0_5_4270(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kmap_opt_a_entry_2_or_insert_0_5_in_4278", || { let mut p0: Holder<HashMap<Option<String>, i32>> = Holder { id: 7, x: HashMap::from([(Some("c".to_string()), 0), (None, 1), (Some("b".to_string()), 2), (None, 3)]), name: "h".to_string() }; let r = format!("{:?}", { kmap_opt_a_entry_2_or_insert_0_5_in_4278(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kmap_arr_a_entry_0_or_default_5_4286", || { let mut p0: HashMap<[u8; 2], i32> = HashMap::from([([3, 1], 0), ([1, 0], 1), ([2, 9], 2), ([1, 0], 3)]); let r = format!("{:?}", { kmap_arr_a_entry_0_or_default_5_4286(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kmap_i32_a_entry_0_or_default_5_in_4294", || { let mut p0: Holder<HashMap<i32, i32>> = Holder { id: 7, x: HashMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]), name: "h".to_string() }; let r = format!("{:?}", { kmap_i32_a_entry_0_or_default_5_in_4294(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kmap_u64_a_entry_0_or_default_5_here_4302", || { let r = format!("{:?}", { kmap_u64_a_entry_0_or_default_5_here_4302(1) }); r });
    t.one("c1::kmap_string_a_retain_x_n_p_n_0_in_4310", || { let mut p0: Holder<HashMap<String, i32>> = Holder { id: 7, x: HashMap::from([("cc".to_string(), 0), ("a".to_string(), 1), ("bé".to_string(), 2), ("a".to_string(), 3)]), name: "h".to_string() }; let r = format!("{:?}", { kmap_string_a_retain_x_n_p_n_0_in_4310(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kmap_pair_a_retain_x_n_p_n_0_here_4318", || { let r = format!("{:?}", { kmap_pair_a_retain_x_n_p_n_0_here_4318(1) }); r });
    t.one("c1::kmap_tup_a_retain_x_n_p_n_0_4326", || { let mut p0: HashMap<(i32, String), i32> = HashMap::from([((3, "c".to_string()), 0), ((1, "a".to_string()), 1), ((2, "b".to_string()), 2), ((1, "a".to_string()), 3)]); let r = format!("{:?}", { kmap_tup_a_retain_x_n_p_n_0_4326(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kmap_boxed_if_let_some_n_a_get_mut_0_n__here_4334", || { let r = format!("{:?}", { kmap_boxed_if_let_some_n_a_get_mut_0_n__here_4334(1) }); r });
    t.one("c1::kmap_dur_if_let_some_n_a_get_mut_0_n__4342", || { let mut p0: HashMap<Duration, i32> = HashMap::from([(Duration::from_millis(3), 0), (Duration::from_millis(1), 1), (Duration::from_millis(2), 2), (Duration::from_millis(1), 3)]); let r = format!("{:?}", { kmap_dur_if_let_some_n_a_get_mut_0_n__4342(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kmap_u8_if_let_some_n_a_get_mut_0_n__in_4350", || { let mut p0: Holder<HashMap<u8, i32>> = Holder { id: 7, x: HashMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]), name: "h".to_string() }; let r = format!("{:?}", { kmap_u8_if_let_some_n_a_get_mut_0_n__in_4350(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kmap_char_a_into_iter_map_x_n_let_x_x__here_4358", || { let r = format!("{:?}", { kmap_char_a_into_iter_map_x_n_let_x_x__here_4358(1) }); r });
    t.one("c1::kmap_pair_a_into_keys_count_here_4366", || { let r = format!("{:?}", { kmap_pair_a_into_keys_count_here_4366(1) }); r });
    t.one("c1::kmap_list_a_into_keys_count_4374", || { let r = format!("{:?}", { kmap_list_a_into_keys_count_4374(HashMap::from([(vec![3, 1], 0), (vec![1], 1), (vec![2, 2, 2], 2), (vec![1], 3)])) }); r });
    t.one("c1::kbmap_u64_a_get_2_in_4382", || { let mut p0: Holder<BTreeMap<u64, i32>> = Holder { id: 7, x: BTreeMap::from([(3, 0), (18446744073709551615, 1), (2, 2), (1, 3)]), name: "h".to_string() }; let r = format!("{:?}", { kbmap_u64_a_get_2_in_4382(&p0) }); r });
    t.one("c1::kbmap_text_a_get_2_in_4390", || { let mut p0: Holder<BTreeMap<&'static str, i32>> = Holder { id: 7, x: BTreeMap::from([("cc", 0), ("a", 1), ("bé", 2), ("a", 3)]), name: "h".to_string() }; let r = format!("{:?}", { kbmap_text_a_get_2_in_4390(&p0) }); r });
    t.one("c1::kbmap_odd_a_contains_key_1_here_4398", || { let r = format!("{:?}", { kbmap_odd_a_contains_key_1_here_4398(1) }); r });
    t.one("c1::kbmap_list_a_contains_key_1_4406", || { let mut p0: BTreeMap<Vec<i32>, i32> = BTreeMap::from([(vec![3, 1], 0), (vec![1], 1), (vec![2, 2, 2], 2), (vec![1], 3)]); let r = format!("{:?}", { kbmap_list_a_contains_key_1_4406(&p0) }); r });
    t.one("c1::kbmap_rc_a_contains_key_1_in_4414", || { let mut p0: Holder<BTreeMap<Rc<Own>, i32>> = Holder { id: 7, x: BTreeMap::from([(Rc::new(Own::new(3, "c")), 0), (Rc::new(Own::new(1, "a")), 1), (Rc::new(Own::new(2, "b")), 2), (Rc::new(Own::new(1, "a")), 3)]), name: "h".to_string() }; let r = format!("{:?}", { kbmap_rc_a_contains_key_1_in_4414(&p0) }); r });
    t.one("c1::kbmap_u8_a_0_4422", || { let mut p0: BTreeMap<u8, i32> = BTreeMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]); let r = format!("{:?}", { kbmap_u8_a_0_4422(&p0) }); r });
    t.one("c1::kbmap_u64_a_0_in_4430", || { let mut p0: Holder<BTreeMap<u64, i32>> = Holder { id: 7, x: BTreeMap::from([(3, 0), (18446744073709551615, 1), (2, 2), (1, 3)]), name: "h".to_string() }; let r = format!("{:?}", { kbmap_u64_a_0_in_4430(&p0) }); r });
    t.one("c1::kbmap_string_a_0_here_4438", || { let r = format!("{:?}", { kbmap_string_a_0_here_4438(1) }); r });
    t.one("c1::kbmap_pair_a_iter_map_x_n_k_n_as_i64_su_in_4446", || { let mut p0: Holder<BTreeMap<Pair, i32>> = Holder { id: 7, x: BTreeMap::from([(Pair(3, 1), 0), (Pair(1, 2), 1), (Pair(2, 2), 2), (Pair(1, 2), 3)]), name: "h".to_string() }; let r = format!("{:?}", { kbmap_pair_a_iter_map_x_n_k_n_as_i64_su_in_4446(&p0) }); r });
    t.one("c1::kbmap_tup_a_iter_map_x_n_k_n_as_i64_su_here_4454", || { let r = format!("{:?}", { kbmap_tup_a_iter_map_x_n_k_n_as_i64_su_here_4454(1) }); r });
    t.one("c1::kbmap_boxed_a_iter_map_x_n_k_n_as_i64_su_4462", || { let mut p0: BTreeMap<Box<Own>, i32> = BTreeMap::from([(Box::new(Own::new(3, "c")), 0), (Box::new(Own::new(1, "a")), 1), (Box::new(Own::new(2, "b")), 2), (Box::new(Own::new(1, "a")), 3)]); let r = format!("{:?}", { kbmap_boxed_a_iter_map_x_n_k_n_as_i64_su_4462(&p0) }); r });
    t.one("c1::kbmap_dur_a_keys_filter_x_let_x_x_p_co_4470", || { let mut p0: BTreeMap<Duration, i32> = BTreeMap::from([(Duration::from_millis(3), 0), (Duration::from_millis(1), 1), (Duration::from_millis(2), 2), (Duration::from_millis(1), 3)]); let r = format!("{:?}", { kbmap_dur_a_keys_filter_x_let_x_x_p_co_4470(&p0) }); r });
    t.one("c1::kbmap_usize_a_keys_filter_x_let_x_x_p_co_4478", || { let mut p0: BTreeMap<usize, i32> = BTreeMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]); let r = format!("{:?}", { kbmap_usize_a_keys_filter_x_let_x_x_p_co_4478(&p0) }); r });
    t.one("c1::kbmap_bool_a_keys_filter_x_let_x_x_p_co_in_4486", || { let mut p0: Holder<BTreeMap<bool, i32>> = Holder { id: 7, x: BTreeMap::from([(true, 0), (false, 1), (true, 2), (false, 3)]), name: "h".to_string() }; let r = format!("{:?}", { kbmap_bool_a_keys_filter_x_let_x_x_p_co_in_4486(&p0) }); r });
    t.one("c1::kbmap_text_a_values_sum_i32_here_4494", || { let r = format!("{:?}", { kbmap_text_a_values_sum_i32_here_4494(1) }); r });
    t.one("c1::kbmap_kind_a_values_sum_i32_in_4502", || { let mut p0: Holder<BTreeMap<Kind, i32>> = Holder { id: 7, x: BTreeMap::from([(Kind::Two(3), 0), (Kind::One, 1), (Kind::Named { a: 2, b: "b".to_string() }, 2), (Kind::One, 3)]), name: "h".to_string() }; let r = format!("{:?}", { kbmap_kind_a_values_sum_i32_in_4502(&p0) }); r });
    t.one("c1::kbmap_opt_a_values_sum_i32_here_4510", || { let r = format!("{:?}", { kbmap_opt_a_values_sum_i32_here_4510(1) }); r });
    t.one("c1::kbmap_i32_a_keys_any_x_x_2_4518", || { let mut p0: BTreeMap<i32, i32> = BTreeMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]); let r = format!("{:?}", { kbmap_i32_a_keys_any_x_x_2_4518(&p0) }); r });
    t.one("c1::kbmap_u64_a_keys_any_x_x_2_here_4526", || { let r = format!("{:?}", { kbmap_u64_a_keys_any_x_x_2_here_4526(1) }); r });
    t.one("c1::kbmap_string_a_keys_any_x_x_2_4534", || { let mut p0: BTreeMap<String, i32> = BTreeMap::from([("cc".to_string(), 0), ("a".to_string(), 1), ("bé".to_string(), 2), ("a".to_string(), 3)]); let r = format!("{:?}", { kbmap_string_a_keys_any_x_x_2_4534(&p0) }); r });
    t.one("c1::kbmap_own_a_keys_any_x_x_2_in_4542", || { let mut p0: Holder<BTreeMap<Own, i32>> = Holder { id: 7, x: BTreeMap::from([(Own::new(3, "c"), 0), (Own::new(1, "a"), 1), (Own::new(2, "b"), 2), (Own::new(1, "a"), 3)]), name: "h".to_string() }; let r = format!("{:?}", { kbmap_own_a_keys_any_x_x_2_in_4542(&p0) }); r });
    t.one("c1::kbmap_i32_a_len_4550", || { let mut p0: BTreeMap<i32, i32> = BTreeMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]); let r = format!("{:?}", { kbmap_i32_a_len_4550(&p0) }); r });
    t.one("c1::kbmap_usize_a_len_in_4558", || { let mut p0: Holder<BTreeMap<usize, i32>> = Holder { id: 7, x: BTreeMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]), name: "h".to_string() }; let r = format!("{:?}", { kbmap_usize_a_len_in_4558(&p0) }); r });
    t.one("c1::kbmap_char_a_len_here_4566", || { let r = format!("{:?}", { kbmap_char_a_len_here_4566(1) }); r });
    t.one("c1::kbmap_own_a_insert_2_9_in_4574", || { let mut p0: Holder<BTreeMap<Own, i32>> = Holder { id: 7, x: BTreeMap::from([(Own::new(3, "c"), 0), (Own::new(1, "a"), 1), (Own::new(2, "b"), 2), (Own::new(1, "a"), 3)]), name: "h".to_string() }; let r = format!("{:?}", { kbmap_own_a_insert_2_9_in_4574(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kbmap_odd_a_insert_2_9_in_4583", || { let mut p0: Holder<BTreeMap<Odd, i32>> = Holder { id: 7, x: BTreeMap::from([(Odd(3), 0), (Odd(-1), 1), (Odd(2), 2), (Odd(1), 3)]), name: "h".to_string() }; let r = format!("{:?}", { kbmap_odd_a_insert_2_9_in_4583(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kbmap_list_a_insert_2_9_here_4591", || { let r = format!("{:?}", { kbmap_list_a_insert_2_9_here_4591(1) }); r });
    t.one("c1::kbmap_arr_a_remove_2_in_4599", || { let mut p0: Holder<BTreeMap<[u8; 2], i32>> = Holder { id: 7, x: BTreeMap::from([([3, 1], 0), ([1, 0], 1), ([2, 9], 2), ([1, 0], 3)]), name: "h".to_string() }; let r = format!("{:?}", { kbmap_arr_a_remove_2_in_4599(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kbmap_u8_a_remove_2_here_4607", || { let r = format!("{:?}", { kbmap_u8_a_remove_2_here_4607(1) }); r });
    t.one("c1::kbmap_bool_a_remove_2_4615", || { let mut p0: BTreeMap<bool, i32> = BTreeMap::from([(true, 0), (false, 1), (true, 2), (false, 3)]); let r = format!("{:?}", { kbmap_bool_a_remove_2_4615(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kbmap_text_a_entry_2_or_insert_0_5_here_4623", || { let r = format!("{:?}", { kbmap_text_a_entry_2_or_insert_0_5_here_4623(1) }); r });
    t.one("c1::kbmap_kind_a_entry_2_or_insert_0_5_4631", || { let mut p0: BTreeMap<Kind, i32> = BTreeMap::from([(Kind::Two(3), 0), (Kind::One, 1), (Kind::Named { a: 2, b: "b".to_string() }, 2), (Kind::One, 3)]); let r = format!("{:?}", { kbmap_kind_a_entry_2_or_insert_0_5_4631(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kbmap_opt_a_entry_2_or_insert_0_5_4640", || { let mut p0: BTreeMap<Option<String>, i32> = BTreeMap::from([(Some("c".to_string()), 0), (None, 1), (Some("b".to_string()), 2), (None, 3)]); let r = format!("{:?}", { kbmap_opt_a_entry_2_or_insert_0_5_4640(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kbmap_rc_a_entry_0_or_default_5_here_4648", || { let r = format!("{:?}", { kbmap_rc_a_entry_0_or_default_5_here_4648(1) }); r });
    t.one("c1::kbmap_i32_a_entry_0_or_default_5_4656", || { let mut p0: BTreeMap<i32, i32> = BTreeMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]); let r = format!("{:?}", { kbmap_i32_a_entry_0_or_default_5_4656(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kbmap_usize_a_entry_0_or_default_5_in_4664", || { let mut p0: Holder<BTreeMap<usize, i32>> = Holder { id: 7, x: BTreeMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]), name: "h".to_string() }; let r = format!("{:?}", { kbmap_usize_a_entry_0_or_default_5_in_4664(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kbmap_string_a_retain_x_n_p_n_0_4672", || { let mut p0: BTreeMap<String, i32> = BTreeMap::from([("cc".to_string(), 0), ("a".to_string(), 1), ("bé".to_string(), 2), ("a".to_string(), 3)]); let r = format!("{:?}", { kbmap_string_a_retain_x_n_p_n_0_4672(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kbmap_own_a_retain_x_n_p_n_0_in_4680", || { let mut p0: Holder<BTreeMap<Own, i32>> = Holder { id: 7, x: BTreeMap::from([(Own::new(3, "c"), 0), (Own::new(1, "a"), 1), (Own::new(2, "b"), 2), (Own::new(1, "a"), 3)]), name: "h".to_string() }; let r = format!("{:?}", { kbmap_own_a_retain_x_n_p_n_0_in_4680(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kbmap_odd_a_retain_x_n_p_n_0_here_4688", || { let r = format!("{:?}", { kbmap_odd_a_retain_x_n_p_n_0_here_4688(1) }); r });
    t.one("c1::kbmap_list_if_let_some_n_a_get_mut_0_n__in_4696", || { let mut p0: Holder<BTreeMap<Vec<i32>, i32>> = Holder { id: 7, x: BTreeMap::from([(vec![3, 1], 0), (vec![1], 1), (vec![2, 2, 2], 2), (vec![1], 3)]), name: "h".to_string() }; let r = format!("{:?}", { kbmap_list_if_let_some_n_a_get_mut_0_n__in_4696(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kbmap_arr_if_let_some_n_a_get_mut_0_n__here_4704", || { let r = format!("{:?}", { kbmap_arr_if_let_some_n_a_get_mut_0_n__here_4704(1) }); r });
    t.one("c1::kbmap_u8_if_let_some_n_a_get_mut_0_n__4712", || { let mut p0: BTreeMap<u8, i32> = BTreeMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]); let r = format!("{:?}", { kbmap_u8_if_let_some_n_a_get_mut_0_n__4712(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kbmap_bool_a_into_iter_map_x_n_let_x_x__4720", || { let r = format!("{:?}", { kbmap_bool_a_into_iter_map_x_n_let_x_x__4720(BTreeMap::from([(true, 0), (false, 1), (true, 2), (false, 3)])) }); r });
    t.one("c1::kbmap_own_a_into_iter_map_x_n_let_x_x__here_4728", || { let r = format!("{:?}", { kbmap_own_a_into_iter_map_x_n_let_x_x__here_4728(1) }); r });
    t.one("c1::kbmap_opt_a_into_keys_count_4736", || { let r = format!("{:?}", { kbmap_opt_a_into_keys_count_4736(BTreeMap::from([(Some("c".to_string()), 0), (None, 1), (Some("b".to_string()), 2), (None, 3)])) }); r });
    t.one("c1::kbmap_dur_a_keys_next_in_4744", || { let mut p0: Holder<BTreeMap<Duration, i32>> = Holder { id: 7, x: BTreeMap::from([(Duration::from_millis(3), 0), (Duration::from_millis(1), 1), (Duration::from_millis(2), 2), (Duration::from_millis(1), 3)]), name: "h".to_string() }; let r = format!("{:?}", { kbmap_dur_a_keys_next_in_4744(&p0) }); r });
    t.one("c1::kbmap_u64_a_keys_next_in_4752", || { let mut p0: Holder<BTreeMap<u64, i32>> = Holder { id: 7, x: BTreeMap::from([(3, 0), (18446744073709551615, 1), (2, 2), (1, 3)]), name: "h".to_string() }; let r = format!("{:?}", { kbmap_u64_a_keys_next_in_4752(&p0) }); r });
    t.one("c1::kbmap_text_a_iter_map_x___k_collect_vec_in_4760", || { let mut p0: Holder<BTreeMap<&'static str, i32>> = Holder { id: 7, x: BTreeMap::from([("cc", 0), ("a", 1), ("bé", 2), ("a", 3)]), name: "h".to_string() }; let r = format!("{:?}", { kbmap_text_a_iter_map_x___k_collect_vec_in_4760(&p0) }); r });
    t.one("c1::kbmap_kind_a_iter_map_x___k_collect_vec_here_4768", || { let r = format!("{:?}", { kbmap_kind_a_iter_map_x___k_collect_vec_here_4768(1) }); r });
    t.one("c1::kbmap_opt_a_iter_map_x___k_collect_vec_4776", || { let mut p0: BTreeMap<Option<String>, i32> = BTreeMap::from([(Some("c".to_string()), 0), (None, 1), (Some("b".to_string()), 2), (None, 3)]); let r = format!("{:?}", { kbmap_opt_a_iter_map_x___k_collect_vec_4776(&p0) }); r });
    t.one("c1::kbmap_rc_a_last_key_value_map_x_x_1_4784", || { let mut p0: BTreeMap<Rc<Own>, i32> = BTreeMap::from([(Rc::new(Own::new(3, "c")), 0), (Rc::new(Own::new(1, "a")), 1), (Rc::new(Own::new(2, "b")), 2), (Rc::new(Own::new(1, "a")), 3)]); let r = format!("{:?}", { kbmap_rc_a_last_key_value_map_x_x_1_4784(&p0) }); r });
    t.one("c1::kbmap_i32_a_last_key_value_map_x_x_1_4792", || { let mut p0: BTreeMap<i32, i32> = BTreeMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]); let r = format!("{:?}", { kbmap_i32_a_last_key_value_map_x_x_1_4792(&p0) }); r });
    t.one("c1::kbmap_usize_a_last_key_value_map_x_x_1_in_4800", || { let mut p0: Holder<BTreeMap<usize, i32>> = Holder { id: 7, x: BTreeMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]), name: "h".to_string() }; let r = format!("{:?}", { kbmap_usize_a_last_key_value_map_x_x_1_in_4800(&p0) }); r });
    t.one("c1::kbmap_char_a_range_1_count_here_4808", || { let r = format!("{:?}", { kbmap_char_a_range_1_count_here_4808(1) }); r });
    t.one("c1::kbmap_own_a_range_1_count_in_4816", || { let mut p0: Holder<BTreeMap<Own, i32>> = Holder { id: 7, x: BTreeMap::from([(Own::new(3, "c"), 0), (Own::new(1, "a"), 1), (Own::new(2, "b"), 2), (Own::new(1, "a"), 3)]), name: "h".to_string() }; let r = format!("{:?}", { kbmap_own_a_range_1_count_in_4816(&p0) }); r });
    t.one("c1::kbmap_odd_a_range_1_count_here_4824", || { let r = format!("{:?}", { kbmap_odd_a_range_1_count_here_4824(1) }); r });
    t.one("c1::hset_boxed_a_contains_2_4832", || { let mut p0: HashSet<Box<Own>> = HashSet::from([Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]); let r = format!("{:?}", { hset_boxed_a_contains_2_4832(&p0) }); r });
    t.one("c1::hset_dur_a_contains_2_here_4840", || { let r = format!("{:?}", { hset_dur_a_contains_2_here_4840(1) }); r });
    t.one("c1::hset_usize_a_len_in_4848", || { let mut p0: Holder<HashSet<usize>> = Holder { id: 7, x: HashSet::from([3, 1, 2, 1]), name: "h".to_string() }; let r = format!("{:?}", { hset_usize_a_len_in_4848(&p0) }); r });
    t.one("c1::hset_char_a_len_here_4856", || { let r = format!("{:?}", { hset_char_a_len_here_4856(1) }); r });
    t.one("c1::hset_own_a_iter_map_x_k_sum_i64_in_4864", || { let mut p0: Holder<HashSet<Own>> = Holder { id: 7, x: HashSet::from([Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]), name: "h".to_string() }; let r = format!("{:?}", { hset_own_a_iter_map_x_k_sum_i64_in_4864(&p0) }); r });
    t.one("c1::hset_odd_a_iter_any_x_p_here_4872", || { let r = format!("{:?}", { hset_odd_a_iter_any_x_p_here_4872(1) }); r });
    t.one("c1::hset_list_a_iter_any_x_p_in_4880", || { let mut p0: Holder<HashSet<Vec<i32>>> = Holder { id: 7, x: HashSet::from([vec![3, 1], vec![1], vec![2, 2, 2], vec![1]]), name: "h".to_string() }; let r = format!("{:?}", { hset_list_a_iter_any_x_p_in_4880(&p0) }); r });
    t.one("c1::hset_dur_a_get_0_in_4888", || { let mut p0: Holder<HashSet<Duration>> = Holder { id: 7, x: HashSet::from([Duration::from_millis(3), Duration::from_millis(1), Duration::from_millis(2), Duration::from_millis(1)]), name: "h".to_string() }; let r = format!("{:?}", { hset_dur_a_get_0_in_4888(&p0) }); r });
    t.one("c1::hset_u64_a_is_subset_hashset_from_0_2_in_4896", || { let mut p0: Holder<HashSet<u64>> = Holder { id: 7, x: HashSet::from([3, 18446744073709551615, 2, 1]), name: "h".to_string() }; let r = format!("{:?}", { hset_u64_a_is_subset_hashset_from_0_2_in_4896(&p0) }); r });
    t.one("c1::hset_string_a_is_subset_hashset_from_0_2_here_4904", || { let r = format!("{:?}", { hset_string_a_is_subset_hashset_from_0_2_here_4904(1) }); r });
    t.one("c1::hset_pair_a_is_disjoint_hashset_from_0_in_4912", || { let mut p0: Holder<HashSet<Pair>> = Holder { id: 7, x: HashSet::from([Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]), name: "h".to_string() }; let r = format!("{:?}", { hset_pair_a_is_disjoint_hashset_from_0_in_4912(&p0) }); r });
    t.one("c1::hset_opt_a_intersection_hashset_from__4921", || { let mut p0: HashSet<Option<String>> = HashSet::from([Some("c".to_string()), None, Some("b".to_string()), None]); let r = format!("{:?}", { hset_opt_a_intersection_hashset_from__4921(&p0) }); r });
    t.one("c1::hset_rc_a_intersection_hashset_from__4929", || { let mut p0: HashSet<Rc<Own>> = HashSet::from([Rc::new(Own::new(3, "c")), Rc::new(Own::new(1, "a")), Rc::new(Own::new(2, "b")), Rc::new(Own::new(1, "a"))]); let r = format!("{:?}", { hset_rc_a_intersection_hashset_from__4929(&p0) }); r });
    t.one("c1::hset_i32_a_union_hashset_from_0_2_cou_here_4937", || { let r = format!("{:?}", { hset_i32_a_union_hashset_from_0_2_cou_here_4937(1) }); r });
    t.one("c1::hset_u64_a_difference_hashset_from_0__4945", || { let mut p0: HashSet<u64> = HashSet::from([3, 18446744073709551615, 2, 1]); let r = format!("{:?}", { hset_u64_a_difference_hashset_from_0__4945(&p0) }); r });
    t.one("c1::hset_string_a_difference_hashset_from_0__here_4953", || { let r = format!("{:?}", { hset_string_a_difference_hashset_from_0__here_4953(1) }); r });
    t.one("c1::hset_u8_a_intersection_hashset_from__in_4961", || { let mut p0: Holder<HashSet<u8>> = Holder { id: 7, x: HashSet::from([3, 1, 2, 1]), name: "h".to_string() }; let r = format!("{:?}", { hset_u8_a_intersection_hashset_from__in_4961(&p0) }); r });
    t.one("c1::hset_bool_a_intersection_hashset_from__here_4969", || { let r = format!("{:?}", { hset_bool_a_intersection_hashset_from__here_4969(1) }); r });
    t.one("c1::hset_own_a_hashset_from_0_2_4977", || { let mut p0: HashSet<Own> = HashSet::from([Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]); let r = format!("{:?}", { hset_own_a_hashset_from_0_2_4977(&p0) }); r });
    t.one("c1::hset_odd_a_clone_4985", || { let mut p0: HashSet<Odd> = HashSet::from([Odd(3), Odd(-1), Odd(2), Odd(1)]); let r = format!("{:?}", { hset_odd_a_clone_4985(&p0) }); r });
    t.one("c1::hset_list_a_clone_4993", || { let mut p0: HashSet<Vec<i32>> = HashSet::from([vec![3, 1], vec![1], vec![2, 2, 2], vec![1]]); let r = format!("{:?}", { hset_list_a_clone_4993(&p0) }); r });
    t.one("c1::hset_kind_let_mut_n_0_for_x_in_a_n_k_n_here_5001", || { let r = format!("{:?}", { hset_kind_let_mut_n_0_for_x_in_a_n_k_n_here_5001(1) }); r });
    t.one("c1::hset_opt_a_insert_2_5009", || { let mut p0: HashSet<Option<String>> = HashSet::from([Some("c".to_string()), None, Some("b".to_string()), None]); let r = format!("{:?}", { hset_opt_a_insert_2_5009(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::hset_rc_a_insert_2_here_5017", || { let r = format!("{:?}", { hset_rc_a_insert_2_here_5017(1) }); r });
    t.one("c1::hset_i32_a_insert_0_in_5025", || { let mut p0: Holder<HashSet<i32>> = Holder { id: 7, x: HashSet::from([3, 1, 2, 1]), name: "h".to_string() }; let r = format!("{:?}", { hset_i32_a_insert_0_in_5025(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::hset_u64_a_insert_0_here_5033", || { let r = format!("{:?}", { hset_u64_a_insert_0_here_5033(1) }); r });
    t.one("c1::hset_string_a_remove_2_in_5041", || { let mut p0: Holder<HashSet<String>> = Holder { id: 7, x: HashSet::from(["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()]), name: "h".to_string() }; let r = format!("{:?}", { hset_string_a_remove_2_in_5041(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::hset_pair_a_take_2_here_5049", || { let r = format!("{:?}", { hset_pair_a_take_2_here_5049(1) }); r });
    t.one("c1::hset_opt_a_take_2_5058", || { let mut p0: HashSet<Option<String>> = HashSet::from([Some("c".to_string()), None, Some("b".to_string()), None]); let r = format!("{:?}", { hset_opt_a_take_2_5058(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::hset_rc_a_retain_x_p_here_5066", || { let r = format!("{:?}", { hset_rc_a_retain_x_p_here_5066(1) }); r });
    t.one("c1::hset_i32_a_extend_0_2_5074", || { let mut p0: HashSet<i32> = HashSet::from([3, 1, 2, 1]); let r = format!("{:?}", { hset_i32_a_extend_0_2_5074(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::hset_u64_a_extend_0_2_here_5082", || { let r = format!("{:?}", { hset_u64_a_extend_0_2_here_5082(1) }); r });
    t.one("c1::hset_string_a_replace_2_in_5090", || { let mut p0: Holder<HashSet<String>> = Holder { id: 7, x: HashSet::from(["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()]), name: "h".to_string() }; let r = format!("{:?}", { hset_string_a_replace_2_in_5090(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::hset_pair_a_replace_2_in_5098", || { let mut p0: Holder<HashSet<Pair>> = Holder { id: 7, x: HashSet::from([Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]), name: "h".to_string() }; let r = format!("{:?}", { hset_pair_a_replace_2_in_5098(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::hset_opt_a_clear_5106", || { let mut p0: HashSet<Option<String>> = HashSet::from([Some("c".to_string()), None, Some("b".to_string()), None]); let r = format!("{:?}", { hset_opt_a_clear_5106(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::hset_rc_if_a_insert_1_a_clear_5114", || { let mut p0: HashSet<Rc<Own>> = HashSet::from([Rc::new(Own::new(3, "c")), Rc::new(Own::new(1, "a")), Rc::new(Own::new(2, "b")), Rc::new(Own::new(1, "a"))]); let r = format!("{:?}", { hset_rc_if_a_insert_1_a_clear_5114(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::hset_i32_if_a_insert_1_a_clear_5122", || { let mut p0: HashSet<i32> = HashSet::from([3, 1, 2, 1]); let r = format!("{:?}", { hset_i32_if_a_insert_1_a_clear_5122(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::hset_bool_a_into_iter_map_x_let_x_x_k__5130", || { let r = format!("{:?}", { hset_bool_a_into_iter_map_x_let_x_x_k__5130(HashSet::from([true, false, true, false])) }); r });
    t.one("c1::hset_own_a_into_iter_filter_x_p_count_here_5138", || { let r = format!("{:?}", { hset_own_a_into_iter_filter_x_p_count_here_5138(1) }); r });
    t.one("c1::hset_odd_a_hashset_from_0_2_5146", || { let r = format!("{:?}", { hset_odd_a_hashset_from_0_2_5146(HashSet::from([Odd(3), Odd(-1), Odd(2), Odd(1)])) }); r });
    t.one("c1::bset_rc_a_contains_2_5154", || { let mut p0: BTreeSet<Rc<Own>> = BTreeSet::from([Rc::new(Own::new(3, "c")), Rc::new(Own::new(1, "a")), Rc::new(Own::new(2, "b")), Rc::new(Own::new(1, "a"))]); let r = format!("{:?}", { bset_rc_a_contains_2_5154(&p0) }); r });
    t.one("c1::bset_i32_a_contains_2_5162", || { let mut p0: BTreeSet<i32> = BTreeSet::from([3, 1, 2, 1]); let r = format!("{:?}", { bset_i32_a_contains_2_5162(&p0) }); r });
    t.one("c1::bset_u64_a_len_here_5170", || { let r = format!("{:?}", { bset_u64_a_len_here_5170(1) }); r });
    t.one("c1::bset_string_a_iter_map_x_k_sum_i64_5178", || { let mut p0: BTreeSet<String> = BTreeSet::from(["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()]); let r = format!("{:?}", { bset_string_a_iter_map_x_k_sum_i64_5178(&p0) }); r });
    t.one("c1::bset_pair_a_iter_map_x_k_sum_i64_here_5186", || { let r = format!("{:?}", { bset_pair_a_iter_map_x_k_sum_i64_here_5186(1) }); r });
    t.one("c1::bset_tup_a_iter_any_x_p_in_5194", || { let mut p0: Holder<BTreeSet<(i32, String)>> = Holder { id: 7, x: BTreeSet::from([(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]), name: "h".to_string() }; let r = format!("{:?}", { bset_tup_a_iter_any_x_p_in_5194(&p0) }); r });
    t.one("c1::bset_boxed_a_iter_any_x_p_here_5202", || { let r = format!("{:?}", { bset_boxed_a_iter_any_x_p_here_5202(1) }); r });
    t.one("c1::bset_i32_a_get_0_in_5210", || { let mut p0: Holder<BTreeSet<i32>> = Holder { id: 7, x: BTreeSet::from([3, 1, 2, 1]), name: "h".to_string() }; let r = format!("{:?}", { bset_i32_a_get_0_in_5210(&p0) }); r });
    t.one("c1::bset_bool_a_is_subset_btreeset_from_0__here_5218", || { let r = format!("{:?}", { bset_bool_a_is_subset_btreeset_from_0__here_5218(1) }); r });
    t.one("c1::bset_text_a_is_disjoint_btreeset_from__5226", || { let mut p0: BTreeSet<&'static str> = BTreeSet::from(["cc", "a", "bé", "a"]); let r = format!("{:?}", { bset_text_a_is_disjoint_btreeset_from__5226(&p0) }); r });
    t.one("c1::bset_kind_a_is_disjoint_btreeset_from__here_5234", || { let r = format!("{:?}", { bset_kind_a_is_disjoint_btreeset_from__here_5234(1) }); r });
    t.one("c1::bset_list_a_intersection_btreeset_from_5243", || { let mut p0: BTreeSet<Vec<i32>> = BTreeSet::from([vec![3, 1], vec![1], vec![2, 2, 2], vec![1]]); let r = format!("{:?}", { bset_list_a_intersection_btreeset_from_5243(&p0) }); r });
    t.one("c1::bset_rc_a_intersection_btreeset_from_in_5251", || { let mut p0: Holder<BTreeSet<Rc<Own>>> = Holder { id: 7, x: BTreeSet::from([Rc::new(Own::new(3, "c")), Rc::new(Own::new(1, "a")), Rc::new(Own::new(2, "b")), Rc::new(Own::new(1, "a"))]), name: "h".to_string() }; let r = format!("{:?}", { bset_rc_a_intersection_btreeset_from_in_5251(&p0) }); r });
    t.one("c1::bset_u8_a_union_btreeset_from_0_2_co_5259", || { let mut p0: BTreeSet<u8> = BTreeSet::from([3, 1, 2, 1]); let r = format!("{:?}", { bset_u8_a_union_btreeset_from_0_2_co_5259(&p0) }); r });
    t.one("c1::bset_bool_a_difference_btreeset_from_0_5267", || { let mut p0: BTreeSet<bool> = BTreeSet::from([true, false, true, false]); let r = format!("{:?}", { bset_bool_a_difference_btreeset_from_0_5267(&p0) }); r });
    t.one("c1::bset_text_a_difference_btreeset_from_0_5275", || { let mut p0: BTreeSet<&'static str> = BTreeSet::from(["cc", "a", "bé", "a"]); let r = format!("{:?}", { bset_text_a_difference_btreeset_from_0_5275(&p0) }); r });
    t.one("c1::bset_usize_a_intersection_btreeset_from_here_5283", || { let r = format!("{:?}", { bset_usize_a_intersection_btreeset_from_here_5283(1) }); r });
    t.one("c1::bset_char_a_btreeset_from_0_2_5291", || { let mut p0: BTreeSet<char> = BTreeSet::from(['c', 'a', 'ß', 'a']); let r = format!("{:?}", { bset_char_a_btreeset_from_0_2_5291(&p0) }); r });
    t.one("c1::bset_own_a_btreeset_from_0_2_in_5299", || { let mut p0: Holder<BTreeSet<Own>> = Holder { id: 7, x: BTreeSet::from([Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]), name: "h".to_string() }; let r = format!("{:?}", { bset_own_a_btreeset_from_0_2_in_5299(&p0) }); r });
    t.one("c1::bset_tup_a_clone_5307", || { let mut p0: BTreeSet<(i32, String)> = BTreeSet::from([(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]); let r = format!("{:?}", { bset_tup_a_clone_5307(&p0) }); r });
    t.one("c1::bset_list_a_clone_in_5315", || { let mut p0: Holder<BTreeSet<Vec<i32>>> = Holder { id: 7, x: BTreeSet::from([vec![3, 1], vec![1], vec![2, 2, 2], vec![1]]), name: "h".to_string() }; let r = format!("{:?}", { bset_list_a_clone_in_5315(&p0) }); r });
    t.one("c1::bset_odd_let_mut_n_0_for_x_in_a_n_k_n_5323", || { let mut p0: BTreeSet<Odd> = BTreeSet::from([Odd(3), Odd(-1), Odd(2), Odd(1)]); let r = format!("{:?}", { bset_odd_let_mut_n_0_for_x_in_a_n_k_n_5323(&p0) }); r });
    t.one("c1::bset_list_a_insert_2_5331", || { let mut p0: BTreeSet<Vec<i32>> = BTreeSet::from([vec![3, 1], vec![1], vec![2, 2, 2], vec![1]]); let r = format!("{:?}", { bset_list_a_insert_2_5331(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bset_arr_a_insert_2_5339", || { let mut p0: BTreeSet<[u8; 2]> = BTreeSet::from([[3, 1], [1, 0], [2, 9], [1, 0]]); let r = format!("{:?}", { bset_arr_a_insert_2_5339(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bset_u8_a_insert_0_here_5347", || { let r = format!("{:?}", { bset_u8_a_insert_0_here_5347(1) }); r });
    t.one("c1::bset_bool_a_remove_2_5355", || { let mut p0: BTreeSet<bool> = BTreeSet::from([true, false, true, false]); let r = format!("{:?}", { bset_bool_a_remove_2_5355(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bset_text_a_remove_2_here_5363", || { let r = format!("{:?}", { bset_text_a_remove_2_here_5363(1) }); r });
    t.one("c1::bset_odd_a_take_2_5372", || { let mut p0: BTreeSet<Odd> = BTreeSet::from([Odd(3), Odd(-1), Odd(2), Odd(1)]); let r = format!("{:?}", { bset_odd_a_take_2_5372(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bset_opt_a_take_2_in_5380", || { let mut p0: Holder<BTreeSet<Option<String>>> = Holder { id: 7, x: BTreeSet::from([Some("c".to_string()), None, Some("b".to_string()), None]), name: "h".to_string() }; let r = format!("{:?}", { bset_opt_a_take_2_in_5380(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bset_arr_a_retain_x_p_5388", || { let mut p0: BTreeSet<[u8; 2]> = BTreeSet::from([[3, 1], [1, 0], [2, 9], [1, 0]]); let r = format!("{:?}", { bset_arr_a_retain_x_p_5388(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bset_u8_a_extend_0_2_5396", || { let mut p0: BTreeSet<u8> = BTreeSet::from([3, 1, 2, 1]); let r = format!("{:?}", { bset_u8_a_extend_0_2_5396(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bset_bool_a_extend_0_2_5404", || { let mut p0: BTreeSet<bool> = BTreeSet::from([true, false, true, false]); let r = format!("{:?}", { bset_bool_a_extend_0_2_5404(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bset_text_a_replace_2_in_5412", || { let mut p0: Holder<BTreeSet<&'static str>> = Holder { id: 7, x: BTreeSet::from(["cc", "a", "bé", "a"]), name: "h".to_string() }; let r = format!("{:?}", { bset_text_a_replace_2_in_5412(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bset_kind_a_clear_here_5420", || { let r = format!("{:?}", { bset_kind_a_clear_here_5420(1) }); r });
    t.one("c1::bset_opt_a_clear_in_5428", || { let mut p0: Holder<BTreeSet<Option<String>>> = Holder { id: 7, x: BTreeSet::from([Some("c".to_string()), None, Some("b".to_string()), None]), name: "h".to_string() }; let r = format!("{:?}", { bset_opt_a_clear_in_5428(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bset_arr_if_a_insert_1_a_clear_5436", || { let mut p0: BTreeSet<[u8; 2]> = BTreeSet::from([[3, 1], [1, 0], [2, 9], [1, 0]]); let r = format!("{:?}", { bset_arr_if_a_insert_1_a_clear_5436(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bset_i32_if_a_insert_1_a_clear_in_5444", || { let mut p0: Holder<BTreeSet<i32>> = Holder { id: 7, x: BTreeSet::from([3, 1, 2, 1]), name: "h".to_string() }; let r = format!("{:?}", { bset_i32_if_a_insert_1_a_clear_in_5444(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bset_char_a_into_iter_map_x_let_x_x_k__5452", || { let r = format!("{:?}", { bset_char_a_into_iter_map_x_let_x_x_k__5452(BTreeSet::from(['c', 'a', 'ß', 'a'])) }); r });
    t.one("c1::bset_pair_a_into_iter_filter_x_p_count_here_5460", || { let r = format!("{:?}", { bset_pair_a_into_iter_filter_x_p_count_here_5460(1) }); r });
    t.one("c1::bset_tup_a_btreeset_from_0_2_5468", || { let r = format!("{:?}", { bset_tup_a_btreeset_from_0_2_5468(BTreeSet::from([(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())])) }); r });
    t.one("c1::bset_rc_a_first_in_5476", || { let mut p0: Holder<BTreeSet<Rc<Own>>> = Holder { id: 7, x: BTreeSet::from([Rc::new(Own::new(3, "c")), Rc::new(Own::new(1, "a")), Rc::new(Own::new(2, "b")), Rc::new(Own::new(1, "a"))]), name: "h".to_string() }; let r = format!("{:?}", { bset_rc_a_first_in_5476(&p0) }); r });
    t.one("c1::bset_u8_a_first_in_5484", || { let mut p0: Holder<BTreeSet<u8>> = Holder { id: 7, x: BTreeSet::from([3, 1, 2, 1]), name: "h".to_string() }; let r = format!("{:?}", { bset_u8_a_first_in_5484(&p0) }); r });
    t.one("c1::bset_string_a_last_5492", || { let mut p0: BTreeSet<String> = BTreeSet::from(["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()]); let r = format!("{:?}", { bset_string_a_last_5492(&p0) }); r });
    t.one("c1::bset_kind_a_last_5500", || { let mut p0: BTreeSet<Kind> = BTreeSet::from([Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]); let r = format!("{:?}", { bset_kind_a_last_5500(&p0) }); r });
    t.one("c1::bset_list_a_iter_collect_vec_in_5508", || { let mut p0: Holder<BTreeSet<Vec<i32>>> = Holder { id: 7, x: BTreeSet::from([vec![3, 1], vec![1], vec![2, 2, 2], vec![1]]), name: "h".to_string() }; let r = format!("{:?}", { bset_list_a_iter_collect_vec_in_5508(&p0) }); r });
    t.one("c1::bset_dur_a_iter_collect_vec_in_5516", || { let mut p0: Holder<BTreeSet<Duration>> = Holder { id: 7, x: BTreeSet::from([Duration::from_millis(3), Duration::from_millis(1), Duration::from_millis(2), Duration::from_millis(1)]), name: "h".to_string() }; let r = format!("{:?}", { bset_dur_a_iter_collect_vec_in_5516(&p0) }); r });
    t.one("c1::bset_bool_a_range_1_next_5524", || { let mut p0: BTreeSet<bool> = BTreeSet::from([true, false, true, false]); let r = format!("{:?}", { bset_bool_a_range_1_next_5524(&p0) }); r });
    t.one("c1::bset_own_a_range_1_next_5532", || { let mut p0: BTreeSet<Own> = BTreeSet::from([Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]); let r = format!("{:?}", { bset_own_a_range_1_next_5532(&p0) }); r });
    t.one("c1::bset_tup_a_iter_next_back_5540", || { let mut p0: BTreeSet<(i32, String)> = BTreeSet::from([(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]); let r = format!("{:?}", { bset_tup_a_iter_next_back_5540(&p0) }); r });
    t.one("c1::bset_rc_a_iter_next_back_in_5548", || { let mut p0: Holder<BTreeSet<Rc<Own>>> = Holder { id: 7, x: BTreeSet::from([Rc::new(Own::new(3, "c")), Rc::new(Own::new(1, "a")), Rc::new(Own::new(2, "b")), Rc::new(Own::new(1, "a"))]), name: "h".to_string() }; let r = format!("{:?}", { bset_rc_a_iter_next_back_in_5548(&p0) }); r });
    t.one("c1::bset_u8_a_iter_next_back_in_5556", || { let mut p0: Holder<BTreeSet<u8>> = Holder { id: 7, x: BTreeSet::from([3, 1, 2, 1]), name: "h".to_string() }; let r = format!("{:?}", { bset_u8_a_iter_next_back_in_5556(&p0) }); r });
    t.one("c1::bset_char_a_pop_first_5564", || { let mut p0: BTreeSet<char> = BTreeSet::from(['c', 'a', 'ß', 'a']); let r = format!("{:?}", { bset_char_a_pop_first_5564(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bset_own_a_pop_first_5572", || { let mut p0: BTreeSet<Own> = BTreeSet::from([Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]); let r = format!("{:?}", { bset_own_a_pop_first_5572(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bset_kind_a_pop_first_in_5580", || { let mut p0: Holder<BTreeSet<Kind>> = Holder { id: 7, x: BTreeSet::from([Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]), name: "h".to_string() }; let r = format!("{:?}", { bset_kind_a_pop_first_in_5580(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bset_list_a_pop_last_5588", || { let mut p0: BTreeSet<Vec<i32>> = BTreeSet::from([vec![3, 1], vec![1], vec![2, 2, 2], vec![1]]); let r = format!("{:?}", { bset_list_a_pop_last_5588(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bset_rc_a_pop_last_in_5596", || { let mut p0: Holder<BTreeSet<Rc<Own>>> = Holder { id: 7, x: BTreeSet::from([Rc::new(Own::new(3, "c")), Rc::new(Own::new(1, "a")), Rc::new(Own::new(2, "b")), Rc::new(Own::new(1, "a"))]), name: "h".to_string() }; let r = format!("{:?}", { bset_rc_a_pop_last_in_5596(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bset_i32_a_pop_last_here_5604", || { let r = format!("{:?}", { bset_i32_a_pop_last_here_5604(1) }); r });
    t.one("c1::bset_bool_a_into_iter_collect_vec_here_5612", || { let r = format!("{:?}", { bset_bool_a_into_iter_collect_vec_here_5612(1) }); r });
    t.one("c1::bset_pair_a_into_iter_collect_vec_5620", || { let r = format!("{:?}", { bset_pair_a_into_iter_collect_vec_5620(BTreeSet::from([Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)])) }); r });
    t.one("c1::box_kind_let_x_a_k_in_5628", || { let mut p0: Holder<Box<Kind>> = Holder { id: 7, x: Box::new(Kind::Two(3)), name: "h".to_string() }; let r = format!("{:?}", { box_kind_let_x_a_k_in_5628(&p0) }); r });
    t.one("c1::box_opt_a_in_5636", || { let mut p0: Holder<Box<Option<String>>> = Holder { id: 7, x: Box::new(Some("c".to_string())), name: "h".to_string() }; let r = format!("{:?}", { box_opt_a_in_5636(&p0) }); r });
    t.one("c1::box_text_a_as_ref_5644", || { let mut p0: Box<&'static str> = Box::new("cc"); let r = format!("{:?}", { box_text_a_as_ref_5644(&p0) }); r });
    t.one("c1::box_bool_a_0_in_5652", || { let mut p0: Holder<Box<bool>> = Holder { id: 7, x: Box::new(true), name: "h".to_string() }; let r = format!("{:?}", { box_bool_a_0_in_5652(&p0) }); r });
    t.one("c1::box_u8_a_clone_5660", || { let mut p0: Box<u8> = Box::new(3); let r = format!("{:?}", { box_u8_a_clone_5660(&p0) }); r });
    t.one("c1::box_f64_a_clone_5668", || { let mut p0: Box<f64> = Box::new(3.5); let r = format!("{:?}", { box_f64_a_clone_5668(&p0) }); r });
    t.one("c1::box_i32_format_a_5676", || { let mut p0: Box<i32> = Box::new(3); let r = format!("{:?}", { box_i32_format_a_5676(&p0) }); r });
    t.one("c1::box_kind_format_a_here_5687", || { let r = format!("{:?}", { box_kind_format_a_here_5687(1) }); r });
    t.one("c1::box_odd_a_cmp_box_new_1_5698", || { let mut p0: Box<Odd> = Box::new(Odd(3)); let r = format!("{:?}", { box_odd_a_cmp_box_new_1_5698(&p0) }); r });
    t.one("c1::box_u64_a_5706", || { let mut p0: Box<u64> = Box::new(3); let r = format!("{:?}", { box_u64_a_5706(&p0) }); r });
    t.one("c1::box_char_a_here_5714", || { let r = format!("{:?}", { box_char_a_here_5714(1) }); r });
    t.one("c1::box_string_a_here_5722", || { let r = format!("{:?}", { box_string_a_here_5722(1) }); r });
    t.one("c1::box_pair_vec_a_5730", || { let r = format!("{:?}", { box_pair_vec_a_5730(Box::new(Pair(3, 1))) }); r });
    t.one("c1::box_i32_some_a_here_5738", || { let r = format!("{:?}", { box_i32_some_a_here_5738(1) }); r });
    t.one("c1::rc_f64_let_x_a_k_in_5746", || { let mut p0: Holder<Rc<f64>> = Holder { id: 7, x: Rc::new(3.5), name: "h".to_string() }; let r = format!("{:?}", { rc_f64_let_x_a_k_in_5746(&p0) }); r });
    t.one("c1::rc_boxed_a_5754", || { let mut p0: Rc<Box<Own>> = Rc::new(Box::new(Own::new(3, "c"))); let r = format!("{:?}", { rc_boxed_a_5754(&p0) }); r });
    t.one("c1::rc_text_a_as_ref_in_5762", || { let mut p0: Holder<Rc<&'static str>> = Holder { id: 7, x: Rc::new("cc"), name: "h".to_string() }; let r = format!("{:?}", { rc_text_a_as_ref_in_5762(&p0) }); r });
    t.one("c1::rc_text_a_0_in_5770", || { let mut p0: Holder<Rc<&'static str>> = Holder { id: 7, x: Rc::new("cc"), name: "h".to_string() }; let r = format!("{:?}", { rc_text_a_0_in_5770(&p0) }); r });
    t.one("c1::rc_string_a_clone_here_5778", || { let r = format!("{:?}", { rc_string_a_clone_here_5778(1) }); r });
    t.one("c1::rc_pair_a_clone_in_5786", || { let mut p0: Holder<Rc<Pair>> = Holder { id: 7, x: Rc::new(Pair(3, 1)), name: "h".to_string() }; let r = format!("{:?}", { rc_pair_a_clone_in_5786(&p0) }); r });
    t.one("c1::rc_opt_a_clone_5794", || { let mut p0: Rc<Option<String>> = Rc::new(Some("c".to_string())); let r = format!("{:?}", { rc_opt_a_clone_5794(&p0) }); r });
    t.one("c1::rc_string_format_a_5804", || { let mut p0: Rc<String> = Rc::new("cc".to_string()); let r = format!("{:?}", { rc_string_format_a_5804(&p0) }); r });
    t.one("c1::rc_boxed_format_a_here_5815", || { let r = format!("{:?}", { rc_boxed_format_a_here_5815(1) }); r });
    t.one("c1::rc_arr_a_cmp_rc_new_1_5824", || { let mut p0: Rc<[u8; 2]> = Rc::new([3, 1]); let r = format!("{:?}", { rc_arr_a_cmp_rc_new_1_5824(&p0) }); r });
    t.one("c1::rc_arr_a_in_5832", || { let mut p0: Holder<Rc<[u8; 2]>> = Holder { id: 7, x: Rc::new([3, 1]), name: "h".to_string() }; let r = format!("{:?}", { rc_arr_a_in_5832(&p0) }); r });
    t.one("c1::rc_own_a_here_5840", || { let r = format!("{:?}", { rc_own_a_here_5840(1) }); r });
    t.one("c1::rc_tup_let_x_a_k_here_5848", || { let r = format!("{:?}", { rc_tup_let_x_a_k_here_5848(1) }); r });
    t.one("c1::rc_own_some_a_5856", || { let r = format!("{:?}", { rc_own_some_a_5856(Rc::new(Own::new(3, "c"))) }); r });
    t.one("c1::arc_pair_let_x_a_k_here_5864", || { let r = format!("{:?}", { arc_pair_let_x_a_k_here_5864(1) }); r });
    t.one("c1::arc_boxed_let_x_a_k_in_5872", || { let mut p0: Holder<Arc<Box<Own>>> = Holder { id: 7, x: Arc::new(Box::new(Own::new(3, "c"))), name: "h".to_string() }; let r = format!("{:?}", { arc_boxed_let_x_a_k_in_5872(&p0) }); r });
    t.one("c1::arc_kind_a_as_ref_5880", || { let mut p0: Arc<Kind> = Arc::new(Kind::Two(3)); let r = format!("{:?}", { arc_kind_a_as_ref_5880(&p0) }); r });
    t.one("c1::arc_kind_a_0_here_5888", || { let r = format!("{:?}", { arc_kind_a_0_here_5888(1) }); r });
    t.one("c1::arc_opt_a_0_in_5896", || { let mut p0: Holder<Arc<Option<String>>> = Holder { id: 7, x: Arc::new(Some("c".to_string())), name: "h".to_string() }; let r = format!("{:?}", { arc_opt_a_0_in_5896(&p0) }); r });
    t.one("c1::arc_arr_a_clone_5904", || { let mut p0: Arc<[u8; 2]> = Arc::new([3, 1]); let r = format!("{:?}", { arc_arr_a_clone_5904(&p0) }); r });
    t.one("c1::arc_u8_a_clone_here_5912", || { let r = format!("{:?}", { arc_u8_a_clone_here_5912(1) }); r });
    t.one("c1::arc_boxed_format_a_5921", || { let mut p0: Arc<Box<Own>> = Arc::new(Box::new(Own::new(3, "c"))); let r = format!("{:?}", { arc_boxed_format_a_5921(&p0) }); r });
    t.one("c1::arc_i32_format_a_here_5932", || { let r = format!("{:?}", { arc_i32_format_a_here_5932(1) }); r });
    t.one("c1::arc_u8_a_cmp_arc_new_1_here_5942", || { let r = format!("{:?}", { arc_u8_a_cmp_arc_new_1_here_5942(1) }); r });
    t.one("c1::arc_u8_a_in_5950", || { let mut p0: Holder<Arc<u8>> = Holder { id: 7, x: Arc::new(3), name: "h".to_string() }; let r = format!("{:?}", { arc_u8_a_in_5950(&p0) }); r });
    t.one("c1::arc_own_a_here_5958", || { let r = format!("{:?}", { arc_own_a_here_5958(1) }); r });
    t.one("c1::arc_tup_let_x_a_k_5966", || { let r = format!("{:?}", { arc_tup_let_x_a_k_5966(Arc::new((3, "c".to_string()))) }); r });
    t.one("c1::arc_own_vec_a_5974", || { let r = format!("{:?}", { arc_own_vec_a_5974(Arc::new(Own::new(3, "c"))) }); r });
    t.one("c1::arc_tup_some_a_5982", || { let r = format!("{:?}", { arc_tup_some_a_5982(Arc::new((3, "c".to_string()))) }); r });
    t.one("c1::box_string_a_here_5990", || { let r = format!("{:?}", { box_string_a_here_5990(1) }); r });
    t.one("c1::box_pair_let_x_a_some_x_here_5998", || { let r = format!("{:?}", { box_pair_let_x_a_some_x_here_5998(1) }); r });
    t.one("c1::box_i32_a_1_here_6006", || { let r = format!("{:?}", { box_i32_a_1_here_6006(1) }); r });
    t.one("c1::box_text_a_1_in_6014", || { let mut p0: Holder<Box<&'static str>> = Holder { id: 7, x: Box::new("cc"), name: "h".to_string() }; let r = format!("{:?}", { box_text_a_1_in_6014(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::box_tup_std_mem_replace_mut_a_1_6022", || { let mut p0: Box<(i32, String)> = Box::new((3, "c".to_string())); let r = format!("{:?}", { box_tup_std_mem_replace_mut_a_1_6022(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::box_i32_a_box_new_2_here_6030", || { let r = format!("{:?}", { box_i32_a_box_new_2_here_6030(1) }); r });
    t.one("c1::rc_text_rc_strong_count_a_in_6038", || { let mut p0: Holder<Rc<&'static str>> = Holder { id: 7, x: Rc::new("cc"), name: "h".to_string() }; let r = format!("{:?}", { rc_text_rc_strong_count_a_in_6038(&p0) }); r });
    t.one("c1::rc_tup_rc_ptr_eq_a_a_clone_6046", || { let mut p0: Rc<(i32, String)> = Rc::new((3, "c".to_string())); let r = format!("{:?}", { rc_tup_rc_ptr_eq_a_a_clone_6046(&p0) }); r });
    t.one("c1::rc_i32_rc_downgrade_a_upgrade_is_so_here_6054", || { let r = format!("{:?}", { rc_i32_rc_downgrade_a_upgrade_is_so_here_6054(1) }); r });
    t.one("c1::rc_kind_rc_into_inner_a_here_6062", || { let r = format!("{:?}", { rc_kind_rc_into_inner_a_here_6062(1) }); r });
    t.one("c1::rc_boxed_rc_get_mut_a_unwrap_1_6070", || { let mut p0: Rc<Box<Own>> = Rc::new(Box::new(Own::new(3, "c"))); let r = format!("{:?}", { rc_boxed_rc_get_mut_a_unwrap_1_6070(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::rc_f64_rc_make_mut_a_1_6078", || { let mut p0: Rc<f64> = Rc::new(3.5); let r = format!("{:?}", { rc_f64_rc_make_mut_a_1_6078(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::arc_string_arc_strong_count_a_6086", || { let mut p0: Arc<String> = Arc::new("cc".to_string()); let r = format!("{:?}", { arc_string_arc_strong_count_a_6086(&p0) }); r });
    t.one("c1::arc_kind_arc_ptr_eq_a_arc_clone_a_here_6094", || { let r = format!("{:?}", { arc_kind_arc_ptr_eq_a_arc_clone_a_here_6094(1) }); r });
    t.one("c1::arc_text_arc_make_mut_a_1_6102", || { let mut p0: Arc<&'static str> = Arc::new("cc"); let r = format!("{:?}", { arc_text_arc_make_mut_a_1_6102(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::arc_opt_arc_get_mut_a_unwrap_2_in_6110", || { let mut p0: Holder<Arc<Option<String>>> = Holder { id: 7, x: Arc::new(Some("c".to_string())), name: "h".to_string() }; let r = format!("{:?}", { arc_opt_arc_get_mut_a_unwrap_2_in_6110(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::arc_own_arc_try_unwrap_a_ok_here_6118", || { let r = format!("{:?}", { arc_own_arc_try_unwrap_a_ok_here_6118(1) }); r });
    t.one("c1::cell_pair_let_x_a_borrow_k_in_6126", || { let mut p0: Holder<RefCell<Pair>> = Holder { id: 7, x: RefCell::new(Pair(3, 1)), name: "h".to_string() }; let r = format!("{:?}", { cell_pair_let_x_a_borrow_k_in_6126(&p0) }); r });
    t.one("c1::cell_i32_a_borrow_mut_1_6134", || { let mut p0: RefCell<i32> = RefCell::new(3); let r = format!("{:?}", { cell_i32_a_borrow_mut_1_6134(&p0) }); r });
    t.one("c1::cell_text_std_mem_replace_mut_a_borrow_6142", || { let mut p0: RefCell<&'static str> = RefCell::new("cc"); let r = format!("{:?}", { cell_text_std_mem_replace_mut_a_borrow_6142(&p0) }); r });
    t.one("c1::cell_pair_a_borrow_clone_6150", || { let mut p0: RefCell<Pair> = RefCell::new(Pair(3, 1)); let r = format!("{:?}", { cell_pair_a_borrow_clone_6150(&p0) }); r });
    t.one("c1::cell_tup_a_borrow_clone_here_6158", || { let r = format!("{:?}", { cell_tup_a_borrow_clone_here_6158(1) }); r });
    t.one("c1::cell_rc_a_borrow_0_in_6166", || { let mut p0: Holder<RefCell<Rc<Own>>> = Holder { id: 7, x: RefCell::new(Rc::new(Own::new(3, "c"))), name: "h".to_string() }; let r = format!("{:?}", { cell_rc_a_borrow_0_in_6166(&p0) }); r });
    t.one("c1::cell_char_std_mem_take_mut_a_borrow_mu_6174", || { let mut p0: RefCell<char> = RefCell::new('c'); let r = format!("{:?}", { cell_char_std_mem_take_mut_a_borrow_mu_6174(&p0) }); r });
    t.one("c1::cell_tup_let_mut_g_a_borrow_mut_g_2_l_6182", || { let mut p0: RefCell<(i32, String)> = RefCell::new((3, "c".to_string())); let r = format!("{:?}", { cell_tup_let_mut_g_a_borrow_mut_g_2_l_6182(&p0) }); r });
    t.one("c1::cell_f64_a_borrow_mut_2_6190", || { let mut p0: RefCell<f64> = RefCell::new(3.5); let r = format!("{:?}", { cell_f64_a_borrow_mut_2_6190(&p0) }); r });
    t.one("c1::cell_usize_a_borrow_mut_2_here_6198", || { let r = format!("{:?}", { cell_usize_a_borrow_mut_2_here_6198(1) }); r });
    t.one("c1::rcell_own_let_x_a_borrow_k_in_6206", || { let mut p0: Holder<Rc<RefCell<Own>>> = Holder { id: 7, x: Rc::new(RefCell::new(Own::new(3, "c"))), name: "h".to_string() }; let r = format!("{:?}", { rcell_own_let_x_a_borrow_k_in_6206(&p0) }); r });
    t.one("c1::rcell_pair_a_borrow_mut_1_6214", || { let mut p0: Rc<RefCell<Pair>> = Rc::new(RefCell::new(Pair(3, 1))); let r = format!("{:?}", { rcell_pair_a_borrow_mut_1_6214(&p0) }); r });
    t.one("c1::rcell_boxed_std_mem_replace_mut_a_borrow_6222", || { let mut p0: Rc<RefCell<Box<Own>>> = Rc::new(RefCell::new(Box::new(Own::new(3, "c")))); let r = format!("{:?}", { rcell_boxed_std_mem_replace_mut_a_borrow_6222(&p0) }); r });
    t.one("c1::rcell_opt_a_borrow_clone_6230", || { let mut p0: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(Some("c".to_string()))); let r = format!("{:?}", { rcell_opt_a_borrow_clone_6230(&p0) }); r });
    t.one("c1::rcell_rc_a_borrow_clone_here_6238", || { let r = format!("{:?}", { rcell_rc_a_borrow_clone_here_6238(1) }); r });
    t.one("c1::rcell_u8_a_borrow_0_in_6246", || { let mut p0: Holder<Rc<RefCell<u8>>> = Holder { id: 7, x: Rc::new(RefCell::new(3)), name: "h".to_string() }; let r = format!("{:?}", { rcell_u8_a_borrow_0_in_6246(&p0) }); r });
    t.one("c1::rcell_pair_std_mem_take_mut_a_borrow_mu_here_6254", || { let r = format!("{:?}", { rcell_pair_std_mem_take_mut_a_borrow_mu_here_6254(1) }); r });
    t.one("c1::rcell_text_let_mut_g_a_borrow_mut_g_2_l_in_6262", || { let mut p0: Holder<Rc<RefCell<&'static str>>> = Holder { id: 7, x: Rc::new(RefCell::new("cc")), name: "h".to_string() }; let r = format!("{:?}", { rcell_text_let_mut_g_a_borrow_mut_g_2_l_in_6262(&p0) }); r });
    t.one("c1::rcell_i32_a_borrow_mut_2_6271", || { let mut p0: Rc<RefCell<i32>> = Rc::new(RefCell::new(3)); let r = format!("{:?}", { rcell_i32_a_borrow_mut_2_6271(&p0) }); r });
    t.one("c1::mutex_pair_let_x_a_lock_unwrap_k_6279", || { let mut p0: Mutex<Pair> = Mutex::new(Pair(3, 1)); let r = format!("{:?}", { mutex_pair_let_x_a_lock_unwrap_k_6279(&p0) }); r });
    t.one("c1::mutex_boxed_let_x_a_lock_unwrap_k_here_6287", || { let r = format!("{:?}", { mutex_boxed_let_x_a_lock_unwrap_k_here_6287(1) }); r });
    t.one("c1::mutex_own_a_lock_unwrap_1_in_6295", || { let mut p0: Holder<Mutex<Own>> = Holder { id: 7, x: Mutex::new(Own::new(3, "c")), name: "h".to_string() }; let r = format!("{:?}", { mutex_own_a_lock_unwrap_1_in_6295(&p0) }); r });
    t.one("c1::mutex_pair_std_mem_replace_mut_a_lock_u_6303", || { let mut p0: Mutex<Pair> = Mutex::new(Pair(3, 1)); let r = format!("{:?}", { mutex_pair_std_mem_replace_mut_a_lock_u_6303(&p0) }); r });
    t.one("c1::mutex_dur_a_lock_unwrap_clone_6311", || { let mut p0: Mutex<Duration> = Mutex::new(Duration::from_millis(3)); let r = format!("{:?}", { mutex_dur_a_lock_unwrap_clone_6311(&p0) }); r });
    t.one("c1::mutex_u64_a_lock_unwrap_0_6319", || { let mut p0: Mutex<u64> = Mutex::new(3); let r = format!("{:?}", { mutex_u64_a_lock_unwrap_0_6319(&p0) }); r });
    t.one("c1::mutex_char_a_lock_unwrap_0_here_6327", || { let r = format!("{:?}", { mutex_char_a_lock_unwrap_0_here_6327(1) }); r });
    t.one("c1::mutex_opt_std_mem_take_mut_a_lock_unwr_in_6335", || { let mut p0: Holder<Mutex<Option<String>>> = Holder { id: 7, x: Mutex::new(Some("c".to_string())), name: "h".to_string() }; let r = format!("{:?}", { mutex_opt_std_mem_take_mut_a_lock_unwr_in_6335(&p0) }); r });
    t.one("c1::mutex_i32_let_mut_g_a_lock_unwrap_g_2__6343", || { let mut p0: Mutex<i32> = Mutex::new(3); let r = format!("{:?}", { mutex_i32_let_mut_g_a_lock_unwrap_g_2__6343(&p0) }); r });
    t.one("c1::mutex_i32_a_lock_unwrap_2_6351", || { let mut p0: Mutex<i32> = Mutex::new(3); let r = format!("{:?}", { mutex_i32_a_lock_unwrap_2_6351(&p0) }); r });
    t.one("c1::cell_own_a_replace_1_6359", || { let mut p0: RefCell<Own> = RefCell::new(Own::new(3, "c")); let r = format!("{:?}", { cell_own_a_replace_1_6359(&p0) }); r });
    t.one("c1::cell_f64_a_try_borrow_is_ok_here_6367", || { let r = format!("{:?}", { cell_f64_a_try_borrow_is_ok_here_6367(1) }); r });
    t.one("c1::cell_rc_a_take_6375", || { let mut p0: RefCell<Rc<Own>> = RefCell::new(Rc::new(Own::new(3, "c"))); let r = format!("{:?}", { cell_rc_a_take_6375(&p0) }); r });
    t.one("c1::cell_boxed_a_swap_refcell_new_2_in_6383", || { let mut p0: Holder<RefCell<Box<Own>>> = Holder { id: 7, x: RefCell::new(Box::new(Own::new(3, "c"))), name: "h".to_string() }; let r = format!("{:?}", { cell_boxed_a_swap_refcell_new_2_in_6383(&p0) }); r });
    t.one("c1::cell_kind_a_into_inner_6391", || { let r = format!("{:?}", { cell_kind_a_into_inner_6391(RefCell::new(Kind::Two(3))) }); r });
    t.one("c1::cell_tup_a_get_mut_1_in_6399", || { let mut p0: Holder<RefCell<(i32, String)>> = Holder { id: 7, x: RefCell::new((3, "c".to_string())), name: "h".to_string() }; let r = format!("{:?}", { cell_tup_a_get_mut_1_in_6399(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::mutex_own_a_try_lock_is_ok_6407", || { let mut p0: Mutex<Own> = Mutex::new(Own::new(3, "c")); let r = format!("{:?}", { mutex_own_a_try_lock_is_ok_6407(&p0) }); r });
    t.one("c1::optbox_pair_a_as_ref_map_x_let_x_x_k_6415", || { let mut p0: Option<Box<Pair>> = Some(Box::new(Pair(3, 1))); let r = format!("{:?}", { optbox_pair_a_as_ref_map_x_let_x_x_k_6415(&p0) }); r });
    t.one("c1::optbox_boxed_a_as_deref_map_x_k_6423", || { let mut p0: Option<Box<Box<Own>>> = Some(Box::new(Box::new(Own::new(3, "c")))); let r = format!("{:?}", { optbox_boxed_a_as_deref_map_x_k_6423(&p0) }); r });
    t.one("c1::optbox_own_a_as_deref_6431", || { let mut p0: Option<Box<Own>> = Some(Box::new(Own::new(3, "c"))); let r = format!("{:?}", { optbox_own_a_as_deref_6431(&p0) }); r });
    t.one("c1::optbox_pair_if_let_some_x_a_let_x_x_k_el_here_6439", || { let r = format!("{:?}", { optbox_pair_if_let_some_x_a_let_x_x_k_el_here_6439(1) }); r });
}
