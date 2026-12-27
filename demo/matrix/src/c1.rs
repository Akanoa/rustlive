#![allow(warnings)]
use crate::kinds::*;
pub fn kmap_u64_a_get_2_in_4018<'a>(h: &'a Holder<HashMap<u64, i32>>) -> Option<&'a i32> { h.x.get(&2) }
pub fn kmap_own_a_get_2_in_4028<'a>(h: &'a Holder<HashMap<Own, i32>>) -> Option<&'a i32> { h.x.get(&Own::new(2, "b")) }
pub fn kmap_tup_a_contains_key_1_in_4038(h: &Holder<HashMap<(i32, String), i32>>) -> bool { h.x.contains_key(&(1, "a".to_string())) }
pub fn kmap_rc_a_contains_key_1_4048(a: &HashMap<Rc<Own>, i32>) -> bool { a.contains_key(&Rc::new(Own::new(1, "a"))) }
pub fn kmap_u8_a_0_4058(a: &HashMap<u8, i32>) -> i32 { a[&3] }
pub fn kmap_bool_a_0_here_4068(_n: i32) -> (i32, HashMap<bool, i32>) { #[allow(unused_mut)] let mut a: HashMap<bool, i32> = HashMap::from([(true, 0), (false, 1), (true, 2), (false, 3)]); let r = { a[&true] }; (r, a) }
pub fn kmap_text_a_0_in_4078(h: &Holder<HashMap<&'static str, i32>>) -> i32 { h.x[&"cc"] }
pub fn kmap_odd_a_iter_map_x_n_k_n_as_i64_su_in_4088(h: &Holder<HashMap<Odd, i32>>) -> i64 { h.x.iter().map(|(x, n)| (x.0 as i64) * *n as i64).sum::<i64>() }
pub fn kmap_boxed_a_iter_map_x_n_k_n_as_i64_su_4098(a: &HashMap<Box<Own>, i32>) -> i64 { a.iter().map(|(x, n)| (x.n) * *n as i64).sum::<i64>() }
pub fn kmap_i32_a_keys_filter_x_let_x_x_p_co_4108(a: &HashMap<i32, i32>) -> usize { a.keys().filter(|x| {let x = *x; *x > 1}).count() }
pub fn kmap_u64_a_keys_filter_x_let_x_x_p_co_here_4118(_n: i32) -> (usize, HashMap<u64, i32>) { #[allow(unused_mut)] let mut a: HashMap<u64, i32> = HashMap::from([(3, 0), (18446744073709551615, 1), (2, 2), (1, 3)]); let r = { a.keys().filter(|x| {let x = *x; *x > 1}).count() }; (r, a) }
pub fn kmap_string_a_keys_filter_x_let_x_x_p_co_in_4128(h: &Holder<HashMap<String, i32>>) -> usize { h.x.keys().filter(|x| {let x = *x; x.len() > 1}).count() }
pub fn kmap_kind_a_values_sum_i32_in_4138(h: &Holder<HashMap<Kind, i32>>) -> i32 { h.x.values().sum::<i32>() }
pub fn kmap_list_a_values_sum_i32_4148(a: &HashMap<Vec<i32>, i32>) -> i32 { a.values().sum::<i32>() }
pub fn kmap_usize_a_keys_any_x_x_2_4158(a: &HashMap<usize, i32>) -> bool { a.keys().any(|x| *x == 2) }
pub fn kmap_char_a_keys_any_x_x_2_here_4168(_n: i32) -> (bool, HashMap<char, i32>) { #[allow(unused_mut)] let mut a: HashMap<char, i32> = HashMap::from([('c', 0), ('a', 1), ('ß', 2), ('a', 3)]); let r = { a.keys().any(|x| *x == 'ß') }; (r, a) }
pub fn kmap_own_a_keys_any_x_x_2_in_4178(h: &Holder<HashMap<Own, i32>>) -> bool { h.x.keys().any(|x| *x == Own::new(2, "b")) }
pub fn kmap_i32_a_len_in_4188(h: &Holder<HashMap<i32, i32>>) -> usize { h.x.len() }
pub fn kmap_bool_a_len_4198(a: &HashMap<bool, i32>) -> usize { a.len() }
pub fn kmap_own_a_insert_2_9_4208(a: &mut HashMap<Own, i32>) -> Option<i32> { a.insert(Own::new(2, "b"), 9) }
pub fn kmap_odd_a_insert_2_9_in_4219(h: &mut Holder<HashMap<Odd, i32>>) -> Option<i32> { h.x.insert(Odd(2), 9) }
pub fn kmap_boxed_a_remove_2_4229(a: &mut HashMap<Box<Own>, i32>) -> Option<i32> { a.remove(&Box::new(Own::new(2, "b"))) }
pub fn kmap_i32_a_remove_2_4239(a: &mut HashMap<i32, i32>) -> Option<i32> { a.remove(&2) }
pub fn kmap_u64_a_remove_2_here_4249(_n: i32) -> (Option<i32>, HashMap<u64, i32>) { #[allow(unused_mut)] let mut a: HashMap<u64, i32> = HashMap::from([(3, 0), (18446744073709551615, 1), (2, 2), (1, 3)]); let r = { a.remove(&2) }; (r, a) }
pub fn kmap_text_a_entry_2_or_insert_0_5_here_4259(_n: i32) -> ((), HashMap<&'static str, i32>) { let mut v: HashMap<&'static str, i32> = HashMap::from([("cc", 0), ("a", 1), ("bé", 2), ("a", 3)]); let r = { let a = &mut v; *a.entry("bé").or_insert(0) += 5; }; (r, v) }
pub fn kmap_odd_a_entry_2_or_insert_0_5_4270(a: &mut HashMap<Odd, i32>) { *a.entry(Odd(2)).or_insert(0) += 5; }
pub fn kmap_list_a_entry_0_or_default_5_here_4280(_n: i32) -> ((), HashMap<Vec<i32>, i32>) { let mut v: HashMap<Vec<i32>, i32> = HashMap::from([(vec![3, 1], 0), (vec![1], 1), (vec![2, 2, 2], 2), (vec![1], 3)]); let r = { let a = &mut v; *a.entry(vec![3, 1]).or_default() += 5; }; (r, v) }
pub fn kmap_dur_a_entry_0_or_default_5_here_4290(_n: i32) -> ((), HashMap<Duration, i32>) { let mut v: HashMap<Duration, i32> = HashMap::from([(Duration::from_millis(3), 0), (Duration::from_millis(1), 1), (Duration::from_millis(2), 2), (Duration::from_millis(1), 3)]); let r = { let a = &mut v; *a.entry(Duration::from_millis(3)).or_default() += 5; }; (r, v) }
pub fn kmap_usize_a_entry_0_or_default_5_in_4300(h: &mut Holder<HashMap<usize, i32>>) { *h.x.entry(3).or_default() += 5; }
pub fn kmap_string_a_retain_x_n_p_n_0_in_4310(h: &mut Holder<HashMap<String, i32>>) { h.x.retain(|x, n| x.len() > 1 && *n >= 0); }
pub fn kmap_kind_a_retain_x_n_p_n_0_4320(a: &mut HashMap<Kind, i32>) { a.retain(|x, n| !matches!(x, Kind::One) && *n >= 0); }
pub fn kmap_opt_if_let_some_n_a_get_mut_0_n__here_4330(_n: i32) -> ((), HashMap<Option<String>, i32>) { #[allow(unused_mut)] let mut a: HashMap<Option<String>, i32> = HashMap::from([(Some("c".to_string()), 0), (None, 1), (Some("b".to_string()), 2), (None, 3)]); let r = { if let Some(n) = a.get_mut(&Some("c".to_string())) { *n *= 2; } }; (r, a) }
pub fn kmap_arr_if_let_some_n_a_get_mut_0_n__here_4340(_n: i32) -> ((), HashMap<[u8; 2], i32>) { #[allow(unused_mut)] let mut a: HashMap<[u8; 2], i32> = HashMap::from([([3, 1], 0), ([1, 0], 1), ([2, 9], 2), ([1, 0], 3)]); let r = { if let Some(n) = a.get_mut(&[3, 1]) { *n *= 2; } }; (r, a) }
pub fn kmap_u8_if_let_some_n_a_get_mut_0_n__in_4350(h: &mut Holder<HashMap<u8, i32>>) { if let Some(n) = h.x.get_mut(&3) { *n *= 2; } }
pub fn kmap_string_a_into_iter_map_x_n_let_x_x__here_4360(_n: i32) -> i64 { #[allow(unused_mut)] let mut a: HashMap<String, i32> = HashMap::from([("cc".to_string(), 0), ("a".to_string(), 1), ("bé".to_string(), 2), ("a".to_string(), 3)]); a.into_iter().map(|(x, n)| {let x = &x; x.len() as i64} + n as i64).sum::<i64>() }
pub fn kmap_tup_a_into_keys_count_4370(a: HashMap<(i32, String), i32>) -> usize { a.into_keys().count() }
pub fn kbmap_usize_a_get_2_in_4380<'a>(h: &'a Holder<BTreeMap<usize, i32>>) -> Option<&'a i32> { h.x.get(&2) }
pub fn kbmap_text_a_get_2_in_4390<'a>(h: &'a Holder<BTreeMap<&'static str, i32>>) -> Option<&'a i32> { h.x.get(&"bé") }
pub fn kbmap_tup_a_contains_key_1_4400(a: &BTreeMap<(i32, String), i32>) -> bool { a.contains_key(&(1, "a".to_string())) }
pub fn kbmap_boxed_a_contains_key_1_here_4410(_n: i32) -> (bool, BTreeMap<Box<Own>, i32>) { #[allow(unused_mut)] let mut a: BTreeMap<Box<Own>, i32> = BTreeMap::from([(Box::new(Own::new(3, "c")), 0), (Box::new(Own::new(1, "a")), 1), (Box::new(Own::new(2, "b")), 2), (Box::new(Own::new(1, "a")), 3)]); let r = { a.contains_key(&Box::new(Own::new(1, "a"))) }; (r, a) }
pub fn kbmap_i32_a_0_4420(a: &BTreeMap<i32, i32>) -> i32 { a[&3] }
pub fn kbmap_u64_a_0_in_4430(h: &Holder<BTreeMap<u64, i32>>) -> i32 { h.x[&3] }
pub fn kbmap_text_a_0_4440(a: &BTreeMap<&'static str, i32>) -> i32 { a[&"cc"] }
pub fn kbmap_odd_a_iter_map_x_n_k_n_as_i64_su_4450(a: &BTreeMap<Odd, i32>) -> i64 { a.iter().map(|(x, n)| (x.0 as i64) * *n as i64).sum::<i64>() }
pub fn kbmap_list_a_iter_map_x_n_k_n_as_i64_su_here_4460(_n: i32) -> (i64, BTreeMap<Vec<i32>, i32>) { #[allow(unused_mut)] let mut a: BTreeMap<Vec<i32>, i32> = BTreeMap::from([(vec![3, 1], 0), (vec![1], 1), (vec![2, 2, 2], 2), (vec![1], 3)]); let r = { a.iter().map(|(x, n)| (x.len() as i64) * *n as i64).sum::<i64>() }; (r, a) }
pub fn kbmap_dur_a_keys_filter_x_let_x_x_p_co_4470(a: &BTreeMap<Duration, i32>) -> usize { a.keys().filter(|x| {let x = *x; x.as_millis() > 1}).count() }
pub fn kbmap_usize_a_keys_filter_x_let_x_x_p_co_in_4480(h: &Holder<BTreeMap<usize, i32>>) -> usize { h.x.keys().filter(|x| {let x = *x; *x > 1}).count() }
pub fn kbmap_string_a_keys_filter_x_let_x_x_p_co_4490(a: &BTreeMap<String, i32>) -> usize { a.keys().filter(|x| {let x = *x; x.len() > 1}).count() }
pub fn kbmap_kind_a_values_sum_i32_4500(a: &BTreeMap<Kind, i32>) -> i32 { a.values().sum::<i32>() }
pub fn kbmap_opt_a_values_sum_i32_here_4510(_n: i32) -> (i32, BTreeMap<Option<String>, i32>) { #[allow(unused_mut)] let mut a: BTreeMap<Option<String>, i32> = BTreeMap::from([(Some("c".to_string()), 0), (None, 1), (Some("b".to_string()), 2), (None, 3)]); let r = { a.values().sum::<i32>() }; (r, a) }
pub fn kbmap_u8_a_keys_any_x_x_2_4520(a: &BTreeMap<u8, i32>) -> bool { a.keys().any(|x| *x == 2) }
pub fn kbmap_bool_a_keys_any_x_x_2_in_4530(h: &Holder<BTreeMap<bool, i32>>) -> bool { h.x.keys().any(|x| *x == true) }
pub fn kbmap_own_a_keys_any_x_x_2_4540(a: &BTreeMap<Own, i32>) -> bool { a.keys().any(|x| *x == Own::new(2, "b")) }
pub fn kbmap_i32_a_len_4550(a: &BTreeMap<i32, i32>) -> usize { a.len() }
pub fn kbmap_u64_a_len_here_4560(_n: i32) -> (usize, BTreeMap<u64, i32>) { #[allow(unused_mut)] let mut a: BTreeMap<u64, i32> = BTreeMap::from([(3, 0), (18446744073709551615, 1), (2, 2), (1, 3)]); let r = { a.len() }; (r, a) }
pub fn kbmap_text_a_insert_2_9_4570(a: &mut BTreeMap<&'static str, i32>) -> Option<i32> { a.insert("bé", 9) }
pub fn kbmap_odd_a_insert_2_9_4581(a: &mut BTreeMap<Odd, i32>) -> Option<i32> { a.insert(Odd(2), 9) }
pub fn kbmap_list_a_insert_2_9_here_4591(_n: i32) -> (Option<i32>, BTreeMap<Vec<i32>, i32>) { #[allow(unused_mut)] let mut a: BTreeMap<Vec<i32>, i32> = BTreeMap::from([(vec![3, 1], 0), (vec![1], 1), (vec![2, 2, 2], 2), (vec![1], 3)]); let r = { a.insert(vec![2, 2, 2], 9) }; (r, a) }
pub fn kbmap_dur_a_remove_2_here_4601(_n: i32) -> (Option<i32>, BTreeMap<Duration, i32>) { #[allow(unused_mut)] let mut a: BTreeMap<Duration, i32> = BTreeMap::from([(Duration::from_millis(3), 0), (Duration::from_millis(1), 1), (Duration::from_millis(2), 2), (Duration::from_millis(1), 3)]); let r = { a.remove(&Duration::from_millis(2)) }; (r, a) }
pub fn kbmap_usize_a_remove_2_in_4611(h: &mut Holder<BTreeMap<usize, i32>>) -> Option<i32> { h.x.remove(&2) }
pub fn kbmap_string_a_entry_2_or_insert_0_5_in_4621(h: &mut Holder<BTreeMap<String, i32>>) { *h.x.entry("bé".to_string()).or_insert(0) += 5; }
pub fn kbmap_kind_a_entry_2_or_insert_0_5_4631(a: &mut BTreeMap<Kind, i32>) { *a.entry(Kind::Named { a: 2, b: "b".to_string() }).or_insert(0) += 5; }
pub fn kbmap_opt_a_entry_2_or_insert_0_5_in_4642(h: &mut Holder<BTreeMap<Option<String>, i32>>) { *h.x.entry(Some("b".to_string())).or_insert(0) += 5; }
pub fn kbmap_arr_a_entry_0_or_default_5_in_4652(h: &mut Holder<BTreeMap<[u8; 2], i32>>) { *h.x.entry([3, 1]).or_default() += 5; }
pub fn kbmap_usize_a_entry_0_or_default_5_4662(a: &mut BTreeMap<usize, i32>) { *a.entry(3).or_default() += 5; }
pub fn kbmap_string_a_retain_x_n_p_n_0_4672(a: &mut BTreeMap<String, i32>) { a.retain(|x, n| x.len() > 1 && *n >= 0); }
pub fn kbmap_pair_a_retain_x_n_p_n_0_here_4682(_n: i32) -> ((), BTreeMap<Pair, i32>) { #[allow(unused_mut)] let mut a: BTreeMap<Pair, i32> = BTreeMap::from([(Pair(3, 1), 0), (Pair(1, 2), 1), (Pair(2, 2), 2), (Pair(1, 2), 3)]); let r = { a.retain(|x, n| x.0 > 1 && *n >= 0); }; (r, a) }
pub fn kbmap_tup_a_retain_x_n_p_n_0_in_4692(h: &mut Holder<BTreeMap<(i32, String), i32>>) { h.x.retain(|x, n| x.0 > 1 && *n >= 0); }
pub fn kbmap_rc_if_let_some_n_a_get_mut_0_n__in_4702(h: &mut Holder<BTreeMap<Rc<Own>, i32>>) { if let Some(n) = h.x.get_mut(&Rc::new(Own::new(3, "c"))) { *n *= 2; } }
pub fn kbmap_u8_if_let_some_n_a_get_mut_0_n__4712(a: &mut BTreeMap<u8, i32>) { if let Some(n) = a.get_mut(&3) { *n *= 2; } }
pub fn kbmap_char_a_into_iter_map_x_n_let_x_x__here_4722(_n: i32) -> i64 { #[allow(unused_mut)] let mut a: BTreeMap<char, i32> = BTreeMap::from([('c', 0), ('a', 1), ('ß', 2), ('a', 3)]); a.into_iter().map(|(x, n)| {let x = &x; *x as i64} + n as i64).sum::<i64>() }
pub fn kbmap_odd_a_into_keys_count_4732(a: BTreeMap<Odd, i32>) -> usize { a.into_keys().count() }
pub fn kbmap_arr_a_keys_next_in_4742<'a>(h: &'a Holder<BTreeMap<[u8; 2], i32>>) -> Option<&'a [u8; 2]> { h.x.keys().next() }
pub fn kbmap_u64_a_keys_next_in_4752<'a>(h: &'a Holder<BTreeMap<u64, i32>>) -> Option<&'a u64> { h.x.keys().next() }
pub fn kbmap_own_a_iter_map_x___k_collect_vec_here_4762(_n: i32) -> (Vec<i64>, BTreeMap<Own, i32>) { #[allow(unused_mut)] let mut a: BTreeMap<Own, i32> = BTreeMap::from([(Own::new(3, "c"), 0), (Own::new(1, "a"), 1), (Own::new(2, "b"), 2), (Own::new(1, "a"), 3)]); let r = { a.iter().map(|(x, _)| x.n).collect::<Vec<_>>() }; (r, a) }
pub fn kbmap_odd_a_iter_map_x___k_collect_vec_in_4772(h: &Holder<BTreeMap<Odd, i32>>) -> Vec<i64> { h.x.iter().map(|(x, _)| x.0 as i64).collect::<Vec<_>>() }
pub fn kbmap_boxed_a_last_key_value_map_x_x_1_4782(a: &BTreeMap<Box<Own>, i32>) -> Option<i32> { a.last_key_value().map(|x| *x.1) }
pub fn kbmap_i32_a_last_key_value_map_x_x_1_4792(a: &BTreeMap<i32, i32>) -> Option<i32> { a.last_key_value().map(|x| *x.1) }
pub fn kbmap_u64_a_last_key_value_map_x_x_1_here_4802(_n: i32) -> (Option<i32>, BTreeMap<u64, i32>) { #[allow(unused_mut)] let mut a: BTreeMap<u64, i32> = BTreeMap::from([(3, 0), (18446744073709551615, 1), (2, 2), (1, 3)]); let r = { a.last_key_value().map(|x| *x.1) }; (r, a) }
pub fn kbmap_text_a_range_1_count_here_4812(_n: i32) -> (usize, BTreeMap<&'static str, i32>) { #[allow(unused_mut)] let mut a: BTreeMap<&'static str, i32> = BTreeMap::from([("cc", 0), ("a", 1), ("bé", 2), ("a", 3)]); let r = { a.range("a"..).count() }; (r, a) }
pub fn kbmap_kind_a_range_1_count_in_4822(h: &Holder<BTreeMap<Kind, i32>>) -> usize { h.x.range(Kind::One..).count() }
pub fn hset_boxed_a_contains_2_4832(a: &HashSet<Box<Own>>) -> bool { a.contains(&Box::new(Own::new(2, "b"))) }
pub fn hset_i32_a_contains_2_4842(a: &HashSet<i32>) -> bool { a.contains(&2) }
pub fn hset_bool_a_len_4852(a: &HashSet<bool>) -> usize { a.len() }
pub fn hset_own_a_iter_map_x_k_sum_i64_4862(a: &HashSet<Own>) -> i64 { a.iter().map(|x| x.n).sum::<i64>() }
pub fn hset_odd_a_iter_any_x_p_here_4872(_n: i32) -> (bool, HashSet<Odd>) { #[allow(unused_mut)] let mut a: HashSet<Odd> = HashSet::from([Odd(3), Odd(-1), Odd(2), Odd(1)]); let r = { a.iter().any(|x| x.0 > 1) }; (r, a) }
pub fn hset_boxed_a_iter_any_x_p_here_4882(_n: i32) -> (bool, HashSet<Box<Own>>) { #[allow(unused_mut)] let mut a: HashSet<Box<Own>> = HashSet::from([Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]); let r = { a.iter().any(|x| x.n > 1) }; (r, a) }
pub fn hset_u8_a_get_0_in_4892<'a>(h: &'a Holder<HashSet<u8>>) -> Option<&'a u8> { h.x.get(&3) }
pub fn hset_char_a_is_subset_hashset_from_0_2_in_4902(h: &Holder<HashSet<char>>) -> bool { h.x.is_subset(&HashSet::from(['c', 'ß'])) }
pub fn hset_pair_a_is_disjoint_hashset_from_0_in_4912(h: &Holder<HashSet<Pair>>) -> bool { h.x.is_disjoint(&HashSet::from([Pair(3, 1), Pair(2, 2)])) }
pub fn hset_list_a_intersection_hashset_from__4923(a: &HashSet<Vec<i32>>) -> usize { a.intersection(&HashSet::from([vec![3, 1], vec![2, 2, 2]])).count() }
pub fn hset_arr_a_union_hashset_from_0_2_cou_here_4933(_n: i32) -> (usize, HashSet<[u8; 2]>) { #[allow(unused_mut)] let mut a: HashSet<[u8; 2]> = HashSet::from([[3, 1], [1, 0], [2, 9], [1, 0]]); let r = { a.union(&HashSet::from([[3, 1], [2, 9]])).count() }; (r, a) }
pub fn hset_usize_a_union_hashset_from_0_2_cou_here_4943(_n: i32) -> (usize, HashSet<usize>) { #[allow(unused_mut)] let mut a: HashSet<usize> = HashSet::from([3, 1, 2, 1]); let r = { a.union(&HashSet::from([3, 2])).count() }; (r, a) }
pub fn hset_string_a_difference_hashset_from_0__here_4953(_n: i32) -> (usize, HashSet<String>) { #[allow(unused_mut)] let mut a: HashSet<String> = HashSet::from(["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()]); let r = { a.difference(&HashSet::from(["cc".to_string(), "bé".to_string()])).count() }; (r, a) }
pub fn hset_usize_a_intersection_hashset_from__here_4963(_n: i32) -> (HashSet<usize>, HashSet<usize>) { #[allow(unused_mut)] let mut a: HashSet<usize> = HashSet::from([3, 1, 2, 1]); let r = { a.intersection(&HashSet::from([3, 2])).cloned().collect::<HashSet<usize>>() }; (r, a) }
pub fn hset_string_a_hashset_from_0_2_4973(a: &HashSet<String>) -> HashSet<String> { a & &HashSet::from(["cc".to_string(), "bé".to_string()]) }
pub fn hset_kind_a_clone_4983(a: &HashSet<Kind>) -> HashSet<Kind> { a.clone() }
pub fn hset_list_a_clone_4993(a: &HashSet<Vec<i32>>) -> HashSet<Vec<i32>> { a.clone() }
pub fn hset_odd_let_mut_n_0_for_x_in_a_n_k_n_5003(a: &HashSet<Odd>) -> i64 { { let mut n = 0; for x in a { n += x.0 as i64; } n } }
pub fn hset_boxed_a_insert_2_5013(a: &mut HashSet<Box<Own>>) -> bool { a.insert(Box::new(Own::new(2, "b"))) }
pub fn hset_dur_a_insert_0_here_5023(_n: i32) -> (bool, HashSet<Duration>) { #[allow(unused_mut)] let mut a: HashSet<Duration> = HashSet::from([Duration::from_millis(3), Duration::from_millis(1), Duration::from_millis(2), Duration::from_millis(1)]); let r = { a.insert(Duration::from_millis(3)) }; (r, a) }
pub fn hset_u64_a_insert_0_here_5033(_n: i32) -> (bool, HashSet<u64>) { #[allow(unused_mut)] let mut a: HashSet<u64> = HashSet::from([3, 18446744073709551615, 2, 1]); let r = { a.insert(3) }; (r, a) }
pub fn hset_text_a_remove_2_here_5043(_n: i32) -> (bool, HashSet<&'static str>) { #[allow(unused_mut)] let mut a: HashSet<&'static str> = HashSet::from(["cc", "a", "bé", "a"]); let r = { a.remove(&"bé") }; (r, a) }
pub fn hset_odd_a_take_2_in_5054(h: &mut Holder<HashSet<Odd>>) -> Option<Odd> { h.x.take(&Odd(2)) }
pub fn hset_boxed_a_retain_x_p_in_5064(h: &mut Holder<HashSet<Box<Own>>>) { h.x.retain(|x| x.n > 1); }
pub fn hset_i32_a_extend_0_2_5074(a: &mut HashSet<i32>) { a.extend([3, 2]); }
pub fn hset_bool_a_extend_0_2_5084(a: &mut HashSet<bool>) { a.extend([true, true]); }
pub fn hset_own_a_replace_2_here_5094(_n: i32) -> (Option<Own>, HashSet<Own>) { #[allow(unused_mut)] let mut a: HashSet<Own> = HashSet::from([Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]); let r = { a.replace(Own::new(2, "b")) }; (r, a) }
pub fn hset_tup_a_clear_here_5104(_n: i32) -> ((), HashSet<(i32, String)>) { #[allow(unused_mut)] let mut a: HashSet<(i32, String)> = HashSet::from([(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]); let r = { a.clear(); }; (r, a) }
pub fn hset_rc_if_a_insert_1_a_clear_5114(a: &mut HashSet<Rc<Own>>) { if a.insert(Rc::new(Own::new(1, "a"))) { a.clear(); } }
pub fn hset_i32_if_a_insert_1_a_clear_in_5124(h: &mut Holder<HashSet<i32>>) { if h.x.insert(1) { h.x.clear(); } }
pub fn hset_string_a_into_iter_filter_x_p_count_5134(a: HashSet<String>) -> usize { a.into_iter().filter(|x| x.len() > 1).count() }
pub fn hset_pair_a_hashset_from_0_2_here_5144(_n: i32) -> bool { #[allow(unused_mut)] let mut a: HashSet<Pair> = HashSet::from([Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]); a == HashSet::from([Pair(3, 1), Pair(2, 2)]) }
pub fn bset_rc_a_contains_2_5154(a: &BTreeSet<Rc<Own>>) -> bool { a.contains(&Rc::new(Own::new(2, "b"))) }
pub fn bset_i32_a_contains_2_in_5164(h: &Holder<BTreeSet<i32>>) -> bool { h.x.contains(&2) }
pub fn bset_bool_a_len_in_5174(h: &Holder<BTreeSet<bool>>) -> usize { h.x.len() }
pub fn bset_own_a_iter_map_x_k_sum_i64_in_5184(h: &Holder<BTreeSet<Own>>) -> i64 { h.x.iter().map(|x| x.n).sum::<i64>() }
pub fn bset_tup_a_iter_any_x_p_in_5194(h: &Holder<BTreeSet<(i32, String)>>) -> bool { h.x.iter().any(|x| x.0 > 1) }
pub fn bset_rc_a_get_0_5204<'a>(a: &'a BTreeSet<Rc<Own>>) -> Option<&'a Rc<Own>> { a.get(&Rc::new(Own::new(3, "c"))) }
pub fn bset_usize_a_is_subset_btreeset_from_0__here_5214(_n: i32) -> (bool, BTreeSet<usize>) { #[allow(unused_mut)] let mut a: BTreeSet<usize> = BTreeSet::from([3, 1, 2, 1]); let r = { a.is_subset(&BTreeSet::from([3, 2])) }; (r, a) }
pub fn bset_string_a_is_subset_btreeset_from_0__here_5224(_n: i32) -> (bool, BTreeSet<String>) { #[allow(unused_mut)] let mut a: BTreeSet<String> = BTreeSet::from(["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()]); let r = { a.is_subset(&BTreeSet::from(["cc".to_string(), "bé".to_string()])) }; (r, a) }
pub fn bset_kind_a_is_disjoint_btreeset_from__here_5234(_n: i32) -> (bool, BTreeSet<Kind>) { #[allow(unused_mut)] let mut a: BTreeSet<Kind> = BTreeSet::from([Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]); let r = { a.is_disjoint(&BTreeSet::from([Kind::Two(3), Kind::Named { a: 2, b: "b".to_string() }])) }; (r, a) }
pub fn bset_list_a_intersection_btreeset_from_in_5245(h: &Holder<BTreeSet<Vec<i32>>>) -> usize { h.x.intersection(&BTreeSet::from([vec![3, 1], vec![2, 2, 2]])).count() }
pub fn bset_dur_a_union_btreeset_from_0_2_co_in_5255(h: &Holder<BTreeSet<Duration>>) -> usize { h.x.union(&BTreeSet::from([Duration::from_millis(3), Duration::from_millis(2)])).count() }
pub fn bset_u64_a_difference_btreeset_from_0_5265(a: &BTreeSet<u64>) -> usize { a.difference(&BTreeSet::from([3, 2])).count() }
pub fn bset_text_a_difference_btreeset_from_0_5275(a: &BTreeSet<&'static str>) -> usize { a.difference(&BTreeSet::from(["cc", "bé"])).count() }
pub fn bset_u64_a_intersection_btreeset_from_5285(a: &BTreeSet<u64>) -> BTreeSet<u64> { a.intersection(&BTreeSet::from([3, 2])).cloned().collect::<BTreeSet<u64>>() }
pub fn bset_text_a_btreeset_from_0_2_5295(a: &BTreeSet<&'static str>) -> BTreeSet<&'static str> { a & &BTreeSet::from(["cc", "bé"]) }
pub fn bset_odd_a_clone_5305(a: &BTreeSet<Odd>) -> BTreeSet<Odd> { a.clone() }
pub fn bset_list_a_clone_in_5315(h: &Holder<BTreeSet<Vec<i32>>>) -> BTreeSet<Vec<i32>> { h.x.clone() }
pub fn bset_odd_let_mut_n_0_for_x_in_a_n_k_n_in_5325(h: &Holder<BTreeSet<Odd>>) -> i64 { { let mut n = 0; for x in (&h.x) { n += x.0 as i64; } n } }
pub fn bset_boxed_a_insert_2_in_5335(h: &mut Holder<BTreeSet<Box<Own>>>) -> bool { h.x.insert(Box::new(Own::new(2, "b"))) }
pub fn bset_i32_a_insert_0_in_5345(h: &mut Holder<BTreeSet<i32>>) -> bool { h.x.insert(3) }
pub fn bset_bool_a_remove_2_5355(a: &mut BTreeSet<bool>) -> bool { a.remove(&true) }
pub fn bset_own_a_remove_2_5365(a: &mut BTreeSet<Own>) -> bool { a.remove(&Own::new(2, "b")) }
pub fn bset_tup_a_take_2_here_5376(_n: i32) -> (Option<(i32, String)>, BTreeSet<(i32, String)>) { #[allow(unused_mut)] let mut a: BTreeSet<(i32, String)> = BTreeSet::from([(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]); let r = { a.take(&(2, "b".to_string())) }; (r, a) }
pub fn bset_rc_a_retain_x_p_here_5386(_n: i32) -> ((), BTreeSet<Rc<Own>>) { #[allow(unused_mut)] let mut a: BTreeSet<Rc<Own>> = BTreeSet::from([Rc::new(Own::new(3, "c")), Rc::new(Own::new(1, "a")), Rc::new(Own::new(2, "b")), Rc::new(Own::new(1, "a"))]); let r = { a.retain(|x| x.n > 1); }; (r, a) }
pub fn bset_u8_a_extend_0_2_5396(a: &mut BTreeSet<u8>) { a.extend([3, 2]); }
pub fn bset_bool_a_extend_0_2_in_5406(h: &mut Holder<BTreeSet<bool>>) { h.x.extend([true, true]); }
pub fn bset_pair_a_replace_2_5416(a: &mut BTreeSet<Pair>) -> Option<Pair> { a.replace(Pair(2, 2)) }
pub fn bset_opt_a_clear_5426(a: &mut BTreeSet<Option<String>>) { a.clear(); }
pub fn bset_arr_if_a_insert_1_a_clear_5436(a: &mut BTreeSet<[u8; 2]>) { if a.insert([1, 0]) { a.clear(); } }
pub fn bset_u8_a_into_iter_map_x_let_x_x_k__here_5446(_n: i32) -> i64 { #[allow(unused_mut)] let mut a: BTreeSet<u8> = BTreeSet::from([3, 1, 2, 1]); a.into_iter().map(|x| {let x = &x; *x as i64}).sum::<i64>() }
pub fn bset_text_a_into_iter_filter_x_p_count_5456(a: BTreeSet<&'static str>) -> usize { a.into_iter().filter(|x| x.len() > 1).count() }
pub fn bset_odd_a_btreeset_from_0_2_5466(a: BTreeSet<Odd>) -> bool { a == BTreeSet::from([Odd(3), Odd(2)]) }
pub fn bset_rc_a_first_in_5476<'a>(h: &'a Holder<BTreeSet<Rc<Own>>>) -> Option<&'a Rc<Own>> { h.x.first() }
pub fn bset_usize_a_first_in_5486<'a>(h: &'a Holder<BTreeSet<usize>>) -> Option<&'a usize> { h.x.first() }
pub fn bset_own_a_last_5496<'a>(a: &'a BTreeSet<Own>) -> Option<&'a Own> { a.last() }
pub fn bset_opt_a_iter_collect_vec_5506<'a>(a: &'a BTreeSet<Option<String>>) -> Vec<&'a Option<String>> { a.iter().collect::<Vec<_>>() }
pub fn bset_dur_a_iter_collect_vec_in_5516<'a>(h: &'a Holder<BTreeSet<Duration>>) -> Vec<&'a Duration> { h.x.iter().collect::<Vec<_>>() }
pub fn bset_char_a_range_1_next_5526<'a>(a: &'a BTreeSet<char>) -> Option<&'a char> { a.range('a'..).next() }
pub fn bset_kind_a_range_1_next_5536<'a>(a: &'a BTreeSet<Kind>) -> Option<&'a Kind> { a.range(Kind::One..).next() }
pub fn bset_boxed_a_iter_next_back_in_5546<'a>(h: &'a Holder<BTreeSet<Box<Own>>>) -> Option<&'a Box<Own>> { h.x.iter().next_back() }
pub fn bset_u8_a_iter_next_back_in_5556<'a>(h: &'a Holder<BTreeSet<u8>>) -> Option<&'a u8> { h.x.iter().next_back() }
pub fn bset_char_a_pop_first_in_5566(h: &mut Holder<BTreeSet<char>>) -> Option<char> { h.x.pop_first() }
pub fn bset_pair_a_pop_first_here_5576(_n: i32) -> (Option<Pair>, BTreeSet<Pair>) { #[allow(unused_mut)] let mut a: BTreeSet<Pair> = BTreeSet::from([Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]); let r = { a.pop_first() }; (r, a) }
pub fn bset_opt_a_pop_last_here_5586(_n: i32) -> (Option<Option<String>>, BTreeSet<Option<String>>) { #[allow(unused_mut)] let mut a: BTreeSet<Option<String>> = BTreeSet::from([Some("c".to_string()), None, Some("b".to_string()), None]); let r = { a.pop_last() }; (r, a) }
pub fn bset_rc_a_pop_last_in_5596(h: &mut Holder<BTreeSet<Rc<Own>>>) -> Option<Rc<Own>> { h.x.pop_last() }
pub fn bset_u8_a_into_iter_collect_vec_5606(a: BTreeSet<u8>) -> Vec<u8> { a.into_iter().collect::<Vec<_>>() }
pub fn bset_string_a_into_iter_collect_vec_here_5616(_n: i32) -> Vec<String> { #[allow(unused_mut)] let mut a: BTreeSet<String> = BTreeSet::from(["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()]); a.into_iter().collect::<Vec<_>>() }
pub fn box_kind_let_x_a_k_5626(a: &Box<Kind>) -> i64 { { let x = &**a; x.size() } }
pub fn box_opt_a_in_5636<'a>(h: &'a Holder<Box<Option<String>>>) -> &'a Option<String> { &**(&h.x) }
pub fn box_u64_a_0_5646(a: &Box<u64>) -> bool { **a == 3 }
pub fn box_dur_a_clone_5656(a: &Box<Duration>) -> Duration { (**a).clone() }
pub fn box_u64_a_clone_5666(a: &Box<u64>) -> Box<u64> { a.clone() }
pub fn box_i32_format_a_5676(a: &Box<i32>) -> String { format!("{a}") }
pub fn box_pair_format_a_5690(a: &Box<Pair>) -> String { format!("{a:?}") }
pub fn box_tup_a_cmp_box_new_1_in_5702(h: &Holder<Box<(i32, String)>>) -> Ordering { h.x.cmp(&Box::new((1, "a".to_string()))) }
pub fn box_bool_a_in_5712(h: &Holder<Box<bool>>) -> bool { **(&h.x) }
pub fn box_string_a_here_5722(_n: i32) -> Box<String> { #[allow(unused_mut)] let mut a: Box<String> = Box::new("cc".to_string()); a }
pub fn box_tup_vec_a_5732(a: Box<(i32, String)>) -> Vec<Box<(i32, String)>> { vec![a] }
pub fn box_text_some_a_5742(a: Box<&'static str>) -> Option<Box<&'static str>> { Some(a) }
pub fn rc_tup_let_x_a_k_in_5752(h: &Holder<Rc<(i32, String)>>) -> i64 { { let x = &**(&h.x); x.0 as i64 } }
pub fn rc_text_a_as_ref_in_5762<'a>(h: &'a Holder<Rc<&'static str>>) -> &'a &'static str { h.x.as_ref() }
pub fn rc_own_a_0_here_5772(_n: i32) -> (bool, Rc<Own>) { let mut v: Rc<Own> = Rc::new(Own::new(3, "c")); let r = { let a = &v; **a == Own::new(3, "c") }; (r, v) }
pub fn rc_own_a_clone_here_5782(_n: i32) -> (Own, Rc<Own>) { let mut v: Rc<Own> = Rc::new(Own::new(3, "c")); let r = { let a = &v; (**a).clone() }; (r, v) }
pub fn rc_tup_a_clone_here_5792(_n: i32) -> (Rc<(i32, String)>, Rc<(i32, String)>) { #[allow(unused_mut)] let mut a: Rc<(i32, String)> = Rc::new((3, "c".to_string())); let r = { a.clone() }; (r, a) }
pub fn rc_string_format_a_5804(a: &Rc<String>) -> String { format!("{a}") }
pub fn rc_list_a_cmp_rc_new_1_here_5818(_n: i32) -> (Ordering, Rc<Vec<i32>>) { #[allow(unused_mut)] let mut a: Rc<Vec<i32>> = Rc::new(vec![3, 1]); let r = { a.cmp(&Rc::new(vec![1])) }; (r, a) }
pub fn rc_pair_a_5828(a: &Rc<Pair>) -> Pair { **a }
pub fn rc_string_a_5838(a: Rc<String>) -> Rc<String> { a }
pub fn rc_tup_let_x_a_k_here_5848(_n: i32) -> i64 { #[allow(unused_mut)] let mut a: Rc<(i32, String)> = Rc::new((3, "c".to_string())); { let x = &*a; x.0 as i64 } }
pub fn rc_text_some_a_5858(a: Rc<&'static str>) -> Option<Rc<&'static str>> { Some(a) }
pub fn arc_opt_let_x_a_k_here_5868(_n: i32) -> (i64, Arc<Option<String>>) { let mut v: Arc<Option<String>> = Arc::new(Some("c".to_string())); let r = { let a = &v; { let x = &**a; x.iter().count() as i64 } }; (r, v) }
pub fn arc_text_a_5878<'a>(a: &'a Arc<&'static str>) -> &'a &'static str { &**a }
pub fn arc_kind_a_0_here_5888(_n: i32) -> (bool, Arc<Kind>) { let mut v: Arc<Kind> = Arc::new(Kind::Two(3)); let r = { let a = &v; **a == Kind::Two(3) }; (r, v) }
pub fn arc_list_a_clone_here_5898(_n: i32) -> (Vec<i32>, Arc<Vec<i32>>) { let mut v: Arc<Vec<i32>> = Arc::new(vec![3, 1]); let r = { let a = &v; (**a).clone() }; (r, v) }
pub fn arc_dur_a_clone_here_5908(_n: i32) -> (Arc<Duration>, Arc<Duration>) { #[allow(unused_mut)] let mut a: Arc<Duration> = Arc::new(Duration::from_millis(3)); let r = { a.clone() }; (r, a) }
pub fn arc_text_format_a_here_5918(_n: i32) -> (String, Arc<&'static str>) { let mut v: Arc<&'static str> = Arc::new("cc"); let r = { let a = &v; format!("{a}") }; (r, v) }
pub fn arc_i32_format_a_here_5932(_n: i32) -> (String, Arc<i32>) { let mut v: Arc<i32> = Arc::new(3); let r = { let a = &v; format!("{a:?}") }; (r, v) }
pub fn arc_usize_a_cmp_arc_new_1_5944(a: &Arc<usize>) -> Ordering { a.cmp(&Arc::new(1)) }
pub fn arc_u64_a_5954(a: &Arc<u64>) -> u64 { **a }
pub fn arc_pair_let_x_a_k_5964(a: Arc<Pair>) -> i64 { { let x = &*a; x.0 as i64 } }
pub fn arc_own_vec_a_5974(a: Arc<Own>) -> Vec<Arc<Own>> { vec![a] }
pub fn box_opt_a_5984(a: Box<Option<String>>) -> Option<String> { *a }
pub fn box_kind_let_x_a_some_x_5994(a: Box<Kind>) -> Option<Kind> { { let x = *a; Some(x) } }
pub fn box_boxed_let_x_a_some_x_here_6004(_n: i32) -> Option<Box<Own>> { #[allow(unused_mut)] let mut a: Box<Box<Own>> = Box::new(Box::new(Own::new(3, "c"))); { let x = *a; Some(x) } }
pub fn box_text_a_1_in_6014(h: &mut Holder<Box<&'static str>>) { **(&mut h.x) = "a"; }
pub fn box_tup_std_mem_replace_mut_a_1_in_6024(h: &mut Holder<Box<(i32, String)>>) -> (i32, String) { std::mem::replace(&mut **(&mut h.x), (1, "a".to_string())) }
pub fn box_string_a_box_new_2_in_6034(h: &mut Holder<Box<String>>) { *(&mut h.x) = Box::new("bé".to_string()); }
pub fn rc_pair_rc_ptr_eq_a_a_clone_6044(a: &Rc<Pair>) -> bool { Rc::ptr_eq(a, &a.clone()) }
pub fn rc_i32_rc_downgrade_a_upgrade_is_so_here_6054(_n: i32) -> (bool, Rc<i32>) { let mut v: Rc<i32> = Rc::new(3); let r = { let a = &v; Rc::downgrade(a).upgrade().is_some() }; (r, v) }
pub fn rc_pair_rc_into_inner_a_6064(a: Rc<Pair>) -> Option<Pair> { Rc::into_inner(a) }
pub fn rc_i32_rc_get_mut_a_unwrap_1_here_6074(_n: i32) -> ((), Rc<i32>) { let mut v: Rc<i32> = Rc::new(3); let r = { let a = &mut v; *Rc::get_mut(a).unwrap() = 1; }; (r, v) }
pub fn rc_char_rc_make_mut_a_1_here_6084(_n: i32) -> ((), Rc<char>) { let mut v: Rc<char> = Rc::new('c'); let r = { let a = &mut v; *Rc::make_mut(a) = 'a'; }; (r, v) }
pub fn arc_kind_arc_ptr_eq_a_arc_clone_a_here_6094(_n: i32) -> (bool, Arc<Kind>) { let mut v: Arc<Kind> = Arc::new(Kind::Two(3)); let r = { let a = &v; Arc::ptr_eq(a, &Arc::clone(a)) }; (r, v) }
pub fn arc_own_arc_make_mut_a_1_6104(a: &mut Arc<Own>) { *Arc::make_mut(a) = Own::new(1, "a"); }
pub fn arc_i32_arc_try_unwrap_a_ok_6114(a: Arc<i32>) -> Option<i32> { Arc::try_unwrap(a).ok() }
pub fn cell_pair_let_x_a_borrow_k_6124(a: &RefCell<Pair>) -> i64 { { let x = &*a.borrow(); x.0 as i64 } }
pub fn cell_i32_a_borrow_mut_1_6134(a: &RefCell<i32>) { *a.borrow_mut() = 1; }
pub fn cell_kind_std_mem_replace_mut_a_borrow_6144(a: &RefCell<Kind>) -> Kind { std::mem::replace(&mut *a.borrow_mut(), Kind::One) }
pub fn cell_odd_a_borrow_clone_6154(a: &RefCell<Odd>) -> Odd { a.borrow().clone() }
pub fn cell_rc_a_borrow_0_6164(a: &RefCell<Rc<Own>>) -> bool { *a.borrow() == Rc::new(Own::new(3, "c")) }
pub fn cell_char_std_mem_take_mut_a_borrow_mu_6174(a: &RefCell<char>) -> char { std::mem::take(&mut *a.borrow_mut()) }
pub fn cell_opt_let_mut_g_a_borrow_mut_g_2_l_6184(a: &RefCell<Option<String>>) -> i64 { { { let mut g = a.borrow_mut(); *g = Some("b".to_string()); } let g = a.borrow(); let x = &*g; x.iter().count() as i64 } }
pub fn cell_u8_a_borrow_mut_2_6194(a: &RefCell<u8>) { *a.borrow_mut() += 2; }
pub fn rcell_own_let_x_a_borrow_k_6204(a: &Rc<RefCell<Own>>) -> i64 { { let x = &*a.borrow(); x.n } }
pub fn rcell_pair_a_borrow_mut_1_6214(a: &Rc<RefCell<Pair>>) { *a.borrow_mut() = Pair(1, 2); }
pub fn rcell_i32_std_mem_replace_mut_a_borrow_6224(a: &Rc<RefCell<i32>>) -> i32 { std::mem::replace(&mut *a.borrow_mut(), 1) }
pub fn rcell_boxed_a_borrow_clone_6234(a: &Rc<RefCell<Box<Own>>>) -> Box<Own> { a.borrow().clone() }
pub fn rcell_u8_a_borrow_0_6244(a: &Rc<RefCell<u8>>) -> bool { *a.borrow() == 3 }
pub fn rcell_pair_std_mem_take_mut_a_borrow_mu_here_6254(_n: i32) -> (Pair, Rc<RefCell<Pair>>) { let mut v: Rc<RefCell<Pair>> = Rc::new(RefCell::new(Pair(3, 1))); let r = { let a = &v; std::mem::take(&mut *a.borrow_mut()) }; (r, v) }
pub fn rcell_kind_let_mut_g_a_borrow_mut_g_2_l_here_6264(_n: i32) -> (i64, Rc<RefCell<Kind>>) { #[allow(unused_mut)] let mut a: Rc<RefCell<Kind>> = Rc::new(RefCell::new(Kind::Two(3))); let r = { { { let mut g = a.borrow_mut(); *g = Kind::Named { a: 2, b: "b".to_string() }; } let g = a.borrow(); let x = &*g; x.size() } }; (r, a) }
pub fn rcell_u8_a_borrow_mut_2_in_6275(h: &Holder<Rc<RefCell<u8>>>) { *h.x.borrow_mut() += 2; }
pub fn mutex_opt_let_x_a_lock_unwrap_k_in_6285(h: &Holder<Mutex<Option<String>>>) -> i64 { { let x = &*h.x.lock().unwrap(); x.iter().count() as i64 } }
pub fn mutex_own_a_lock_unwrap_1_in_6295(h: &Holder<Mutex<Own>>) { *h.x.lock().unwrap() = Own::new(1, "a"); }
pub fn mutex_pair_std_mem_replace_mut_a_lock_u_in_6305(h: &Holder<Mutex<Pair>>) -> Pair { std::mem::replace(&mut *h.x.lock().unwrap(), Pair(1, 2)) }
pub fn mutex_i32_a_lock_unwrap_clone_in_6315(h: &Holder<Mutex<i32>>) -> i32 { h.x.lock().unwrap().clone() }
pub fn mutex_bool_a_lock_unwrap_0_in_6325(h: &Holder<Mutex<bool>>) -> bool { *h.x.lock().unwrap() == true }
pub fn mutex_opt_std_mem_take_mut_a_lock_unwr_in_6335(h: &Holder<Mutex<Option<String>>>) -> Option<String> { std::mem::take(&mut *h.x.lock().unwrap()) }
pub fn mutex_i32_let_mut_g_a_lock_unwrap_g_2__in_6345(h: &Holder<Mutex<i32>>) -> i64 { { { let mut g = h.x.lock().unwrap(); *g = 2; } let g = h.x.lock().unwrap(); let x = &*g; *x as i64 } }
pub fn mutex_u8_a_lock_unwrap_2_in_6355(h: &Holder<Mutex<u8>>) { *h.x.lock().unwrap() += 2; }
pub fn cell_kind_a_replace_1_in_6365(h: &Holder<RefCell<Kind>>) -> Kind { h.x.replace(Kind::One) }
pub fn cell_rc_a_take_6375(a: &RefCell<Rc<Own>>) -> Rc<Own> { a.take() }
pub fn cell_i32_a_swap_refcell_new_2_here_6385(_n: i32) -> ((), RefCell<i32>) { #[allow(unused_mut)] let mut a: RefCell<i32> = RefCell::new(3); let r = { a.swap(&RefCell::new(2)); }; (r, a) }
pub fn cell_pair_a_get_mut_1_6395(a: &mut RefCell<Pair>) { *a.get_mut() = Pair(1, 2); }
pub fn mutex_string_a_into_inner_unwrap_6405(a: Mutex<String>) -> String { a.into_inner().unwrap() }
pub fn optbox_pair_a_as_ref_map_x_let_x_x_k_6415(a: &Option<Box<Pair>>) -> Option<i64> { a.as_ref().map(|x| {let x = &**x; x.0 as i64}) }
pub fn optbox_i32_a_as_deref_map_x_k_6425(a: &Option<Box<i32>>) -> Option<i64> { a.as_deref().map(|x| *x as i64) }
pub fn optbox_kind_a_as_deref_in_6435<'a>(h: &'a Holder<Option<Box<Kind>>>) -> Option<&'a Kind> { h.x.as_deref() }
pub fn optbox_boxed_if_let_some_x_a_let_x_x_k_el_6445(a: &Option<Box<Box<Own>>>) -> i64 { if let Some(x) = a { let x = &**x; x.n } else { 0 } }
pub fn optbox_text_match_a_some_b_let_x_b_as_re_6455(a: &Option<Box<&'static str>>) -> i64 { match a { Some(b) => { let x = b.as_ref(); x.len() as i64 } None => 0 } }
pub fn optbox_tup_a_take_map_x_x_6465(a: &mut Option<Box<(i32, String)>>) -> Option<(i32, String)> { a.take().map(|x| *x) }
pub fn optbox_string_if_let_some_x_a_as_mut_x_1_6475(a: &mut Option<Box<String>>) { if let Some(x) = a.as_mut() { **x = "a".to_string(); } }
pub fn optbox_f64_if_let_some_x_a_x_1_6485(a: &mut Option<Box<f64>>) { if let Some(x) = a { **x = 1.0; } }
pub fn optbox_boxed_if_let_some_x_a_as_deref_mut_6495(a: &mut Option<Box<Box<Own>>>) { if let Some(x) = a.as_deref_mut() { *x = Box::new(Own::new(1, "a")); } }
pub fn optbox_text_a_some_box_new_1_6505(a: &mut Option<Box<&'static str>>) { *a = Some(Box::new("a")); }
pub fn optbox_tup_a_none_6515(a: &mut Option<Box<(i32, String)>>) { *a = None; }
pub fn optbox_own_a_unwrap_6525(a: Option<Box<Own>>) -> Own { *a.unwrap() }
pub fn vecopt_tup_a_iter_flatten_count_in_6535(h: &Holder<Vec<Option<(i32, String)>>>) -> usize { h.x.iter().flatten().count() }
pub fn vecopt_string_a_iter_flatten_map_x_k_sum_i_in_6545(h: &Holder<Vec<Option<String>>>) -> i64 { h.x.iter().flatten().map(|x| x.len() as i64).sum::<i64>() }
pub fn vecopt_f64_a_iter_filter_x_x_is_none_co_in_6555(h: &Holder<Vec<Option<f64>>>) -> usize { h.x.iter().filter(|x| x.is_none()).count() }
pub fn vecopt_boxed_a_0_is_some_in_6565(h: &Holder<Vec<Option<Box<Own>>>>) -> bool { h.x[0].is_some() }
pub fn vecopt_kind_a_2_as_ref_6575<'a>(a: &'a Vec<Option<Kind>>) -> Option<&'a Kind> { a[2].as_ref() }
pub fn vecopt_opt_match_a_1_some_x_k_none_1_in_6585(h: &Holder<Vec<Option<Option<String>>>>) -> i64 { match &h.x[1] { Some(x) => x.iter().count() as i64, None => -1 } }
pub fn vecopt_f64_a_iter_cloned_collect_option_in_6595(h: &Holder<Vec<Option<f64>>>) -> bool { h.x.iter().cloned().collect::<Option<Vec<f64>>>().is_none() }
pub fn vecopt_own_a_0_clone_6605(a: &Vec<Option<Own>>) -> Option<Own> { a[0].clone() }
pub fn vecopt_text_a_0_take_6615(a: &mut Vec<Option<&'static str>>) -> Option<&'static str> { a[0].take() }
pub fn vecopt_tup_a_1_some_2_here_6625(_n: i32) -> ((), Vec<Option<(i32, String)>>) { #[allow(unused_mut)] let mut a: Vec<Option<(i32, String)>> = vec![Some((3, "c".to_string())), None, Some((1, "a".to_string()))]; let r = { a[1] = Some((2, "b".to_string())); }; (r, a) }
pub fn vecopt_string_a_0_none_here_6635(_n: i32) -> ((), Vec<Option<String>>) { #[allow(unused_mut)] let mut a: Vec<Option<String>> = vec![Some("cc".to_string()), None, Some("a".to_string())]; let r = { a[0] = None; }; (r, a) }
pub fn vecopt_f64_if_let_some_x_mut_a_0_x_1_here_6645(_n: i32) -> ((), Vec<Option<f64>>) { #[allow(unused_mut)] let mut a: Vec<Option<f64>> = vec![Some(3.5), None, Some(1.0)]; let r = { if let Some(x) = &mut a[0] { *x = 1.0; } }; (r, a) }
pub fn vecopt_boxed_if_let_some_some_x_a_get_mut_here_6655(_n: i32) -> ((), Vec<Option<Box<Own>>>) { #[allow(unused_mut)] let mut a: Vec<Option<Box<Own>>> = vec![Some(Box::new(Own::new(3, "c"))), None, Some(Box::new(Own::new(1, "a")))]; let r = { if let Some(Some(x)) = a.get_mut(2) { *x = Box::new(Own::new(3, "c")); } }; (r, a) }
pub fn vecopt_text_for_x_in_a_iter_mut_flatten__here_6665(_n: i32) -> ((), Vec<Option<&'static str>>) { #[allow(unused_mut)] let mut a: Vec<Option<&'static str>> = vec![Some("cc"), None, Some("a")]; let r = { for x in a.iter_mut().flatten() { *x = "a"; } }; (r, a) }
pub fn vecopt_tup_a_2_as_mut_map_x_x_0_is_some_here_6675(_n: i32) -> (bool, Vec<Option<(i32, String)>>) { #[allow(unused_mut)] let mut a: Vec<Option<(i32, String)>> = vec![Some((3, "c".to_string())), None, Some((1, "a".to_string()))]; let r = { a[2].as_mut().map(|x| *x = (3, "c".to_string())).is_some() }; (r, a) }
pub fn vecopt_string_a_iter_mut_find_x_x_is_none__here_6685(_n: i32) -> (bool, Vec<Option<String>>) { #[allow(unused_mut)] let mut a: Vec<Option<String>> = vec![Some("cc".to_string()), None, Some("a".to_string())]; let r = { a.iter_mut().find(|x| x.is_none()).map(|x| *x = Some("a".to_string())).is_some() }; (r, a) }
pub fn vecopt_pair_a_into_iter_collect_option_v_here_6695(_n: i32) -> Option<Vec<Pair>> { #[allow(unused_mut)] let mut a: Vec<Option<Pair>> = vec![Some(Pair(3, 1)), None, Some(Pair(1, 2))]; a.into_iter().collect::<Option<Vec<_>>>() }
pub fn vecopt_own_a_into_iter_filter_map_x_x_l_here_6705(_n: i32) -> Option<Own> { #[allow(unused_mut)] let mut a: Vec<Option<Own>> = vec![Some(Own::new(3, "c")), None, Some(Own::new(1, "a"))]; a.into_iter().filter_map(|x| x).last() }
pub fn vecvec_tup_a_iter_map_r_r_len_collect_v_here_6715(_n: i32) -> (Vec<usize>, Vec<Vec<(i32, String)>>) { #[allow(unused_mut)] let mut a: Vec<Vec<(i32, String)>> = vec![vec![(3, "c".to_string()), (1, "a".to_string())], vec![], vec![(2, "b".to_string())]]; let r = { a.iter().map(|r| r.len()).collect::<Vec<_>>() }; (r, a) }
pub fn vecvec_string_a_iter_flatten_map_x_k_sum_i_here_6725(_n: i32) -> (i64, Vec<Vec<String>>) { #[allow(unused_mut)] let mut a: Vec<Vec<String>> = vec![vec!["cc".to_string(), "a".to_string()], vec![], vec!["bé".to_string()]]; let r = { a.iter().flatten().map(|x| x.len() as i64).sum::<i64>() }; (r, a) }
pub fn vecvec_tup_a_2_first_6735<'a>(a: &'a Vec<Vec<(i32, String)>>) -> Option<&'a (i32, String)> { a[2].first() }
pub fn vecvec_own_a_iter_flat_map_r_r_iter_cou_6745(a: &Vec<Vec<Own>>) -> usize { a.iter().flat_map(|r| r.iter()).count() }
pub fn vecvec_pair_a_iter_any_r_r_is_empty_6755(a: &Vec<Vec<Pair>>) -> bool { a.iter().any(|r| r.is_empty()) }
pub fn vecvec_odd_a_concat_6765(a: &Vec<Vec<Odd>>) -> Vec<Odd> { a.concat() }
pub fn vecvec_boxed_a_0_clone_6775(a: &Vec<Vec<Box<Own>>>) -> Vec<Box<Own>> { a[0].clone() }
pub fn vecvec_own_a_0_contains_1_6785(a: &Vec<Vec<Own>>) -> bool { a[0].contains(&Own::new(1, "a")) }
pub fn vecvec_i32_let_mut_n_0_for_r_in_a_for_x_6795(a: &Vec<Vec<i32>>) -> i64 { { let mut n = 0; for r in a { for x in r { n = n * 2 + *x as i64; } } n } }
pub fn vecvec_kind_a_0_push_2_6805(a: &mut Vec<Vec<Kind>>) { a[0].push(Kind::Named { a: 2, b: "b".to_string() }); }
pub fn vecvec_opt_a_1_extend_0_1_here_6816(_n: i32) -> ((), Vec<Vec<Option<String>>>) { #[allow(unused_mut)] let mut a: Vec<Vec<Option<String>>> = vec![vec![Some("c".to_string()), None], vec![], vec![Some("b".to_string())]]; let r = { a[1].extend([Some("c".to_string()), None]); }; (r, a) }
pub fn vecvec_text_for_r_in_a_iter_mut_r_push_1_6826(a: &mut Vec<Vec<&'static str>>) { for r in a.iter_mut() { r.push("a"); } }
pub fn vecvec_tup_a_0_swap_0_1_6836(a: &mut Vec<Vec<(i32, String)>>) { a[0].swap(0, 1); }
pub fn vecvec_string_a_swap_0_2_in_6846(h: &mut Holder<Vec<Vec<String>>>) { h.x.swap(0, 2); }
pub fn vecvec_pair_a_push_vec_0_6856(a: &mut Vec<Vec<Pair>>) { a.push(vec![Pair(3, 1)]); }
pub fn vecvec_i32_a_last_mut_unwrap_push_1_in_6866(h: &mut Holder<Vec<Vec<i32>>>) { h.x.last_mut().unwrap().push(1); }
pub fn vecvec_kind_a_remove_0_in_6876(h: &mut Holder<Vec<Vec<Kind>>>) -> Vec<Kind> { h.x.remove(0) }
pub fn vecvec_boxed_std_mem_take_mut_a_0_6886(a: &mut Vec<Vec<Box<Own>>>) -> Vec<Box<Own>> { std::mem::take(&mut a[0]) }
pub fn vecvec_text_let_r_mut_a_0_r_reverse_r_pu_here_6896(_n: i32) -> (usize, Vec<Vec<&'static str>>) { #[allow(unused_mut)] let mut a: Vec<Vec<&'static str>> = vec![vec!["cc", "a"], vec![], vec!["bé"]]; let r = { { let r = &mut a[0]; r.reverse(); r.push("cc"); r.len() } }; (r, a) }
pub fn vecvec_opt_a_into_iter_map_r_r_len_sum__here_6906(_n: i32) -> usize { #[allow(unused_mut)] let mut a: Vec<Vec<Option<String>>> = vec![vec![Some("c".to_string()), None], vec![], vec![Some("b".to_string())]]; a.into_iter().map(|r| r.len()).sum::<usize>() }
pub fn vecvec_kind_a_into_iter_next_unwrap_here_6916(_n: i32) -> Vec<Kind> { #[allow(unused_mut)] let mut a: Vec<Vec<Kind>> = vec![vec![Kind::Two(3), Kind::One], vec![], vec![Kind::Named { a: 2, b: "b".to_string() }]]; a.into_iter().next().unwrap() }
pub fn one_boxed_let_x_a_k_in_6928(h: &Holder<Box<Own>>) -> i64 { { let x = (&h.x); x.n } }
pub fn one_kind_let_x_a_k_6941(a: &Kind) -> i64 { { let x = a; x.size() } }
pub fn one_i32_let_x_a_p_in_6956(h: &Holder<i32>) -> bool { { let x = (&h.x); *x > 1 } }
pub fn one_f64_let_x_a_p_6969(a: &f64) -> bool { { let x = a; *x > 1.0 } }
pub fn one_i32_a_clone_here_6980(_n: i32) -> (i32, i32) { #[allow(unused_mut)] let mut a: i32 = 3; let r = { a.clone() }; (r, a) }
pub fn one_u64_a_clone_in_6990(h: &Holder<u64>) -> u64 { h.x.clone() }
pub fn one_string_a_clone_7000(a: &String) -> String { a.clone() }
pub fn one_pair_a_clone_in_7010(h: &Holder<Pair>) -> Pair { h.x.clone() }
pub fn one_opt_a_clone_here_7021(_n: i32) -> (Option<String>, Option<String>) { #[allow(unused_mut)] let mut a: Option<String> = Some("c".to_string()); let r = { a.clone() }; (r, a) }
pub fn one_kind_a_0_7032(a: &Kind) -> bool { *a == Kind::Two(3) }
pub fn one_list_a_0_7042(a: &Vec<i32>) -> bool { *a == vec![3, 1] }
pub fn one_arr_a_0_here_7052(_n: i32) -> (bool, [u8; 2]) { let mut v: [u8; 2] = [3, 1]; let r = { let a = &v; *a == [3, 1] }; (r, v) }
pub fn one_u8_a_0_in_7062(h: &Holder<u8>) -> bool { *(&h.x) == 3 }
pub fn one_bool_a_0_7072(a: &bool) -> bool { *a == true }
pub fn one_text_a_0_here_7082(_n: i32) -> (bool, &'static str) { let mut v: &'static str = "cc"; let r = { let a = &v; *a == "cc" }; (r, v) }
pub fn one_tup_a_eq_1_7092(a: &(i32, String)) -> bool { a.eq(&(1, "a".to_string())) }
pub fn one_boxed_a_eq_1_in_7102(h: &Holder<Box<Own>>) -> bool { h.x.eq(&Box::new(Own::new(1, "a"))) }
pub fn one_i32_a_eq_1_7112(a: &i32) -> bool { a.eq(&1) }
pub fn one_u64_a_eq_1_here_7122(_n: i32) -> (bool, u64) { #[allow(unused_mut)] let mut a: u64 = 3; let r = { a.eq(&18446744073709551615) }; (r, a) }
pub fn one_char_a_eq_1_in_7132(h: &Holder<char>) -> bool { h.x.eq(&'a') }
pub fn one_pair_a_eq_1_in_7144(h: &Holder<Pair>) -> bool { h.x.eq(&Pair(1, 2)) }
pub fn one_list_a_2_in_7154(h: &Holder<Vec<i32>>) -> bool { *(&h.x) != vec![2, 2, 2] }
pub fn one_dur_a_2_7164(a: &Duration) -> bool { *a != Duration::from_millis(2) }
pub fn one_usize_a_2_here_7174(_n: i32) -> (bool, usize) { let mut v: usize = 3; let r = { let a = &v; *a != 2 }; (r, v) }
pub fn one_bool_a_2_in_7184(h: &Holder<bool>) -> bool { *(&h.x) != true }
pub fn one_own_a_2_7194(a: &Own) -> bool { *a != Own::new(2, "b") }
pub fn one_odd_a_2_in_7205(h: &Holder<Odd>) -> bool { *(&h.x) != Odd(2) }
pub fn one_string_a_cmp_2_in_7215(h: &Holder<String>) -> Ordering { h.x.cmp(&"bé".to_string()) }
pub fn one_kind_a_cmp_2_7225(a: &Kind) -> Ordering { a.cmp(&Kind::Named { a: 2, b: "b".to_string() }) }
pub fn one_opt_a_cmp_2_in_7236(h: &Holder<Option<String>>) -> Ordering { h.x.cmp(&Some("b".to_string())) }
pub fn one_arr_a_cmp_2_7246(a: &[u8; 2]) -> Ordering { a.cmp(&[2, 9]) }
pub fn one_u8_a_cmp_2_here_7256(_n: i32) -> (Ordering, u8) { #[allow(unused_mut)] let mut a: u8 = 3; let r = { a.cmp(&2) }; (r, a) }
pub fn one_text_a_2_here_7266(_n: i32) -> (bool, &'static str) { let mut v: &'static str = "cc"; let r = { let a = &v; *a < "bé" }; (r, v) }
pub fn one_odd_a_2_7277(a: &Odd) -> bool { *a < Odd(2) }
pub fn one_list_a_2_here_7287(_n: i32) -> (bool, Vec<i32>) { let mut v: Vec<i32> = vec![3, 1]; let r = { let a = &v; *a < vec![2, 2, 2] }; (r, v) }
pub fn one_arr_a_2_in_7297(h: &Holder<[u8; 2]>) -> bool { *(&h.x) < [2, 9] }
pub fn one_usize_a_2_7307(a: &usize) -> bool { *a < 2 }
pub fn one_bool_a_2_here_7317(_n: i32) -> (bool, bool) { let mut v: bool = true; let r = { let a = &v; *a < true }; (r, v) }
pub fn one_pair_a_partial_cmp_1_here_7327(_n: i32) -> (Option<Ordering>, Pair) { #[allow(unused_mut)] let mut a: Pair = Pair(3, 1); let r = { a.partial_cmp(&Pair(1, 2)) }; (r, a) }
pub fn one_tup_a_partial_cmp_1_in_7337(h: &Holder<(i32, String)>) -> Option<Ordering> { h.x.partial_cmp(&(1, "a".to_string())) }
pub fn one_rc_a_partial_cmp_1_7347(a: &Rc<Own>) -> Option<Ordering> { a.partial_cmp(&Rc::new(Own::new(1, "a"))) }
pub fn one_i32_a_partial_cmp_1_here_7357(_n: i32) -> (Option<Ordering>, i32) { #[allow(unused_mut)] let mut a: i32 = 3; let r = { a.partial_cmp(&1) }; (r, a) }
pub fn one_u64_a_partial_cmp_1_in_7367(h: &Holder<u64>) -> Option<Ordering> { h.x.partial_cmp(&18446744073709551615) }
pub fn one_i32_a_to_string_7377(a: &i32) -> String { a.to_string() }
pub fn one_f64_a_to_string_7387(a: &f64) -> String { a.to_string() }
pub fn one_string_a_to_string_here_7397(_n: i32) -> (String, String) { #[allow(unused_mut)] let mut a: String = "cc".to_string(); let r = { a.to_string() }; (r, a) }
pub fn one_boxed_a_to_string_in_7407(h: &Holder<Box<Own>>) -> String { h.x.to_string() }
pub fn one_i32_format_a_6_a_6_a_6_here_7419(_n: i32) -> (String, i32) { let mut v: i32 = 3; let r = { let a = &v; format!("{a:>6}|{a:<6}|{a:^6}|") }; (r, v) }
pub fn one_bool_format_a_6_a_6_a_6_here_7434(_n: i32) -> (String, bool) { let mut v: bool = true; let r = { let a = &v; format!("{a:>6}|{a:<6}|{a:^6}|") }; (r, v) }
pub fn one_i32_format_a_a_7449(a: &i32) -> String { format!("{a:?} {a:#?}") }
pub fn one_f64_format_a_a_7464(a: &f64) -> String { format!("{a:?} {a:#?}") }
pub fn one_char_a_7477(a: &char) -> char { *a }
pub fn one_arr_a_in_7487(h: &Holder<[u8; 2]>) -> [u8; 2] { *(&h.x) }
pub fn one_usize_a_7497(a: &usize) -> usize { *a }
pub fn one_bool_a_a_7507(a: &bool) -> (bool, bool) { (*a, *a) }
pub fn one_pair_a_a_in_7517(h: &Holder<Pair>) -> (Pair, Pair) { (*(&h.x), *(&h.x)) }
pub fn one_u8_a_a_7527(a: &u8) -> (u8, u8) { (*a, *a) }
pub fn one_u8_vec_a_clone_a_clone_7537(a: &u8) -> Vec<u8> { vec![a.clone(), a.clone()] }
pub fn one_f64_vec_a_clone_a_clone_here_7547(_n: i32) -> (Vec<f64>, f64) { #[allow(unused_mut)] let mut a: f64 = 3.5; let r = { vec![a.clone(), a.clone()] }; (r, a) }
pub fn one_string_vec_a_clone_a_clone_in_7557(h: &Holder<String>) -> Vec<String> { vec![h.x.clone(), h.x.clone()] }
pub fn one_kind_vec_a_clone_a_clone_here_7567(_n: i32) -> (Vec<Kind>, Kind) { #[allow(unused_mut)] let mut a: Kind = Kind::Two(3); let r = { vec![a.clone(), a.clone()] }; (r, a) }
pub fn one_opt_vec_a_clone_a_clone_in_7577(h: &Holder<Option<String>>) -> Vec<Option<String>> { vec![h.x.clone(), h.x.clone()] }
pub fn one_arr_vec_a_clone_a_clone_7587(a: &[u8; 2]) -> Vec<[u8; 2]> { vec![a.clone(), a.clone()] }
pub fn one_u64_vec_a_clone_3_7597(a: &u64) -> Vec<u64> { vec![a.clone(); 3] }
pub fn one_char_vec_a_clone_3_here_7607(_n: i32) -> (Vec<char>, char) { #[allow(unused_mut)] let mut a: char = 'c'; let r = { vec![a.clone(); 3] }; (r, a) }
pub fn one_pair_vec_a_clone_3_7617(a: &Pair) -> Vec<Pair> { vec![a.clone(); 3] }
pub fn one_tup_vec_a_clone_3_here_7627(_n: i32) -> (Vec<(i32, String)>, (i32, String)) { #[allow(unused_mut)] let mut a: (i32, String) = (3, "c".to_string()); let r = { vec![a.clone(); 3] }; (r, a) }
pub fn one_boxed_vec_a_clone_3_in_7637(h: &Holder<Box<Own>>) -> Vec<Box<Own>> { vec![h.x.clone(); 3] }
pub fn one_boxed_some_a_7647<'a>(a: &'a Box<Own>) -> Option<&'a Box<Own>> { Some(a) }
pub fn one_kind_some_a_in_7657<'a>(h: &'a Holder<Kind>) -> Option<&'a Kind> { Some((&h.x)) }
pub fn one_string_1_a_1_7667<'a>(a: &'a String) -> &'a String { (1, a).1 }
pub fn one_pair_1_a_1_7677<'a>(a: &'a Pair) -> &'a Pair { (1, a).1 }
pub fn one_own_a_1_7687(a: &mut Own) { *a = Own::new(1, "a"); }
pub fn one_f64_a_1_in_7697(h: &mut Holder<f64>) { *(&mut h.x) = 1.0; }
pub fn one_boxed_a_1_7707(a: &mut Box<Own>) { *a = Box::new(Own::new(1, "a")); }
pub fn one_kind_std_mem_replace_mut_a_1_7717(a: &mut Kind) -> Kind { std::mem::replace(&mut *a, Kind::One) }
pub fn one_tup_std_mem_replace_mut_a_1_here_7727(_n: i32) -> ((i32, String), (i32, String)) { let mut v: (i32, String) = (3, "c".to_string()); let r = { let a = &mut v; std::mem::replace(&mut *a, (1, "a".to_string())) }; (r, v) }
pub fn one_i32_std_mem_replace_mut_a_1_in_7737(h: &mut Holder<i32>) -> i32 { std::mem::replace(&mut *(&mut h.x), 1) }
pub fn one_pair_std_mem_swap_mut_a_mut_2_7748(a: &mut Pair) { std::mem::swap(&mut *a, &mut Pair(2, 2)); }
pub fn one_boxed_std_mem_swap_mut_a_mut_2_here_7758(_n: i32) -> ((), Box<Own>) { let mut v: Box<Own> = Box::new(Own::new(3, "c")); let r = { let a = &mut v; std::mem::swap(&mut *a, &mut Box::new(Own::new(2, "b"))); }; (r, v) }
pub fn one_own_std_mem_swap_mut_a_mut_2_in_7768(h: &mut Holder<Own>) { std::mem::swap(&mut *(&mut h.x), &mut Own::new(2, "b")); }
pub fn one_usize_std_mem_take_mut_a_in_7778(h: &mut Holder<usize>) -> usize { std::mem::take(&mut *(&mut h.x)) }
pub fn one_char_std_mem_take_mut_a_7788(a: &mut char) -> char { std::mem::take(&mut *a) }
pub fn one_own_std_mem_take_mut_a_in_7798(h: &mut Holder<Own>) -> Own { std::mem::take(&mut *(&mut h.x)) }
pub fn one_tup_std_mem_take_mut_a_7808(a: &mut (i32, String)) -> (i32, String) { std::mem::take(&mut *a) }
pub fn one_boxed_std_mem_take_mut_a_here_7818(_n: i32) -> (Box<Own>, Box<Own>) { let mut v: Box<Own> = Box::new(Own::new(3, "c")); let r = { let a = &mut v; std::mem::take(&mut *a) }; (r, v) }
pub fn one_i32_a_2_7828(a: &mut i32) { *a += 2; }
pub fn one_u8_a_a_2_1_7838(a: &mut u8) { *a = *a * 2 - 1; }
pub fn one_usize_a_clone_from_2_7848(a: &mut usize) { a.clone_from(&2); }
pub fn one_bool_a_clone_from_2_in_7858(h: &mut Holder<bool>) { h.x.clone_from(&true); }
pub fn one_own_a_clone_from_2_7868(a: &mut Own) { a.clone_from(&Own::new(2, "b")); }
pub fn one_odd_a_clone_from_2_in_7879(h: &mut Holder<Odd>) { h.x.clone_from(&Odd(2)); }
pub fn one_boxed_a_clone_from_2_7889(a: &mut Box<Own>) { a.clone_from(&Box::new(Own::new(2, "b"))); }
pub fn one_dur_a_clone_from_2_here_7899(_n: i32) -> ((), Duration) { #[allow(unused_mut)] let mut a: Duration = Duration::from_millis(3); let r = { a.clone_from(&Duration::from_millis(2)); }; (r, a) }
pub fn one_tup_a_7909(a: (i32, String)) -> (i32, String) { a }
pub fn one_own_a_7919(a: Own) -> Own { a }
pub fn one_i32_some_a_7931(a: i32) -> Option<i32> { Some(a) }
pub fn one_pair_a_1_here_7941(_n: i32) -> (Pair, i32) { #[allow(unused_mut)] let mut a: Pair = Pair(3, 1); (a, 1) }
pub fn one_own_a_1_7951(a: Own) -> (Own, i32) { (a, 1) }
pub fn one_boxed_vec_a_7961(a: Box<Own>) -> Vec<Box<Own>> { vec![a] }
pub fn one_kind_vec_a_here_7971(_n: i32) -> Vec<Kind> { #[allow(unused_mut)] let mut a: Kind = Kind::Two(3); vec![a] }
pub fn one_string_box_new_a_7981(a: String) -> Box<String> { Box::new(a) }
pub fn one_pair_box_new_a_here_7991(_n: i32) -> Box<Pair> { #[allow(unused_mut)] let mut a: Pair = Pair(3, 1); Box::new(a) }
pub fn one_text_ok_a_8001(a: &'static str) -> Result<&'static str, String> { Ok(a) }
pub fn one_opt_ok_a_here_8011(_n: i32) -> Result<Option<String>, String> { #[allow(unused_mut)] let mut a: Option<String> = Some("c".to_string()); Ok(a) }
pub fn one_f64_holder_id_1_x_a_name_string__here_8021(_n: i32) -> Holder<f64> { #[allow(unused_mut)] let mut a: f64 = 3.5; Holder { id: 1, x: a, name: String::new() } }
pub fn one_string_let_f_move_a_f_here_8031(_n: i32) -> String { #[allow(unused_mut)] let mut a: String = "cc".to_string(); { let f = move || a; f() } }
pub fn one_tup_let_f_move_a_f_here_8041(_n: i32) -> (i32, String) { #[allow(unused_mut)] let mut a: (i32, String) = (3, "c".to_string()); { let f = move || a; f() } }
pub fn one_kind_let_b_a_b_8051(a: Kind) -> Kind { { let b = a; b } }
pub fn one_boxed_let_b_a_b_8061(a: Box<Own>) -> Box<Own> { { let b = a; b } }
pub fn one_own_a_max_1_8071(a: Own) -> Own { a.max(Own::new(1, "a")) }
pub fn one_opt_a_max_1_8081(a: Option<String>) -> Option<String> { a.max(None) }
pub fn run(t: &mut Told) {
    t.one("c1::kmap_u64_a_get_2_in_4018", || { let mut p0: Holder<HashMap<u64, i32>> = Holder { id: 7, x: HashMap::from([(3, 0), (18446744073709551615, 1), (2, 2), (1, 3)]), name: "h".to_string() }; let r = format!("{:?}", { kmap_u64_a_get_2_in_4018(&p0) }); r });
    t.one("c1::kmap_own_a_get_2_in_4028", || { let mut p0: Holder<HashMap<Own, i32>> = Holder { id: 7, x: HashMap::from([(Own::new(3, "c"), 0), (Own::new(1, "a"), 1), (Own::new(2, "b"), 2), (Own::new(1, "a"), 3)]), name: "h".to_string() }; let r = format!("{:?}", { kmap_own_a_get_2_in_4028(&p0) }); r });
    t.one("c1::kmap_tup_a_contains_key_1_in_4038", || { let mut p0: Holder<HashMap<(i32, String), i32>> = Holder { id: 7, x: HashMap::from([((3, "c".to_string()), 0), ((1, "a".to_string()), 1), ((2, "b".to_string()), 2), ((1, "a".to_string()), 3)]), name: "h".to_string() }; let r = format!("{:?}", { kmap_tup_a_contains_key_1_in_4038(&p0) }); r });
    t.one("c1::kmap_rc_a_contains_key_1_4048", || { let mut p0: HashMap<Rc<Own>, i32> = HashMap::from([(Rc::new(Own::new(3, "c")), 0), (Rc::new(Own::new(1, "a")), 1), (Rc::new(Own::new(2, "b")), 2), (Rc::new(Own::new(1, "a")), 3)]); let r = format!("{:?}", { kmap_rc_a_contains_key_1_4048(&p0) }); r });
    t.one("c1::kmap_u8_a_0_4058", || { let mut p0: HashMap<u8, i32> = HashMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]); let r = format!("{:?}", { kmap_u8_a_0_4058(&p0) }); r });
    t.one("c1::kmap_bool_a_0_here_4068", || { let r = format!("{:?}", { kmap_bool_a_0_here_4068(1) }); r });
    t.one("c1::kmap_text_a_0_in_4078", || { let mut p0: Holder<HashMap<&'static str, i32>> = Holder { id: 7, x: HashMap::from([("cc", 0), ("a", 1), ("bé", 2), ("a", 3)]), name: "h".to_string() }; let r = format!("{:?}", { kmap_text_a_0_in_4078(&p0) }); r });
    t.one("c1::kmap_odd_a_iter_map_x_n_k_n_as_i64_su_in_4088", || { let mut p0: Holder<HashMap<Odd, i32>> = Holder { id: 7, x: HashMap::from([(Odd(3), 0), (Odd(-1), 1), (Odd(2), 2), (Odd(1), 3)]), name: "h".to_string() }; let r = format!("{:?}", { kmap_odd_a_iter_map_x_n_k_n_as_i64_su_in_4088(&p0) }); r });
    t.one("c1::kmap_boxed_a_iter_map_x_n_k_n_as_i64_su_4098", || { let mut p0: HashMap<Box<Own>, i32> = HashMap::from([(Box::new(Own::new(3, "c")), 0), (Box::new(Own::new(1, "a")), 1), (Box::new(Own::new(2, "b")), 2), (Box::new(Own::new(1, "a")), 3)]); let r = format!("{:?}", { kmap_boxed_a_iter_map_x_n_k_n_as_i64_su_4098(&p0) }); r });
    t.one("c1::kmap_i32_a_keys_filter_x_let_x_x_p_co_4108", || { let mut p0: HashMap<i32, i32> = HashMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]); let r = format!("{:?}", { kmap_i32_a_keys_filter_x_let_x_x_p_co_4108(&p0) }); r });
    t.one("c1::kmap_u64_a_keys_filter_x_let_x_x_p_co_here_4118", || { let r = format!("{:?}", { kmap_u64_a_keys_filter_x_let_x_x_p_co_here_4118(1) }); r });
    t.one("c1::kmap_string_a_keys_filter_x_let_x_x_p_co_in_4128", || { let mut p0: Holder<HashMap<String, i32>> = Holder { id: 7, x: HashMap::from([("cc".to_string(), 0), ("a".to_string(), 1), ("bé".to_string(), 2), ("a".to_string(), 3)]), name: "h".to_string() }; let r = format!("{:?}", { kmap_string_a_keys_filter_x_let_x_x_p_co_in_4128(&p0) }); r });
    t.one("c1::kmap_kind_a_values_sum_i32_in_4138", || { let mut p0: Holder<HashMap<Kind, i32>> = Holder { id: 7, x: HashMap::from([(Kind::Two(3), 0), (Kind::One, 1), (Kind::Named { a: 2, b: "b".to_string() }, 2), (Kind::One, 3)]), name: "h".to_string() }; let r = format!("{:?}", { kmap_kind_a_values_sum_i32_in_4138(&p0) }); r });
    t.one("c1::kmap_list_a_values_sum_i32_4148", || { let mut p0: HashMap<Vec<i32>, i32> = HashMap::from([(vec![3, 1], 0), (vec![1], 1), (vec![2, 2, 2], 2), (vec![1], 3)]); let r = format!("{:?}", { kmap_list_a_values_sum_i32_4148(&p0) }); r });
    t.one("c1::kmap_usize_a_keys_any_x_x_2_4158", || { let mut p0: HashMap<usize, i32> = HashMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]); let r = format!("{:?}", { kmap_usize_a_keys_any_x_x_2_4158(&p0) }); r });
    t.one("c1::kmap_char_a_keys_any_x_x_2_here_4168", || { let r = format!("{:?}", { kmap_char_a_keys_any_x_x_2_here_4168(1) }); r });
    t.one("c1::kmap_own_a_keys_any_x_x_2_in_4178", || { let mut p0: Holder<HashMap<Own, i32>> = Holder { id: 7, x: HashMap::from([(Own::new(3, "c"), 0), (Own::new(1, "a"), 1), (Own::new(2, "b"), 2), (Own::new(1, "a"), 3)]), name: "h".to_string() }; let r = format!("{:?}", { kmap_own_a_keys_any_x_x_2_in_4178(&p0) }); r });
    t.one("c1::kmap_i32_a_len_in_4188", || { let mut p0: Holder<HashMap<i32, i32>> = Holder { id: 7, x: HashMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]), name: "h".to_string() }; let r = format!("{:?}", { kmap_i32_a_len_in_4188(&p0) }); r });
    t.one("c1::kmap_bool_a_len_4198", || { let mut p0: HashMap<bool, i32> = HashMap::from([(true, 0), (false, 1), (true, 2), (false, 3)]); let r = format!("{:?}", { kmap_bool_a_len_4198(&p0) }); r });
    t.one("c1::kmap_own_a_insert_2_9_4208", || { let mut p0: HashMap<Own, i32> = HashMap::from([(Own::new(3, "c"), 0), (Own::new(1, "a"), 1), (Own::new(2, "b"), 2), (Own::new(1, "a"), 3)]); let r = format!("{:?}", { kmap_own_a_insert_2_9_4208(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kmap_odd_a_insert_2_9_in_4219", || { let mut p0: Holder<HashMap<Odd, i32>> = Holder { id: 7, x: HashMap::from([(Odd(3), 0), (Odd(-1), 1), (Odd(2), 2), (Odd(1), 3)]), name: "h".to_string() }; let r = format!("{:?}", { kmap_odd_a_insert_2_9_in_4219(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kmap_boxed_a_remove_2_4229", || { let mut p0: HashMap<Box<Own>, i32> = HashMap::from([(Box::new(Own::new(3, "c")), 0), (Box::new(Own::new(1, "a")), 1), (Box::new(Own::new(2, "b")), 2), (Box::new(Own::new(1, "a")), 3)]); let r = format!("{:?}", { kmap_boxed_a_remove_2_4229(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kmap_i32_a_remove_2_4239", || { let mut p0: HashMap<i32, i32> = HashMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]); let r = format!("{:?}", { kmap_i32_a_remove_2_4239(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kmap_u64_a_remove_2_here_4249", || { let r = format!("{:?}", { kmap_u64_a_remove_2_here_4249(1) }); r });
    t.one("c1::kmap_text_a_entry_2_or_insert_0_5_here_4259", || { let r = format!("{:?}", { kmap_text_a_entry_2_or_insert_0_5_here_4259(1) }); r });
    t.one("c1::kmap_odd_a_entry_2_or_insert_0_5_4270", || { let mut p0: HashMap<Odd, i32> = HashMap::from([(Odd(3), 0), (Odd(-1), 1), (Odd(2), 2), (Odd(1), 3)]); let r = format!("{:?}", { kmap_odd_a_entry_2_or_insert_0_5_4270(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kmap_list_a_entry_0_or_default_5_here_4280", || { let r = format!("{:?}", { kmap_list_a_entry_0_or_default_5_here_4280(1) }); r });
    t.one("c1::kmap_dur_a_entry_0_or_default_5_here_4290", || { let r = format!("{:?}", { kmap_dur_a_entry_0_or_default_5_here_4290(1) }); r });
    t.one("c1::kmap_usize_a_entry_0_or_default_5_in_4300", || { let mut p0: Holder<HashMap<usize, i32>> = Holder { id: 7, x: HashMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]), name: "h".to_string() }; let r = format!("{:?}", { kmap_usize_a_entry_0_or_default_5_in_4300(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kmap_string_a_retain_x_n_p_n_0_in_4310", || { let mut p0: Holder<HashMap<String, i32>> = Holder { id: 7, x: HashMap::from([("cc".to_string(), 0), ("a".to_string(), 1), ("bé".to_string(), 2), ("a".to_string(), 3)]), name: "h".to_string() }; let r = format!("{:?}", { kmap_string_a_retain_x_n_p_n_0_in_4310(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kmap_kind_a_retain_x_n_p_n_0_4320", || { let mut p0: HashMap<Kind, i32> = HashMap::from([(Kind::Two(3), 0), (Kind::One, 1), (Kind::Named { a: 2, b: "b".to_string() }, 2), (Kind::One, 3)]); let r = format!("{:?}", { kmap_kind_a_retain_x_n_p_n_0_4320(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kmap_opt_if_let_some_n_a_get_mut_0_n__here_4330", || { let r = format!("{:?}", { kmap_opt_if_let_some_n_a_get_mut_0_n__here_4330(1) }); r });
    t.one("c1::kmap_arr_if_let_some_n_a_get_mut_0_n__here_4340", || { let r = format!("{:?}", { kmap_arr_if_let_some_n_a_get_mut_0_n__here_4340(1) }); r });
    t.one("c1::kmap_u8_if_let_some_n_a_get_mut_0_n__in_4350", || { let mut p0: Holder<HashMap<u8, i32>> = Holder { id: 7, x: HashMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]), name: "h".to_string() }; let r = format!("{:?}", { kmap_u8_if_let_some_n_a_get_mut_0_n__in_4350(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kmap_string_a_into_iter_map_x_n_let_x_x__here_4360", || { let r = format!("{:?}", { kmap_string_a_into_iter_map_x_n_let_x_x__here_4360(1) }); r });
    t.one("c1::kmap_tup_a_into_keys_count_4370", || { let r = format!("{:?}", { kmap_tup_a_into_keys_count_4370(HashMap::from([((3, "c".to_string()), 0), ((1, "a".to_string()), 1), ((2, "b".to_string()), 2), ((1, "a".to_string()), 3)])) }); r });
    t.one("c1::kbmap_usize_a_get_2_in_4380", || { let mut p0: Holder<BTreeMap<usize, i32>> = Holder { id: 7, x: BTreeMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]), name: "h".to_string() }; let r = format!("{:?}", { kbmap_usize_a_get_2_in_4380(&p0) }); r });
    t.one("c1::kbmap_text_a_get_2_in_4390", || { let mut p0: Holder<BTreeMap<&'static str, i32>> = Holder { id: 7, x: BTreeMap::from([("cc", 0), ("a", 1), ("bé", 2), ("a", 3)]), name: "h".to_string() }; let r = format!("{:?}", { kbmap_text_a_get_2_in_4390(&p0) }); r });
    t.one("c1::kbmap_tup_a_contains_key_1_4400", || { let mut p0: BTreeMap<(i32, String), i32> = BTreeMap::from([((3, "c".to_string()), 0), ((1, "a".to_string()), 1), ((2, "b".to_string()), 2), ((1, "a".to_string()), 3)]); let r = format!("{:?}", { kbmap_tup_a_contains_key_1_4400(&p0) }); r });
    t.one("c1::kbmap_boxed_a_contains_key_1_here_4410", || { let r = format!("{:?}", { kbmap_boxed_a_contains_key_1_here_4410(1) }); r });
    t.one("c1::kbmap_i32_a_0_4420", || { let mut p0: BTreeMap<i32, i32> = BTreeMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]); let r = format!("{:?}", { kbmap_i32_a_0_4420(&p0) }); r });
    t.one("c1::kbmap_u64_a_0_in_4430", || { let mut p0: Holder<BTreeMap<u64, i32>> = Holder { id: 7, x: BTreeMap::from([(3, 0), (18446744073709551615, 1), (2, 2), (1, 3)]), name: "h".to_string() }; let r = format!("{:?}", { kbmap_u64_a_0_in_4430(&p0) }); r });
    t.one("c1::kbmap_text_a_0_4440", || { let mut p0: BTreeMap<&'static str, i32> = BTreeMap::from([("cc", 0), ("a", 1), ("bé", 2), ("a", 3)]); let r = format!("{:?}", { kbmap_text_a_0_4440(&p0) }); r });
    t.one("c1::kbmap_odd_a_iter_map_x_n_k_n_as_i64_su_4450", || { let mut p0: BTreeMap<Odd, i32> = BTreeMap::from([(Odd(3), 0), (Odd(-1), 1), (Odd(2), 2), (Odd(1), 3)]); let r = format!("{:?}", { kbmap_odd_a_iter_map_x_n_k_n_as_i64_su_4450(&p0) }); r });
    t.one("c1::kbmap_list_a_iter_map_x_n_k_n_as_i64_su_here_4460", || { let r = format!("{:?}", { kbmap_list_a_iter_map_x_n_k_n_as_i64_su_here_4460(1) }); r });
    t.one("c1::kbmap_dur_a_keys_filter_x_let_x_x_p_co_4470", || { let mut p0: BTreeMap<Duration, i32> = BTreeMap::from([(Duration::from_millis(3), 0), (Duration::from_millis(1), 1), (Duration::from_millis(2), 2), (Duration::from_millis(1), 3)]); let r = format!("{:?}", { kbmap_dur_a_keys_filter_x_let_x_x_p_co_4470(&p0) }); r });
    t.one("c1::kbmap_usize_a_keys_filter_x_let_x_x_p_co_in_4480", || { let mut p0: Holder<BTreeMap<usize, i32>> = Holder { id: 7, x: BTreeMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]), name: "h".to_string() }; let r = format!("{:?}", { kbmap_usize_a_keys_filter_x_let_x_x_p_co_in_4480(&p0) }); r });
    t.one("c1::kbmap_string_a_keys_filter_x_let_x_x_p_co_4490", || { let mut p0: BTreeMap<String, i32> = BTreeMap::from([("cc".to_string(), 0), ("a".to_string(), 1), ("bé".to_string(), 2), ("a".to_string(), 3)]); let r = format!("{:?}", { kbmap_string_a_keys_filter_x_let_x_x_p_co_4490(&p0) }); r });
    t.one("c1::kbmap_kind_a_values_sum_i32_4500", || { let mut p0: BTreeMap<Kind, i32> = BTreeMap::from([(Kind::Two(3), 0), (Kind::One, 1), (Kind::Named { a: 2, b: "b".to_string() }, 2), (Kind::One, 3)]); let r = format!("{:?}", { kbmap_kind_a_values_sum_i32_4500(&p0) }); r });
    t.one("c1::kbmap_opt_a_values_sum_i32_here_4510", || { let r = format!("{:?}", { kbmap_opt_a_values_sum_i32_here_4510(1) }); r });
    t.one("c1::kbmap_u8_a_keys_any_x_x_2_4520", || { let mut p0: BTreeMap<u8, i32> = BTreeMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]); let r = format!("{:?}", { kbmap_u8_a_keys_any_x_x_2_4520(&p0) }); r });
    t.one("c1::kbmap_bool_a_keys_any_x_x_2_in_4530", || { let mut p0: Holder<BTreeMap<bool, i32>> = Holder { id: 7, x: BTreeMap::from([(true, 0), (false, 1), (true, 2), (false, 3)]), name: "h".to_string() }; let r = format!("{:?}", { kbmap_bool_a_keys_any_x_x_2_in_4530(&p0) }); r });
    t.one("c1::kbmap_own_a_keys_any_x_x_2_4540", || { let mut p0: BTreeMap<Own, i32> = BTreeMap::from([(Own::new(3, "c"), 0), (Own::new(1, "a"), 1), (Own::new(2, "b"), 2), (Own::new(1, "a"), 3)]); let r = format!("{:?}", { kbmap_own_a_keys_any_x_x_2_4540(&p0) }); r });
    t.one("c1::kbmap_i32_a_len_4550", || { let mut p0: BTreeMap<i32, i32> = BTreeMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]); let r = format!("{:?}", { kbmap_i32_a_len_4550(&p0) }); r });
    t.one("c1::kbmap_u64_a_len_here_4560", || { let r = format!("{:?}", { kbmap_u64_a_len_here_4560(1) }); r });
    t.one("c1::kbmap_text_a_insert_2_9_4570", || { let mut p0: BTreeMap<&'static str, i32> = BTreeMap::from([("cc", 0), ("a", 1), ("bé", 2), ("a", 3)]); let r = format!("{:?}", { kbmap_text_a_insert_2_9_4570(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kbmap_odd_a_insert_2_9_4581", || { let mut p0: BTreeMap<Odd, i32> = BTreeMap::from([(Odd(3), 0), (Odd(-1), 1), (Odd(2), 2), (Odd(1), 3)]); let r = format!("{:?}", { kbmap_odd_a_insert_2_9_4581(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kbmap_list_a_insert_2_9_here_4591", || { let r = format!("{:?}", { kbmap_list_a_insert_2_9_here_4591(1) }); r });
    t.one("c1::kbmap_dur_a_remove_2_here_4601", || { let r = format!("{:?}", { kbmap_dur_a_remove_2_here_4601(1) }); r });
    t.one("c1::kbmap_usize_a_remove_2_in_4611", || { let mut p0: Holder<BTreeMap<usize, i32>> = Holder { id: 7, x: BTreeMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]), name: "h".to_string() }; let r = format!("{:?}", { kbmap_usize_a_remove_2_in_4611(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kbmap_string_a_entry_2_or_insert_0_5_in_4621", || { let mut p0: Holder<BTreeMap<String, i32>> = Holder { id: 7, x: BTreeMap::from([("cc".to_string(), 0), ("a".to_string(), 1), ("bé".to_string(), 2), ("a".to_string(), 3)]), name: "h".to_string() }; let r = format!("{:?}", { kbmap_string_a_entry_2_or_insert_0_5_in_4621(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kbmap_kind_a_entry_2_or_insert_0_5_4631", || { let mut p0: BTreeMap<Kind, i32> = BTreeMap::from([(Kind::Two(3), 0), (Kind::One, 1), (Kind::Named { a: 2, b: "b".to_string() }, 2), (Kind::One, 3)]); let r = format!("{:?}", { kbmap_kind_a_entry_2_or_insert_0_5_4631(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kbmap_opt_a_entry_2_or_insert_0_5_in_4642", || { let mut p0: Holder<BTreeMap<Option<String>, i32>> = Holder { id: 7, x: BTreeMap::from([(Some("c".to_string()), 0), (None, 1), (Some("b".to_string()), 2), (None, 3)]), name: "h".to_string() }; let r = format!("{:?}", { kbmap_opt_a_entry_2_or_insert_0_5_in_4642(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kbmap_arr_a_entry_0_or_default_5_in_4652", || { let mut p0: Holder<BTreeMap<[u8; 2], i32>> = Holder { id: 7, x: BTreeMap::from([([3, 1], 0), ([1, 0], 1), ([2, 9], 2), ([1, 0], 3)]), name: "h".to_string() }; let r = format!("{:?}", { kbmap_arr_a_entry_0_or_default_5_in_4652(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kbmap_usize_a_entry_0_or_default_5_4662", || { let mut p0: BTreeMap<usize, i32> = BTreeMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]); let r = format!("{:?}", { kbmap_usize_a_entry_0_or_default_5_4662(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kbmap_string_a_retain_x_n_p_n_0_4672", || { let mut p0: BTreeMap<String, i32> = BTreeMap::from([("cc".to_string(), 0), ("a".to_string(), 1), ("bé".to_string(), 2), ("a".to_string(), 3)]); let r = format!("{:?}", { kbmap_string_a_retain_x_n_p_n_0_4672(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kbmap_pair_a_retain_x_n_p_n_0_here_4682", || { let r = format!("{:?}", { kbmap_pair_a_retain_x_n_p_n_0_here_4682(1) }); r });
    t.one("c1::kbmap_tup_a_retain_x_n_p_n_0_in_4692", || { let mut p0: Holder<BTreeMap<(i32, String), i32>> = Holder { id: 7, x: BTreeMap::from([((3, "c".to_string()), 0), ((1, "a".to_string()), 1), ((2, "b".to_string()), 2), ((1, "a".to_string()), 3)]), name: "h".to_string() }; let r = format!("{:?}", { kbmap_tup_a_retain_x_n_p_n_0_in_4692(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kbmap_rc_if_let_some_n_a_get_mut_0_n__in_4702", || { let mut p0: Holder<BTreeMap<Rc<Own>, i32>> = Holder { id: 7, x: BTreeMap::from([(Rc::new(Own::new(3, "c")), 0), (Rc::new(Own::new(1, "a")), 1), (Rc::new(Own::new(2, "b")), 2), (Rc::new(Own::new(1, "a")), 3)]), name: "h".to_string() }; let r = format!("{:?}", { kbmap_rc_if_let_some_n_a_get_mut_0_n__in_4702(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kbmap_u8_if_let_some_n_a_get_mut_0_n__4712", || { let mut p0: BTreeMap<u8, i32> = BTreeMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]); let r = format!("{:?}", { kbmap_u8_if_let_some_n_a_get_mut_0_n__4712(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::kbmap_char_a_into_iter_map_x_n_let_x_x__here_4722", || { let r = format!("{:?}", { kbmap_char_a_into_iter_map_x_n_let_x_x__here_4722(1) }); r });
    t.one("c1::kbmap_odd_a_into_keys_count_4732", || { let r = format!("{:?}", { kbmap_odd_a_into_keys_count_4732(BTreeMap::from([(Odd(3), 0), (Odd(-1), 1), (Odd(2), 2), (Odd(1), 3)])) }); r });
    t.one("c1::kbmap_arr_a_keys_next_in_4742", || { let mut p0: Holder<BTreeMap<[u8; 2], i32>> = Holder { id: 7, x: BTreeMap::from([([3, 1], 0), ([1, 0], 1), ([2, 9], 2), ([1, 0], 3)]), name: "h".to_string() }; let r = format!("{:?}", { kbmap_arr_a_keys_next_in_4742(&p0) }); r });
    t.one("c1::kbmap_u64_a_keys_next_in_4752", || { let mut p0: Holder<BTreeMap<u64, i32>> = Holder { id: 7, x: BTreeMap::from([(3, 0), (18446744073709551615, 1), (2, 2), (1, 3)]), name: "h".to_string() }; let r = format!("{:?}", { kbmap_u64_a_keys_next_in_4752(&p0) }); r });
    t.one("c1::kbmap_own_a_iter_map_x___k_collect_vec_here_4762", || { let r = format!("{:?}", { kbmap_own_a_iter_map_x___k_collect_vec_here_4762(1) }); r });
    t.one("c1::kbmap_odd_a_iter_map_x___k_collect_vec_in_4772", || { let mut p0: Holder<BTreeMap<Odd, i32>> = Holder { id: 7, x: BTreeMap::from([(Odd(3), 0), (Odd(-1), 1), (Odd(2), 2), (Odd(1), 3)]), name: "h".to_string() }; let r = format!("{:?}", { kbmap_odd_a_iter_map_x___k_collect_vec_in_4772(&p0) }); r });
    t.one("c1::kbmap_boxed_a_last_key_value_map_x_x_1_4782", || { let mut p0: BTreeMap<Box<Own>, i32> = BTreeMap::from([(Box::new(Own::new(3, "c")), 0), (Box::new(Own::new(1, "a")), 1), (Box::new(Own::new(2, "b")), 2), (Box::new(Own::new(1, "a")), 3)]); let r = format!("{:?}", { kbmap_boxed_a_last_key_value_map_x_x_1_4782(&p0) }); r });
    t.one("c1::kbmap_i32_a_last_key_value_map_x_x_1_4792", || { let mut p0: BTreeMap<i32, i32> = BTreeMap::from([(3, 0), (1, 1), (2, 2), (1, 3)]); let r = format!("{:?}", { kbmap_i32_a_last_key_value_map_x_x_1_4792(&p0) }); r });
    t.one("c1::kbmap_u64_a_last_key_value_map_x_x_1_here_4802", || { let r = format!("{:?}", { kbmap_u64_a_last_key_value_map_x_x_1_here_4802(1) }); r });
    t.one("c1::kbmap_text_a_range_1_count_here_4812", || { let r = format!("{:?}", { kbmap_text_a_range_1_count_here_4812(1) }); r });
    t.one("c1::kbmap_kind_a_range_1_count_in_4822", || { let mut p0: Holder<BTreeMap<Kind, i32>> = Holder { id: 7, x: BTreeMap::from([(Kind::Two(3), 0), (Kind::One, 1), (Kind::Named { a: 2, b: "b".to_string() }, 2), (Kind::One, 3)]), name: "h".to_string() }; let r = format!("{:?}", { kbmap_kind_a_range_1_count_in_4822(&p0) }); r });
    t.one("c1::hset_boxed_a_contains_2_4832", || { let mut p0: HashSet<Box<Own>> = HashSet::from([Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]); let r = format!("{:?}", { hset_boxed_a_contains_2_4832(&p0) }); r });
    t.one("c1::hset_i32_a_contains_2_4842", || { let mut p0: HashSet<i32> = HashSet::from([3, 1, 2, 1]); let r = format!("{:?}", { hset_i32_a_contains_2_4842(&p0) }); r });
    t.one("c1::hset_bool_a_len_4852", || { let mut p0: HashSet<bool> = HashSet::from([true, false, true, false]); let r = format!("{:?}", { hset_bool_a_len_4852(&p0) }); r });
    t.one("c1::hset_own_a_iter_map_x_k_sum_i64_4862", || { let mut p0: HashSet<Own> = HashSet::from([Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]); let r = format!("{:?}", { hset_own_a_iter_map_x_k_sum_i64_4862(&p0) }); r });
    t.one("c1::hset_odd_a_iter_any_x_p_here_4872", || { let r = format!("{:?}", { hset_odd_a_iter_any_x_p_here_4872(1) }); r });
    t.one("c1::hset_boxed_a_iter_any_x_p_here_4882", || { let r = format!("{:?}", { hset_boxed_a_iter_any_x_p_here_4882(1) }); r });
    t.one("c1::hset_u8_a_get_0_in_4892", || { let mut p0: Holder<HashSet<u8>> = Holder { id: 7, x: HashSet::from([3, 1, 2, 1]), name: "h".to_string() }; let r = format!("{:?}", { hset_u8_a_get_0_in_4892(&p0) }); r });
    t.one("c1::hset_char_a_is_subset_hashset_from_0_2_in_4902", || { let mut p0: Holder<HashSet<char>> = Holder { id: 7, x: HashSet::from(['c', 'a', 'ß', 'a']), name: "h".to_string() }; let r = format!("{:?}", { hset_char_a_is_subset_hashset_from_0_2_in_4902(&p0) }); r });
    t.one("c1::hset_pair_a_is_disjoint_hashset_from_0_in_4912", || { let mut p0: Holder<HashSet<Pair>> = Holder { id: 7, x: HashSet::from([Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]), name: "h".to_string() }; let r = format!("{:?}", { hset_pair_a_is_disjoint_hashset_from_0_in_4912(&p0) }); r });
    t.one("c1::hset_list_a_intersection_hashset_from__4923", || { let mut p0: HashSet<Vec<i32>> = HashSet::from([vec![3, 1], vec![1], vec![2, 2, 2], vec![1]]); let r = format!("{:?}", { hset_list_a_intersection_hashset_from__4923(&p0) }); r });
    t.one("c1::hset_arr_a_union_hashset_from_0_2_cou_here_4933", || { let r = format!("{:?}", { hset_arr_a_union_hashset_from_0_2_cou_here_4933(1) }); r });
    t.one("c1::hset_usize_a_union_hashset_from_0_2_cou_here_4943", || { let r = format!("{:?}", { hset_usize_a_union_hashset_from_0_2_cou_here_4943(1) }); r });
    t.one("c1::hset_string_a_difference_hashset_from_0__here_4953", || { let r = format!("{:?}", { hset_string_a_difference_hashset_from_0__here_4953(1) }); r });
    t.one("c1::hset_usize_a_intersection_hashset_from__here_4963", || { let r = format!("{:?}", { hset_usize_a_intersection_hashset_from__here_4963(1) }); r });
    t.one("c1::hset_string_a_hashset_from_0_2_4973", || { let mut p0: HashSet<String> = HashSet::from(["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()]); let r = format!("{:?}", { hset_string_a_hashset_from_0_2_4973(&p0) }); r });
    t.one("c1::hset_kind_a_clone_4983", || { let mut p0: HashSet<Kind> = HashSet::from([Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]); let r = format!("{:?}", { hset_kind_a_clone_4983(&p0) }); r });
    t.one("c1::hset_list_a_clone_4993", || { let mut p0: HashSet<Vec<i32>> = HashSet::from([vec![3, 1], vec![1], vec![2, 2, 2], vec![1]]); let r = format!("{:?}", { hset_list_a_clone_4993(&p0) }); r });
    t.one("c1::hset_odd_let_mut_n_0_for_x_in_a_n_k_n_5003", || { let mut p0: HashSet<Odd> = HashSet::from([Odd(3), Odd(-1), Odd(2), Odd(1)]); let r = format!("{:?}", { hset_odd_let_mut_n_0_for_x_in_a_n_k_n_5003(&p0) }); r });
    t.one("c1::hset_boxed_a_insert_2_5013", || { let mut p0: HashSet<Box<Own>> = HashSet::from([Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]); let r = format!("{:?}", { hset_boxed_a_insert_2_5013(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::hset_dur_a_insert_0_here_5023", || { let r = format!("{:?}", { hset_dur_a_insert_0_here_5023(1) }); r });
    t.one("c1::hset_u64_a_insert_0_here_5033", || { let r = format!("{:?}", { hset_u64_a_insert_0_here_5033(1) }); r });
    t.one("c1::hset_text_a_remove_2_here_5043", || { let r = format!("{:?}", { hset_text_a_remove_2_here_5043(1) }); r });
    t.one("c1::hset_odd_a_take_2_in_5054", || { let mut p0: Holder<HashSet<Odd>> = Holder { id: 7, x: HashSet::from([Odd(3), Odd(-1), Odd(2), Odd(1)]), name: "h".to_string() }; let r = format!("{:?}", { hset_odd_a_take_2_in_5054(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::hset_boxed_a_retain_x_p_in_5064", || { let mut p0: Holder<HashSet<Box<Own>>> = Holder { id: 7, x: HashSet::from([Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]), name: "h".to_string() }; let r = format!("{:?}", { hset_boxed_a_retain_x_p_in_5064(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::hset_i32_a_extend_0_2_5074", || { let mut p0: HashSet<i32> = HashSet::from([3, 1, 2, 1]); let r = format!("{:?}", { hset_i32_a_extend_0_2_5074(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::hset_bool_a_extend_0_2_5084", || { let mut p0: HashSet<bool> = HashSet::from([true, false, true, false]); let r = format!("{:?}", { hset_bool_a_extend_0_2_5084(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::hset_own_a_replace_2_here_5094", || { let r = format!("{:?}", { hset_own_a_replace_2_here_5094(1) }); r });
    t.one("c1::hset_tup_a_clear_here_5104", || { let r = format!("{:?}", { hset_tup_a_clear_here_5104(1) }); r });
    t.one("c1::hset_rc_if_a_insert_1_a_clear_5114", || { let mut p0: HashSet<Rc<Own>> = HashSet::from([Rc::new(Own::new(3, "c")), Rc::new(Own::new(1, "a")), Rc::new(Own::new(2, "b")), Rc::new(Own::new(1, "a"))]); let r = format!("{:?}", { hset_rc_if_a_insert_1_a_clear_5114(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::hset_i32_if_a_insert_1_a_clear_in_5124", || { let mut p0: Holder<HashSet<i32>> = Holder { id: 7, x: HashSet::from([3, 1, 2, 1]), name: "h".to_string() }; let r = format!("{:?}", { hset_i32_if_a_insert_1_a_clear_in_5124(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::hset_string_a_into_iter_filter_x_p_count_5134", || { let r = format!("{:?}", { hset_string_a_into_iter_filter_x_p_count_5134(HashSet::from(["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()])) }); r });
    t.one("c1::hset_pair_a_hashset_from_0_2_here_5144", || { let r = format!("{:?}", { hset_pair_a_hashset_from_0_2_here_5144(1) }); r });
    t.one("c1::bset_rc_a_contains_2_5154", || { let mut p0: BTreeSet<Rc<Own>> = BTreeSet::from([Rc::new(Own::new(3, "c")), Rc::new(Own::new(1, "a")), Rc::new(Own::new(2, "b")), Rc::new(Own::new(1, "a"))]); let r = format!("{:?}", { bset_rc_a_contains_2_5154(&p0) }); r });
    t.one("c1::bset_i32_a_contains_2_in_5164", || { let mut p0: Holder<BTreeSet<i32>> = Holder { id: 7, x: BTreeSet::from([3, 1, 2, 1]), name: "h".to_string() }; let r = format!("{:?}", { bset_i32_a_contains_2_in_5164(&p0) }); r });
    t.one("c1::bset_bool_a_len_in_5174", || { let mut p0: Holder<BTreeSet<bool>> = Holder { id: 7, x: BTreeSet::from([true, false, true, false]), name: "h".to_string() }; let r = format!("{:?}", { bset_bool_a_len_in_5174(&p0) }); r });
    t.one("c1::bset_own_a_iter_map_x_k_sum_i64_in_5184", || { let mut p0: Holder<BTreeSet<Own>> = Holder { id: 7, x: BTreeSet::from([Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]), name: "h".to_string() }; let r = format!("{:?}", { bset_own_a_iter_map_x_k_sum_i64_in_5184(&p0) }); r });
    t.one("c1::bset_tup_a_iter_any_x_p_in_5194", || { let mut p0: Holder<BTreeSet<(i32, String)>> = Holder { id: 7, x: BTreeSet::from([(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]), name: "h".to_string() }; let r = format!("{:?}", { bset_tup_a_iter_any_x_p_in_5194(&p0) }); r });
    t.one("c1::bset_rc_a_get_0_5204", || { let mut p0: BTreeSet<Rc<Own>> = BTreeSet::from([Rc::new(Own::new(3, "c")), Rc::new(Own::new(1, "a")), Rc::new(Own::new(2, "b")), Rc::new(Own::new(1, "a"))]); let r = format!("{:?}", { bset_rc_a_get_0_5204(&p0) }); r });
    t.one("c1::bset_usize_a_is_subset_btreeset_from_0__here_5214", || { let r = format!("{:?}", { bset_usize_a_is_subset_btreeset_from_0__here_5214(1) }); r });
    t.one("c1::bset_string_a_is_subset_btreeset_from_0__here_5224", || { let r = format!("{:?}", { bset_string_a_is_subset_btreeset_from_0__here_5224(1) }); r });
    t.one("c1::bset_kind_a_is_disjoint_btreeset_from__here_5234", || { let r = format!("{:?}", { bset_kind_a_is_disjoint_btreeset_from__here_5234(1) }); r });
    t.one("c1::bset_list_a_intersection_btreeset_from_in_5245", || { let mut p0: Holder<BTreeSet<Vec<i32>>> = Holder { id: 7, x: BTreeSet::from([vec![3, 1], vec![1], vec![2, 2, 2], vec![1]]), name: "h".to_string() }; let r = format!("{:?}", { bset_list_a_intersection_btreeset_from_in_5245(&p0) }); r });
    t.one("c1::bset_dur_a_union_btreeset_from_0_2_co_in_5255", || { let mut p0: Holder<BTreeSet<Duration>> = Holder { id: 7, x: BTreeSet::from([Duration::from_millis(3), Duration::from_millis(1), Duration::from_millis(2), Duration::from_millis(1)]), name: "h".to_string() }; let r = format!("{:?}", { bset_dur_a_union_btreeset_from_0_2_co_in_5255(&p0) }); r });
    t.one("c1::bset_u64_a_difference_btreeset_from_0_5265", || { let mut p0: BTreeSet<u64> = BTreeSet::from([3, 18446744073709551615, 2, 1]); let r = format!("{:?}", { bset_u64_a_difference_btreeset_from_0_5265(&p0) }); r });
    t.one("c1::bset_text_a_difference_btreeset_from_0_5275", || { let mut p0: BTreeSet<&'static str> = BTreeSet::from(["cc", "a", "bé", "a"]); let r = format!("{:?}", { bset_text_a_difference_btreeset_from_0_5275(&p0) }); r });
    t.one("c1::bset_u64_a_intersection_btreeset_from_5285", || { let mut p0: BTreeSet<u64> = BTreeSet::from([3, 18446744073709551615, 2, 1]); let r = format!("{:?}", { bset_u64_a_intersection_btreeset_from_5285(&p0) }); r });
    t.one("c1::bset_text_a_btreeset_from_0_2_5295", || { let mut p0: BTreeSet<&'static str> = BTreeSet::from(["cc", "a", "bé", "a"]); let r = format!("{:?}", { bset_text_a_btreeset_from_0_2_5295(&p0) }); r });
    t.one("c1::bset_odd_a_clone_5305", || { let mut p0: BTreeSet<Odd> = BTreeSet::from([Odd(3), Odd(-1), Odd(2), Odd(1)]); let r = format!("{:?}", { bset_odd_a_clone_5305(&p0) }); r });
    t.one("c1::bset_list_a_clone_in_5315", || { let mut p0: Holder<BTreeSet<Vec<i32>>> = Holder { id: 7, x: BTreeSet::from([vec![3, 1], vec![1], vec![2, 2, 2], vec![1]]), name: "h".to_string() }; let r = format!("{:?}", { bset_list_a_clone_in_5315(&p0) }); r });
    t.one("c1::bset_odd_let_mut_n_0_for_x_in_a_n_k_n_in_5325", || { let mut p0: Holder<BTreeSet<Odd>> = Holder { id: 7, x: BTreeSet::from([Odd(3), Odd(-1), Odd(2), Odd(1)]), name: "h".to_string() }; let r = format!("{:?}", { bset_odd_let_mut_n_0_for_x_in_a_n_k_n_in_5325(&p0) }); r });
    t.one("c1::bset_boxed_a_insert_2_in_5335", || { let mut p0: Holder<BTreeSet<Box<Own>>> = Holder { id: 7, x: BTreeSet::from([Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]), name: "h".to_string() }; let r = format!("{:?}", { bset_boxed_a_insert_2_in_5335(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bset_i32_a_insert_0_in_5345", || { let mut p0: Holder<BTreeSet<i32>> = Holder { id: 7, x: BTreeSet::from([3, 1, 2, 1]), name: "h".to_string() }; let r = format!("{:?}", { bset_i32_a_insert_0_in_5345(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bset_bool_a_remove_2_5355", || { let mut p0: BTreeSet<bool> = BTreeSet::from([true, false, true, false]); let r = format!("{:?}", { bset_bool_a_remove_2_5355(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bset_own_a_remove_2_5365", || { let mut p0: BTreeSet<Own> = BTreeSet::from([Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]); let r = format!("{:?}", { bset_own_a_remove_2_5365(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bset_tup_a_take_2_here_5376", || { let r = format!("{:?}", { bset_tup_a_take_2_here_5376(1) }); r });
    t.one("c1::bset_rc_a_retain_x_p_here_5386", || { let r = format!("{:?}", { bset_rc_a_retain_x_p_here_5386(1) }); r });
    t.one("c1::bset_u8_a_extend_0_2_5396", || { let mut p0: BTreeSet<u8> = BTreeSet::from([3, 1, 2, 1]); let r = format!("{:?}", { bset_u8_a_extend_0_2_5396(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bset_bool_a_extend_0_2_in_5406", || { let mut p0: Holder<BTreeSet<bool>> = Holder { id: 7, x: BTreeSet::from([true, false, true, false]), name: "h".to_string() }; let r = format!("{:?}", { bset_bool_a_extend_0_2_in_5406(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bset_pair_a_replace_2_5416", || { let mut p0: BTreeSet<Pair> = BTreeSet::from([Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]); let r = format!("{:?}", { bset_pair_a_replace_2_5416(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bset_opt_a_clear_5426", || { let mut p0: BTreeSet<Option<String>> = BTreeSet::from([Some("c".to_string()), None, Some("b".to_string()), None]); let r = format!("{:?}", { bset_opt_a_clear_5426(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bset_arr_if_a_insert_1_a_clear_5436", || { let mut p0: BTreeSet<[u8; 2]> = BTreeSet::from([[3, 1], [1, 0], [2, 9], [1, 0]]); let r = format!("{:?}", { bset_arr_if_a_insert_1_a_clear_5436(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bset_u8_a_into_iter_map_x_let_x_x_k__here_5446", || { let r = format!("{:?}", { bset_u8_a_into_iter_map_x_let_x_x_k__here_5446(1) }); r });
    t.one("c1::bset_text_a_into_iter_filter_x_p_count_5456", || { let r = format!("{:?}", { bset_text_a_into_iter_filter_x_p_count_5456(BTreeSet::from(["cc", "a", "bé", "a"])) }); r });
    t.one("c1::bset_odd_a_btreeset_from_0_2_5466", || { let r = format!("{:?}", { bset_odd_a_btreeset_from_0_2_5466(BTreeSet::from([Odd(3), Odd(-1), Odd(2), Odd(1)])) }); r });
    t.one("c1::bset_rc_a_first_in_5476", || { let mut p0: Holder<BTreeSet<Rc<Own>>> = Holder { id: 7, x: BTreeSet::from([Rc::new(Own::new(3, "c")), Rc::new(Own::new(1, "a")), Rc::new(Own::new(2, "b")), Rc::new(Own::new(1, "a"))]), name: "h".to_string() }; let r = format!("{:?}", { bset_rc_a_first_in_5476(&p0) }); r });
    t.one("c1::bset_usize_a_first_in_5486", || { let mut p0: Holder<BTreeSet<usize>> = Holder { id: 7, x: BTreeSet::from([3, 1, 2, 1]), name: "h".to_string() }; let r = format!("{:?}", { bset_usize_a_first_in_5486(&p0) }); r });
    t.one("c1::bset_own_a_last_5496", || { let mut p0: BTreeSet<Own> = BTreeSet::from([Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]); let r = format!("{:?}", { bset_own_a_last_5496(&p0) }); r });
    t.one("c1::bset_opt_a_iter_collect_vec_5506", || { let mut p0: BTreeSet<Option<String>> = BTreeSet::from([Some("c".to_string()), None, Some("b".to_string()), None]); let r = format!("{:?}", { bset_opt_a_iter_collect_vec_5506(&p0) }); r });
    t.one("c1::bset_dur_a_iter_collect_vec_in_5516", || { let mut p0: Holder<BTreeSet<Duration>> = Holder { id: 7, x: BTreeSet::from([Duration::from_millis(3), Duration::from_millis(1), Duration::from_millis(2), Duration::from_millis(1)]), name: "h".to_string() }; let r = format!("{:?}", { bset_dur_a_iter_collect_vec_in_5516(&p0) }); r });
    t.one("c1::bset_char_a_range_1_next_5526", || { let mut p0: BTreeSet<char> = BTreeSet::from(['c', 'a', 'ß', 'a']); let r = format!("{:?}", { bset_char_a_range_1_next_5526(&p0) }); r });
    t.one("c1::bset_kind_a_range_1_next_5536", || { let mut p0: BTreeSet<Kind> = BTreeSet::from([Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]); let r = format!("{:?}", { bset_kind_a_range_1_next_5536(&p0) }); r });
    t.one("c1::bset_boxed_a_iter_next_back_in_5546", || { let mut p0: Holder<BTreeSet<Box<Own>>> = Holder { id: 7, x: BTreeSet::from([Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]), name: "h".to_string() }; let r = format!("{:?}", { bset_boxed_a_iter_next_back_in_5546(&p0) }); r });
    t.one("c1::bset_u8_a_iter_next_back_in_5556", || { let mut p0: Holder<BTreeSet<u8>> = Holder { id: 7, x: BTreeSet::from([3, 1, 2, 1]), name: "h".to_string() }; let r = format!("{:?}", { bset_u8_a_iter_next_back_in_5556(&p0) }); r });
    t.one("c1::bset_char_a_pop_first_in_5566", || { let mut p0: Holder<BTreeSet<char>> = Holder { id: 7, x: BTreeSet::from(['c', 'a', 'ß', 'a']), name: "h".to_string() }; let r = format!("{:?}", { bset_char_a_pop_first_in_5566(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bset_pair_a_pop_first_here_5576", || { let r = format!("{:?}", { bset_pair_a_pop_first_here_5576(1) }); r });
    t.one("c1::bset_opt_a_pop_last_here_5586", || { let r = format!("{:?}", { bset_opt_a_pop_last_here_5586(1) }); r });
    t.one("c1::bset_rc_a_pop_last_in_5596", || { let mut p0: Holder<BTreeSet<Rc<Own>>> = Holder { id: 7, x: BTreeSet::from([Rc::new(Own::new(3, "c")), Rc::new(Own::new(1, "a")), Rc::new(Own::new(2, "b")), Rc::new(Own::new(1, "a"))]), name: "h".to_string() }; let r = format!("{:?}", { bset_rc_a_pop_last_in_5596(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::bset_u8_a_into_iter_collect_vec_5606", || { let r = format!("{:?}", { bset_u8_a_into_iter_collect_vec_5606(BTreeSet::from([3, 1, 2, 1])) }); r });
    t.one("c1::bset_string_a_into_iter_collect_vec_here_5616", || { let r = format!("{:?}", { bset_string_a_into_iter_collect_vec_here_5616(1) }); r });
    t.one("c1::box_kind_let_x_a_k_5626", || { let mut p0: Box<Kind> = Box::new(Kind::Two(3)); let r = format!("{:?}", { box_kind_let_x_a_k_5626(&p0) }); r });
    t.one("c1::box_opt_a_in_5636", || { let mut p0: Holder<Box<Option<String>>> = Holder { id: 7, x: Box::new(Some("c".to_string())), name: "h".to_string() }; let r = format!("{:?}", { box_opt_a_in_5636(&p0) }); r });
    t.one("c1::box_u64_a_0_5646", || { let mut p0: Box<u64> = Box::new(3); let r = format!("{:?}", { box_u64_a_0_5646(&p0) }); r });
    t.one("c1::box_dur_a_clone_5656", || { let mut p0: Box<Duration> = Box::new(Duration::from_millis(3)); let r = format!("{:?}", { box_dur_a_clone_5656(&p0) }); r });
    t.one("c1::box_u64_a_clone_5666", || { let mut p0: Box<u64> = Box::new(3); let r = format!("{:?}", { box_u64_a_clone_5666(&p0) }); r });
    t.one("c1::box_i32_format_a_5676", || { let mut p0: Box<i32> = Box::new(3); let r = format!("{:?}", { box_i32_format_a_5676(&p0) }); r });
    t.one("c1::box_pair_format_a_5690", || { let mut p0: Box<Pair> = Box::new(Pair(3, 1)); let r = format!("{:?}", { box_pair_format_a_5690(&p0) }); r });
    t.one("c1::box_tup_a_cmp_box_new_1_in_5702", || { let mut p0: Holder<Box<(i32, String)>> = Holder { id: 7, x: Box::new((3, "c".to_string())), name: "h".to_string() }; let r = format!("{:?}", { box_tup_a_cmp_box_new_1_in_5702(&p0) }); r });
    t.one("c1::box_bool_a_in_5712", || { let mut p0: Holder<Box<bool>> = Holder { id: 7, x: Box::new(true), name: "h".to_string() }; let r = format!("{:?}", { box_bool_a_in_5712(&p0) }); r });
    t.one("c1::box_string_a_here_5722", || { let r = format!("{:?}", { box_string_a_here_5722(1) }); r });
    t.one("c1::box_tup_vec_a_5732", || { let r = format!("{:?}", { box_tup_vec_a_5732(Box::new((3, "c".to_string()))) }); r });
    t.one("c1::box_text_some_a_5742", || { let r = format!("{:?}", { box_text_some_a_5742(Box::new("cc")) }); r });
    t.one("c1::rc_tup_let_x_a_k_in_5752", || { let mut p0: Holder<Rc<(i32, String)>> = Holder { id: 7, x: Rc::new((3, "c".to_string())), name: "h".to_string() }; let r = format!("{:?}", { rc_tup_let_x_a_k_in_5752(&p0) }); r });
    t.one("c1::rc_text_a_as_ref_in_5762", || { let mut p0: Holder<Rc<&'static str>> = Holder { id: 7, x: Rc::new("cc"), name: "h".to_string() }; let r = format!("{:?}", { rc_text_a_as_ref_in_5762(&p0) }); r });
    t.one("c1::rc_own_a_0_here_5772", || { let r = format!("{:?}", { rc_own_a_0_here_5772(1) }); r });
    t.one("c1::rc_own_a_clone_here_5782", || { let r = format!("{:?}", { rc_own_a_clone_here_5782(1) }); r });
    t.one("c1::rc_tup_a_clone_here_5792", || { let r = format!("{:?}", { rc_tup_a_clone_here_5792(1) }); r });
    t.one("c1::rc_string_format_a_5804", || { let mut p0: Rc<String> = Rc::new("cc".to_string()); let r = format!("{:?}", { rc_string_format_a_5804(&p0) }); r });
    t.one("c1::rc_list_a_cmp_rc_new_1_here_5818", || { let r = format!("{:?}", { rc_list_a_cmp_rc_new_1_here_5818(1) }); r });
    t.one("c1::rc_pair_a_5828", || { let mut p0: Rc<Pair> = Rc::new(Pair(3, 1)); let r = format!("{:?}", { rc_pair_a_5828(&p0) }); r });
    t.one("c1::rc_string_a_5838", || { let r = format!("{:?}", { rc_string_a_5838(Rc::new("cc".to_string())) }); r });
    t.one("c1::rc_tup_let_x_a_k_here_5848", || { let r = format!("{:?}", { rc_tup_let_x_a_k_here_5848(1) }); r });
    t.one("c1::rc_text_some_a_5858", || { let r = format!("{:?}", { rc_text_some_a_5858(Rc::new("cc")) }); r });
    t.one("c1::arc_opt_let_x_a_k_here_5868", || { let r = format!("{:?}", { arc_opt_let_x_a_k_here_5868(1) }); r });
    t.one("c1::arc_text_a_5878", || { let mut p0: Arc<&'static str> = Arc::new("cc"); let r = format!("{:?}", { arc_text_a_5878(&p0) }); r });
    t.one("c1::arc_kind_a_0_here_5888", || { let r = format!("{:?}", { arc_kind_a_0_here_5888(1) }); r });
    t.one("c1::arc_list_a_clone_here_5898", || { let r = format!("{:?}", { arc_list_a_clone_here_5898(1) }); r });
    t.one("c1::arc_dur_a_clone_here_5908", || { let r = format!("{:?}", { arc_dur_a_clone_here_5908(1) }); r });
    t.one("c1::arc_text_format_a_here_5918", || { let r = format!("{:?}", { arc_text_format_a_here_5918(1) }); r });
    t.one("c1::arc_i32_format_a_here_5932", || { let r = format!("{:?}", { arc_i32_format_a_here_5932(1) }); r });
    t.one("c1::arc_usize_a_cmp_arc_new_1_5944", || { let mut p0: Arc<usize> = Arc::new(3); let r = format!("{:?}", { arc_usize_a_cmp_arc_new_1_5944(&p0) }); r });
    t.one("c1::arc_u64_a_5954", || { let mut p0: Arc<u64> = Arc::new(3); let r = format!("{:?}", { arc_u64_a_5954(&p0) }); r });
    t.one("c1::arc_pair_let_x_a_k_5964", || { let r = format!("{:?}", { arc_pair_let_x_a_k_5964(Arc::new(Pair(3, 1))) }); r });
    t.one("c1::arc_own_vec_a_5974", || { let r = format!("{:?}", { arc_own_vec_a_5974(Arc::new(Own::new(3, "c"))) }); r });
    t.one("c1::box_opt_a_5984", || { let r = format!("{:?}", { box_opt_a_5984(Box::new(Some("c".to_string()))) }); r });
    t.one("c1::box_kind_let_x_a_some_x_5994", || { let r = format!("{:?}", { box_kind_let_x_a_some_x_5994(Box::new(Kind::Two(3))) }); r });
    t.one("c1::box_boxed_let_x_a_some_x_here_6004", || { let r = format!("{:?}", { box_boxed_let_x_a_some_x_here_6004(1) }); r });
    t.one("c1::box_text_a_1_in_6014", || { let mut p0: Holder<Box<&'static str>> = Holder { id: 7, x: Box::new("cc"), name: "h".to_string() }; let r = format!("{:?}", { box_text_a_1_in_6014(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::box_tup_std_mem_replace_mut_a_1_in_6024", || { let mut p0: Holder<Box<(i32, String)>> = Holder { id: 7, x: Box::new((3, "c".to_string())), name: "h".to_string() }; let r = format!("{:?}", { box_tup_std_mem_replace_mut_a_1_in_6024(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::box_string_a_box_new_2_in_6034", || { let mut p0: Holder<Box<String>> = Holder { id: 7, x: Box::new("cc".to_string()), name: "h".to_string() }; let r = format!("{:?}", { box_string_a_box_new_2_in_6034(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::rc_pair_rc_ptr_eq_a_a_clone_6044", || { let mut p0: Rc<Pair> = Rc::new(Pair(3, 1)); let r = format!("{:?}", { rc_pair_rc_ptr_eq_a_a_clone_6044(&p0) }); r });
    t.one("c1::rc_i32_rc_downgrade_a_upgrade_is_so_here_6054", || { let r = format!("{:?}", { rc_i32_rc_downgrade_a_upgrade_is_so_here_6054(1) }); r });
    t.one("c1::rc_pair_rc_into_inner_a_6064", || { let r = format!("{:?}", { rc_pair_rc_into_inner_a_6064(Rc::new(Pair(3, 1))) }); r });
    t.one("c1::rc_i32_rc_get_mut_a_unwrap_1_here_6074", || { let r = format!("{:?}", { rc_i32_rc_get_mut_a_unwrap_1_here_6074(1) }); r });
    t.one("c1::rc_char_rc_make_mut_a_1_here_6084", || { let r = format!("{:?}", { rc_char_rc_make_mut_a_1_here_6084(1) }); r });
    t.one("c1::arc_kind_arc_ptr_eq_a_arc_clone_a_here_6094", || { let r = format!("{:?}", { arc_kind_arc_ptr_eq_a_arc_clone_a_here_6094(1) }); r });
    t.one("c1::arc_own_arc_make_mut_a_1_6104", || { let mut p0: Arc<Own> = Arc::new(Own::new(3, "c")); let r = format!("{:?}", { arc_own_arc_make_mut_a_1_6104(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::arc_i32_arc_try_unwrap_a_ok_6114", || { let r = format!("{:?}", { arc_i32_arc_try_unwrap_a_ok_6114(Arc::new(3)) }); r });
    t.one("c1::cell_pair_let_x_a_borrow_k_6124", || { let mut p0: RefCell<Pair> = RefCell::new(Pair(3, 1)); let r = format!("{:?}", { cell_pair_let_x_a_borrow_k_6124(&p0) }); r });
    t.one("c1::cell_i32_a_borrow_mut_1_6134", || { let mut p0: RefCell<i32> = RefCell::new(3); let r = format!("{:?}", { cell_i32_a_borrow_mut_1_6134(&p0) }); r });
    t.one("c1::cell_kind_std_mem_replace_mut_a_borrow_6144", || { let mut p0: RefCell<Kind> = RefCell::new(Kind::Two(3)); let r = format!("{:?}", { cell_kind_std_mem_replace_mut_a_borrow_6144(&p0) }); r });
    t.one("c1::cell_odd_a_borrow_clone_6154", || { let mut p0: RefCell<Odd> = RefCell::new(Odd(3)); let r = format!("{:?}", { cell_odd_a_borrow_clone_6154(&p0) }); r });
    t.one("c1::cell_rc_a_borrow_0_6164", || { let mut p0: RefCell<Rc<Own>> = RefCell::new(Rc::new(Own::new(3, "c"))); let r = format!("{:?}", { cell_rc_a_borrow_0_6164(&p0) }); r });
    t.one("c1::cell_char_std_mem_take_mut_a_borrow_mu_6174", || { let mut p0: RefCell<char> = RefCell::new('c'); let r = format!("{:?}", { cell_char_std_mem_take_mut_a_borrow_mu_6174(&p0) }); r });
    t.one("c1::cell_opt_let_mut_g_a_borrow_mut_g_2_l_6184", || { let mut p0: RefCell<Option<String>> = RefCell::new(Some("c".to_string())); let r = format!("{:?}", { cell_opt_let_mut_g_a_borrow_mut_g_2_l_6184(&p0) }); r });
    t.one("c1::cell_u8_a_borrow_mut_2_6194", || { let mut p0: RefCell<u8> = RefCell::new(3); let r = format!("{:?}", { cell_u8_a_borrow_mut_2_6194(&p0) }); r });
    t.one("c1::rcell_own_let_x_a_borrow_k_6204", || { let mut p0: Rc<RefCell<Own>> = Rc::new(RefCell::new(Own::new(3, "c"))); let r = format!("{:?}", { rcell_own_let_x_a_borrow_k_6204(&p0) }); r });
    t.one("c1::rcell_pair_a_borrow_mut_1_6214", || { let mut p0: Rc<RefCell<Pair>> = Rc::new(RefCell::new(Pair(3, 1))); let r = format!("{:?}", { rcell_pair_a_borrow_mut_1_6214(&p0) }); r });
    t.one("c1::rcell_i32_std_mem_replace_mut_a_borrow_6224", || { let mut p0: Rc<RefCell<i32>> = Rc::new(RefCell::new(3)); let r = format!("{:?}", { rcell_i32_std_mem_replace_mut_a_borrow_6224(&p0) }); r });
    t.one("c1::rcell_boxed_a_borrow_clone_6234", || { let mut p0: Rc<RefCell<Box<Own>>> = Rc::new(RefCell::new(Box::new(Own::new(3, "c")))); let r = format!("{:?}", { rcell_boxed_a_borrow_clone_6234(&p0) }); r });
    t.one("c1::rcell_u8_a_borrow_0_6244", || { let mut p0: Rc<RefCell<u8>> = Rc::new(RefCell::new(3)); let r = format!("{:?}", { rcell_u8_a_borrow_0_6244(&p0) }); r });
    t.one("c1::rcell_pair_std_mem_take_mut_a_borrow_mu_here_6254", || { let r = format!("{:?}", { rcell_pair_std_mem_take_mut_a_borrow_mu_here_6254(1) }); r });
    t.one("c1::rcell_kind_let_mut_g_a_borrow_mut_g_2_l_here_6264", || { let r = format!("{:?}", { rcell_kind_let_mut_g_a_borrow_mut_g_2_l_here_6264(1) }); r });
    t.one("c1::rcell_u8_a_borrow_mut_2_in_6275", || { let mut p0: Holder<Rc<RefCell<u8>>> = Holder { id: 7, x: Rc::new(RefCell::new(3)), name: "h".to_string() }; let r = format!("{:?}", { rcell_u8_a_borrow_mut_2_in_6275(&p0) }); r });
    t.one("c1::mutex_opt_let_x_a_lock_unwrap_k_in_6285", || { let mut p0: Holder<Mutex<Option<String>>> = Holder { id: 7, x: Mutex::new(Some("c".to_string())), name: "h".to_string() }; let r = format!("{:?}", { mutex_opt_let_x_a_lock_unwrap_k_in_6285(&p0) }); r });
    t.one("c1::mutex_own_a_lock_unwrap_1_in_6295", || { let mut p0: Holder<Mutex<Own>> = Holder { id: 7, x: Mutex::new(Own::new(3, "c")), name: "h".to_string() }; let r = format!("{:?}", { mutex_own_a_lock_unwrap_1_in_6295(&p0) }); r });
    t.one("c1::mutex_pair_std_mem_replace_mut_a_lock_u_in_6305", || { let mut p0: Holder<Mutex<Pair>> = Holder { id: 7, x: Mutex::new(Pair(3, 1)), name: "h".to_string() }; let r = format!("{:?}", { mutex_pair_std_mem_replace_mut_a_lock_u_in_6305(&p0) }); r });
    t.one("c1::mutex_i32_a_lock_unwrap_clone_in_6315", || { let mut p0: Holder<Mutex<i32>> = Holder { id: 7, x: Mutex::new(3), name: "h".to_string() }; let r = format!("{:?}", { mutex_i32_a_lock_unwrap_clone_in_6315(&p0) }); r });
    t.one("c1::mutex_bool_a_lock_unwrap_0_in_6325", || { let mut p0: Holder<Mutex<bool>> = Holder { id: 7, x: Mutex::new(true), name: "h".to_string() }; let r = format!("{:?}", { mutex_bool_a_lock_unwrap_0_in_6325(&p0) }); r });
    t.one("c1::mutex_opt_std_mem_take_mut_a_lock_unwr_in_6335", || { let mut p0: Holder<Mutex<Option<String>>> = Holder { id: 7, x: Mutex::new(Some("c".to_string())), name: "h".to_string() }; let r = format!("{:?}", { mutex_opt_std_mem_take_mut_a_lock_unwr_in_6335(&p0) }); r });
    t.one("c1::mutex_i32_let_mut_g_a_lock_unwrap_g_2__in_6345", || { let mut p0: Holder<Mutex<i32>> = Holder { id: 7, x: Mutex::new(3), name: "h".to_string() }; let r = format!("{:?}", { mutex_i32_let_mut_g_a_lock_unwrap_g_2__in_6345(&p0) }); r });
    t.one("c1::mutex_u8_a_lock_unwrap_2_in_6355", || { let mut p0: Holder<Mutex<u8>> = Holder { id: 7, x: Mutex::new(3), name: "h".to_string() }; let r = format!("{:?}", { mutex_u8_a_lock_unwrap_2_in_6355(&p0) }); r });
    t.one("c1::cell_kind_a_replace_1_in_6365", || { let mut p0: Holder<RefCell<Kind>> = Holder { id: 7, x: RefCell::new(Kind::Two(3)), name: "h".to_string() }; let r = format!("{:?}", { cell_kind_a_replace_1_in_6365(&p0) }); r });
    t.one("c1::cell_rc_a_take_6375", || { let mut p0: RefCell<Rc<Own>> = RefCell::new(Rc::new(Own::new(3, "c"))); let r = format!("{:?}", { cell_rc_a_take_6375(&p0) }); r });
    t.one("c1::cell_i32_a_swap_refcell_new_2_here_6385", || { let r = format!("{:?}", { cell_i32_a_swap_refcell_new_2_here_6385(1) }); r });
    t.one("c1::cell_pair_a_get_mut_1_6395", || { let mut p0: RefCell<Pair> = RefCell::new(Pair(3, 1)); let r = format!("{:?}", { cell_pair_a_get_mut_1_6395(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::mutex_string_a_into_inner_unwrap_6405", || { let r = format!("{:?}", { mutex_string_a_into_inner_unwrap_6405(Mutex::new("cc".to_string())) }); r });
    t.one("c1::optbox_pair_a_as_ref_map_x_let_x_x_k_6415", || { let mut p0: Option<Box<Pair>> = Some(Box::new(Pair(3, 1))); let r = format!("{:?}", { optbox_pair_a_as_ref_map_x_let_x_x_k_6415(&p0) }); r });
    t.one("c1::optbox_i32_a_as_deref_map_x_k_6425", || { let mut p0: Option<Box<i32>> = Some(Box::new(3)); let r = format!("{:?}", { optbox_i32_a_as_deref_map_x_k_6425(&p0) }); r });
    t.one("c1::optbox_kind_a_as_deref_in_6435", || { let mut p0: Holder<Option<Box<Kind>>> = Holder { id: 7, x: Some(Box::new(Kind::Two(3))), name: "h".to_string() }; let r = format!("{:?}", { optbox_kind_a_as_deref_in_6435(&p0) }); r });
    t.one("c1::optbox_boxed_if_let_some_x_a_let_x_x_k_el_6445", || { let mut p0: Option<Box<Box<Own>>> = Some(Box::new(Box::new(Own::new(3, "c")))); let r = format!("{:?}", { optbox_boxed_if_let_some_x_a_let_x_x_k_el_6445(&p0) }); r });
    t.one("c1::optbox_text_match_a_some_b_let_x_b_as_re_6455", || { let mut p0: Option<Box<&'static str>> = Some(Box::new("cc")); let r = format!("{:?}", { optbox_text_match_a_some_b_let_x_b_as_re_6455(&p0) }); r });
    t.one("c1::optbox_tup_a_take_map_x_x_6465", || { let mut p0: Option<Box<(i32, String)>> = Some(Box::new((3, "c".to_string()))); let r = format!("{:?}", { optbox_tup_a_take_map_x_x_6465(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::optbox_string_if_let_some_x_a_as_mut_x_1_6475", || { let mut p0: Option<Box<String>> = Some(Box::new("cc".to_string())); let r = format!("{:?}", { optbox_string_if_let_some_x_a_as_mut_x_1_6475(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::optbox_f64_if_let_some_x_a_x_1_6485", || { let mut p0: Option<Box<f64>> = Some(Box::new(3.5)); let r = format!("{:?}", { optbox_f64_if_let_some_x_a_x_1_6485(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::optbox_boxed_if_let_some_x_a_as_deref_mut_6495", || { let mut p0: Option<Box<Box<Own>>> = Some(Box::new(Box::new(Own::new(3, "c")))); let r = format!("{:?}", { optbox_boxed_if_let_some_x_a_as_deref_mut_6495(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::optbox_text_a_some_box_new_1_6505", || { let mut p0: Option<Box<&'static str>> = Some(Box::new("cc")); let r = format!("{:?}", { optbox_text_a_some_box_new_1_6505(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::optbox_tup_a_none_6515", || { let mut p0: Option<Box<(i32, String)>> = Some(Box::new((3, "c".to_string()))); let r = format!("{:?}", { optbox_tup_a_none_6515(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::optbox_own_a_unwrap_6525", || { let r = format!("{:?}", { optbox_own_a_unwrap_6525(Some(Box::new(Own::new(3, "c")))) }); r });
    t.one("c1::vecopt_tup_a_iter_flatten_count_in_6535", || { let mut p0: Holder<Vec<Option<(i32, String)>>> = Holder { id: 7, x: vec![Some((3, "c".to_string())), None, Some((1, "a".to_string()))], name: "h".to_string() }; let r = format!("{:?}", { vecopt_tup_a_iter_flatten_count_in_6535(&p0) }); r });
    t.one("c1::vecopt_string_a_iter_flatten_map_x_k_sum_i_in_6545", || { let mut p0: Holder<Vec<Option<String>>> = Holder { id: 7, x: vec![Some("cc".to_string()), None, Some("a".to_string())], name: "h".to_string() }; let r = format!("{:?}", { vecopt_string_a_iter_flatten_map_x_k_sum_i_in_6545(&p0) }); r });
    t.one("c1::vecopt_f64_a_iter_filter_x_x_is_none_co_in_6555", || { let mut p0: Holder<Vec<Option<f64>>> = Holder { id: 7, x: vec![Some(3.5), None, Some(1.0)], name: "h".to_string() }; let r = format!("{:?}", { vecopt_f64_a_iter_filter_x_x_is_none_co_in_6555(&p0) }); r });
    t.one("c1::vecopt_boxed_a_0_is_some_in_6565", || { let mut p0: Holder<Vec<Option<Box<Own>>>> = Holder { id: 7, x: vec![Some(Box::new(Own::new(3, "c"))), None, Some(Box::new(Own::new(1, "a")))], name: "h".to_string() }; let r = format!("{:?}", { vecopt_boxed_a_0_is_some_in_6565(&p0) }); r });
    t.one("c1::vecopt_kind_a_2_as_ref_6575", || { let mut p0: Vec<Option<Kind>> = vec![Some(Kind::Two(3)), None, Some(Kind::One)]; let r = format!("{:?}", { vecopt_kind_a_2_as_ref_6575(&p0) }); r });
    t.one("c1::vecopt_opt_match_a_1_some_x_k_none_1_in_6585", || { let mut p0: Holder<Vec<Option<Option<String>>>> = Holder { id: 7, x: vec![Some(Some("c".to_string())), None, Some(None)], name: "h".to_string() }; let r = format!("{:?}", { vecopt_opt_match_a_1_some_x_k_none_1_in_6585(&p0) }); r });
    t.one("c1::vecopt_f64_a_iter_cloned_collect_option_in_6595", || { let mut p0: Holder<Vec<Option<f64>>> = Holder { id: 7, x: vec![Some(3.5), None, Some(1.0)], name: "h".to_string() }; let r = format!("{:?}", { vecopt_f64_a_iter_cloned_collect_option_in_6595(&p0) }); r });
    t.one("c1::vecopt_own_a_0_clone_6605", || { let mut p0: Vec<Option<Own>> = vec![Some(Own::new(3, "c")), None, Some(Own::new(1, "a"))]; let r = format!("{:?}", { vecopt_own_a_0_clone_6605(&p0) }); r });
    t.one("c1::vecopt_text_a_0_take_6615", || { let mut p0: Vec<Option<&'static str>> = vec![Some("cc"), None, Some("a")]; let r = format!("{:?}", { vecopt_text_a_0_take_6615(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::vecopt_tup_a_1_some_2_here_6625", || { let r = format!("{:?}", { vecopt_tup_a_1_some_2_here_6625(1) }); r });
    t.one("c1::vecopt_string_a_0_none_here_6635", || { let r = format!("{:?}", { vecopt_string_a_0_none_here_6635(1) }); r });
    t.one("c1::vecopt_f64_if_let_some_x_mut_a_0_x_1_here_6645", || { let r = format!("{:?}", { vecopt_f64_if_let_some_x_mut_a_0_x_1_here_6645(1) }); r });
    t.one("c1::vecopt_boxed_if_let_some_some_x_a_get_mut_here_6655", || { let r = format!("{:?}", { vecopt_boxed_if_let_some_some_x_a_get_mut_here_6655(1) }); r });
    t.one("c1::vecopt_text_for_x_in_a_iter_mut_flatten__here_6665", || { let r = format!("{:?}", { vecopt_text_for_x_in_a_iter_mut_flatten__here_6665(1) }); r });
    t.one("c1::vecopt_tup_a_2_as_mut_map_x_x_0_is_some_here_6675", || { let r = format!("{:?}", { vecopt_tup_a_2_as_mut_map_x_x_0_is_some_here_6675(1) }); r });
    t.one("c1::vecopt_string_a_iter_mut_find_x_x_is_none__here_6685", || { let r = format!("{:?}", { vecopt_string_a_iter_mut_find_x_x_is_none__here_6685(1) }); r });
    t.one("c1::vecopt_pair_a_into_iter_collect_option_v_here_6695", || { let r = format!("{:?}", { vecopt_pair_a_into_iter_collect_option_v_here_6695(1) }); r });
    t.one("c1::vecopt_own_a_into_iter_filter_map_x_x_l_here_6705", || { let r = format!("{:?}", { vecopt_own_a_into_iter_filter_map_x_x_l_here_6705(1) }); r });
    t.one("c1::vecvec_tup_a_iter_map_r_r_len_collect_v_here_6715", || { let r = format!("{:?}", { vecvec_tup_a_iter_map_r_r_len_collect_v_here_6715(1) }); r });
    t.one("c1::vecvec_string_a_iter_flatten_map_x_k_sum_i_here_6725", || { let r = format!("{:?}", { vecvec_string_a_iter_flatten_map_x_k_sum_i_here_6725(1) }); r });
    t.one("c1::vecvec_tup_a_2_first_6735", || { let mut p0: Vec<Vec<(i32, String)>> = vec![vec![(3, "c".to_string()), (1, "a".to_string())], vec![], vec![(2, "b".to_string())]]; let r = format!("{:?}", { vecvec_tup_a_2_first_6735(&p0) }); r });
    t.one("c1::vecvec_own_a_iter_flat_map_r_r_iter_cou_6745", || { let mut p0: Vec<Vec<Own>> = vec![vec![Own::new(3, "c"), Own::new(1, "a")], vec![], vec![Own::new(2, "b")]]; let r = format!("{:?}", { vecvec_own_a_iter_flat_map_r_r_iter_cou_6745(&p0) }); r });
    t.one("c1::vecvec_pair_a_iter_any_r_r_is_empty_6755", || { let mut p0: Vec<Vec<Pair>> = vec![vec![Pair(3, 1), Pair(1, 2)], vec![], vec![Pair(2, 2)]]; let r = format!("{:?}", { vecvec_pair_a_iter_any_r_r_is_empty_6755(&p0) }); r });
    t.one("c1::vecvec_odd_a_concat_6765", || { let mut p0: Vec<Vec<Odd>> = vec![vec![Odd(3), Odd(-1)], vec![], vec![Odd(2)]]; let r = format!("{:?}", { vecvec_odd_a_concat_6765(&p0) }); r });
    t.one("c1::vecvec_boxed_a_0_clone_6775", || { let mut p0: Vec<Vec<Box<Own>>> = vec![vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a"))], vec![], vec![Box::new(Own::new(2, "b"))]]; let r = format!("{:?}", { vecvec_boxed_a_0_clone_6775(&p0) }); r });
    t.one("c1::vecvec_own_a_0_contains_1_6785", || { let mut p0: Vec<Vec<Own>> = vec![vec![Own::new(3, "c"), Own::new(1, "a")], vec![], vec![Own::new(2, "b")]]; let r = format!("{:?}", { vecvec_own_a_0_contains_1_6785(&p0) }); r });
    t.one("c1::vecvec_i32_let_mut_n_0_for_r_in_a_for_x_6795", || { let mut p0: Vec<Vec<i32>> = vec![vec![3, 1], vec![], vec![2]]; let r = format!("{:?}", { vecvec_i32_let_mut_n_0_for_r_in_a_for_x_6795(&p0) }); r });
    t.one("c1::vecvec_kind_a_0_push_2_6805", || { let mut p0: Vec<Vec<Kind>> = vec![vec![Kind::Two(3), Kind::One], vec![], vec![Kind::Named { a: 2, b: "b".to_string() }]]; let r = format!("{:?}", { vecvec_kind_a_0_push_2_6805(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::vecvec_opt_a_1_extend_0_1_here_6816", || { let r = format!("{:?}", { vecvec_opt_a_1_extend_0_1_here_6816(1) }); r });
    t.one("c1::vecvec_text_for_r_in_a_iter_mut_r_push_1_6826", || { let mut p0: Vec<Vec<&'static str>> = vec![vec!["cc", "a"], vec![], vec!["bé"]]; let r = format!("{:?}", { vecvec_text_for_r_in_a_iter_mut_r_push_1_6826(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::vecvec_tup_a_0_swap_0_1_6836", || { let mut p0: Vec<Vec<(i32, String)>> = vec![vec![(3, "c".to_string()), (1, "a".to_string())], vec![], vec![(2, "b".to_string())]]; let r = format!("{:?}", { vecvec_tup_a_0_swap_0_1_6836(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::vecvec_string_a_swap_0_2_in_6846", || { let mut p0: Holder<Vec<Vec<String>>> = Holder { id: 7, x: vec![vec!["cc".to_string(), "a".to_string()], vec![], vec!["bé".to_string()]], name: "h".to_string() }; let r = format!("{:?}", { vecvec_string_a_swap_0_2_in_6846(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::vecvec_pair_a_push_vec_0_6856", || { let mut p0: Vec<Vec<Pair>> = vec![vec![Pair(3, 1), Pair(1, 2)], vec![], vec![Pair(2, 2)]]; let r = format!("{:?}", { vecvec_pair_a_push_vec_0_6856(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::vecvec_i32_a_last_mut_unwrap_push_1_in_6866", || { let mut p0: Holder<Vec<Vec<i32>>> = Holder { id: 7, x: vec![vec![3, 1], vec![], vec![2]], name: "h".to_string() }; let r = format!("{:?}", { vecvec_i32_a_last_mut_unwrap_push_1_in_6866(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::vecvec_kind_a_remove_0_in_6876", || { let mut p0: Holder<Vec<Vec<Kind>>> = Holder { id: 7, x: vec![vec![Kind::Two(3), Kind::One], vec![], vec![Kind::Named { a: 2, b: "b".to_string() }]], name: "h".to_string() }; let r = format!("{:?}", { vecvec_kind_a_remove_0_in_6876(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::vecvec_boxed_std_mem_take_mut_a_0_6886", || { let mut p0: Vec<Vec<Box<Own>>> = vec![vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a"))], vec![], vec![Box::new(Own::new(2, "b"))]]; let r = format!("{:?}", { vecvec_boxed_std_mem_take_mut_a_0_6886(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::vecvec_text_let_r_mut_a_0_r_reverse_r_pu_here_6896", || { let r = format!("{:?}", { vecvec_text_let_r_mut_a_0_r_reverse_r_pu_here_6896(1) }); r });
    t.one("c1::vecvec_opt_a_into_iter_map_r_r_len_sum__here_6906", || { let r = format!("{:?}", { vecvec_opt_a_into_iter_map_r_r_len_sum__here_6906(1) }); r });
    t.one("c1::vecvec_kind_a_into_iter_next_unwrap_here_6916", || { let r = format!("{:?}", { vecvec_kind_a_into_iter_next_unwrap_here_6916(1) }); r });
    t.one("c1::one_boxed_let_x_a_k_in_6928", || { let mut p0: Holder<Box<Own>> = Holder { id: 7, x: Box::new(Own::new(3, "c")), name: "h".to_string() }; let r = format!("{:?}", { one_boxed_let_x_a_k_in_6928(&p0) }); r });
    t.one("c1::one_kind_let_x_a_k_6941", || { let mut p0: Kind = Kind::Two(3); let r = format!("{:?}", { one_kind_let_x_a_k_6941(&p0) }); r });
    t.one("c1::one_i32_let_x_a_p_in_6956", || { let mut p0: Holder<i32> = Holder { id: 7, x: 3, name: "h".to_string() }; let r = format!("{:?}", { one_i32_let_x_a_p_in_6956(&p0) }); r });
    t.one("c1::one_f64_let_x_a_p_6969", || { let mut p0: f64 = 3.5; let r = format!("{:?}", { one_f64_let_x_a_p_6969(&p0) }); r });
    t.one("c1::one_i32_a_clone_here_6980", || { let r = format!("{:?}", { one_i32_a_clone_here_6980(1) }); r });
    t.one("c1::one_u64_a_clone_in_6990", || { let mut p0: Holder<u64> = Holder { id: 7, x: 3, name: "h".to_string() }; let r = format!("{:?}", { one_u64_a_clone_in_6990(&p0) }); r });
    t.one("c1::one_string_a_clone_7000", || { let mut p0: String = "cc".to_string(); let r = format!("{:?}", { one_string_a_clone_7000(&p0) }); r });
    t.one("c1::one_pair_a_clone_in_7010", || { let mut p0: Holder<Pair> = Holder { id: 7, x: Pair(3, 1), name: "h".to_string() }; let r = format!("{:?}", { one_pair_a_clone_in_7010(&p0) }); r });
    t.one("c1::one_opt_a_clone_here_7021", || { let r = format!("{:?}", { one_opt_a_clone_here_7021(1) }); r });
    t.one("c1::one_kind_a_0_7032", || { let mut p0: Kind = Kind::Two(3); let r = format!("{:?}", { one_kind_a_0_7032(&p0) }); r });
    t.one("c1::one_list_a_0_7042", || { let mut p0: Vec<i32> = vec![3, 1]; let r = format!("{:?}", { one_list_a_0_7042(&p0) }); r });
    t.one("c1::one_arr_a_0_here_7052", || { let r = format!("{:?}", { one_arr_a_0_here_7052(1) }); r });
    t.one("c1::one_u8_a_0_in_7062", || { let mut p0: Holder<u8> = Holder { id: 7, x: 3, name: "h".to_string() }; let r = format!("{:?}", { one_u8_a_0_in_7062(&p0) }); r });
    t.one("c1::one_bool_a_0_7072", || { let mut p0: bool = true; let r = format!("{:?}", { one_bool_a_0_7072(&p0) }); r });
    t.one("c1::one_text_a_0_here_7082", || { let r = format!("{:?}", { one_text_a_0_here_7082(1) }); r });
    t.one("c1::one_tup_a_eq_1_7092", || { let mut p0: (i32, String) = (3, "c".to_string()); let r = format!("{:?}", { one_tup_a_eq_1_7092(&p0) }); r });
    t.one("c1::one_boxed_a_eq_1_in_7102", || { let mut p0: Holder<Box<Own>> = Holder { id: 7, x: Box::new(Own::new(3, "c")), name: "h".to_string() }; let r = format!("{:?}", { one_boxed_a_eq_1_in_7102(&p0) }); r });
    t.one("c1::one_i32_a_eq_1_7112", || { let mut p0: i32 = 3; let r = format!("{:?}", { one_i32_a_eq_1_7112(&p0) }); r });
    t.one("c1::one_u64_a_eq_1_here_7122", || { let r = format!("{:?}", { one_u64_a_eq_1_here_7122(1) }); r });
    t.one("c1::one_char_a_eq_1_in_7132", || { let mut p0: Holder<char> = Holder { id: 7, x: 'c', name: "h".to_string() }; let r = format!("{:?}", { one_char_a_eq_1_in_7132(&p0) }); r });
    t.one("c1::one_pair_a_eq_1_in_7144", || { let mut p0: Holder<Pair> = Holder { id: 7, x: Pair(3, 1), name: "h".to_string() }; let r = format!("{:?}", { one_pair_a_eq_1_in_7144(&p0) }); r });
    t.one("c1::one_list_a_2_in_7154", || { let mut p0: Holder<Vec<i32>> = Holder { id: 7, x: vec![3, 1], name: "h".to_string() }; let r = format!("{:?}", { one_list_a_2_in_7154(&p0) }); r });
    t.one("c1::one_dur_a_2_7164", || { let mut p0: Duration = Duration::from_millis(3); let r = format!("{:?}", { one_dur_a_2_7164(&p0) }); r });
    t.one("c1::one_usize_a_2_here_7174", || { let r = format!("{:?}", { one_usize_a_2_here_7174(1) }); r });
    t.one("c1::one_bool_a_2_in_7184", || { let mut p0: Holder<bool> = Holder { id: 7, x: true, name: "h".to_string() }; let r = format!("{:?}", { one_bool_a_2_in_7184(&p0) }); r });
    t.one("c1::one_own_a_2_7194", || { let mut p0: Own = Own::new(3, "c"); let r = format!("{:?}", { one_own_a_2_7194(&p0) }); r });
    t.one("c1::one_odd_a_2_in_7205", || { let mut p0: Holder<Odd> = Holder { id: 7, x: Odd(3), name: "h".to_string() }; let r = format!("{:?}", { one_odd_a_2_in_7205(&p0) }); r });
    t.one("c1::one_string_a_cmp_2_in_7215", || { let mut p0: Holder<String> = Holder { id: 7, x: "cc".to_string(), name: "h".to_string() }; let r = format!("{:?}", { one_string_a_cmp_2_in_7215(&p0) }); r });
    t.one("c1::one_kind_a_cmp_2_7225", || { let mut p0: Kind = Kind::Two(3); let r = format!("{:?}", { one_kind_a_cmp_2_7225(&p0) }); r });
    t.one("c1::one_opt_a_cmp_2_in_7236", || { let mut p0: Holder<Option<String>> = Holder { id: 7, x: Some("c".to_string()), name: "h".to_string() }; let r = format!("{:?}", { one_opt_a_cmp_2_in_7236(&p0) }); r });
    t.one("c1::one_arr_a_cmp_2_7246", || { let mut p0: [u8; 2] = [3, 1]; let r = format!("{:?}", { one_arr_a_cmp_2_7246(&p0) }); r });
    t.one("c1::one_u8_a_cmp_2_here_7256", || { let r = format!("{:?}", { one_u8_a_cmp_2_here_7256(1) }); r });
    t.one("c1::one_text_a_2_here_7266", || { let r = format!("{:?}", { one_text_a_2_here_7266(1) }); r });
    t.one("c1::one_odd_a_2_7277", || { let mut p0: Odd = Odd(3); let r = format!("{:?}", { one_odd_a_2_7277(&p0) }); r });
    t.one("c1::one_list_a_2_here_7287", || { let r = format!("{:?}", { one_list_a_2_here_7287(1) }); r });
    t.one("c1::one_arr_a_2_in_7297", || { let mut p0: Holder<[u8; 2]> = Holder { id: 7, x: [3, 1], name: "h".to_string() }; let r = format!("{:?}", { one_arr_a_2_in_7297(&p0) }); r });
    t.one("c1::one_usize_a_2_7307", || { let mut p0: usize = 3; let r = format!("{:?}", { one_usize_a_2_7307(&p0) }); r });
    t.one("c1::one_bool_a_2_here_7317", || { let r = format!("{:?}", { one_bool_a_2_here_7317(1) }); r });
    t.one("c1::one_pair_a_partial_cmp_1_here_7327", || { let r = format!("{:?}", { one_pair_a_partial_cmp_1_here_7327(1) }); r });
    t.one("c1::one_tup_a_partial_cmp_1_in_7337", || { let mut p0: Holder<(i32, String)> = Holder { id: 7, x: (3, "c".to_string()), name: "h".to_string() }; let r = format!("{:?}", { one_tup_a_partial_cmp_1_in_7337(&p0) }); r });
    t.one("c1::one_rc_a_partial_cmp_1_7347", || { let mut p0: Rc<Own> = Rc::new(Own::new(3, "c")); let r = format!("{:?}", { one_rc_a_partial_cmp_1_7347(&p0) }); r });
    t.one("c1::one_i32_a_partial_cmp_1_here_7357", || { let r = format!("{:?}", { one_i32_a_partial_cmp_1_here_7357(1) }); r });
    t.one("c1::one_u64_a_partial_cmp_1_in_7367", || { let mut p0: Holder<u64> = Holder { id: 7, x: 3, name: "h".to_string() }; let r = format!("{:?}", { one_u64_a_partial_cmp_1_in_7367(&p0) }); r });
    t.one("c1::one_i32_a_to_string_7377", || { let mut p0: i32 = 3; let r = format!("{:?}", { one_i32_a_to_string_7377(&p0) }); r });
    t.one("c1::one_f64_a_to_string_7387", || { let mut p0: f64 = 3.5; let r = format!("{:?}", { one_f64_a_to_string_7387(&p0) }); r });
    t.one("c1::one_string_a_to_string_here_7397", || { let r = format!("{:?}", { one_string_a_to_string_here_7397(1) }); r });
    t.one("c1::one_boxed_a_to_string_in_7407", || { let mut p0: Holder<Box<Own>> = Holder { id: 7, x: Box::new(Own::new(3, "c")), name: "h".to_string() }; let r = format!("{:?}", { one_boxed_a_to_string_in_7407(&p0) }); r });
    t.one("c1::one_i32_format_a_6_a_6_a_6_here_7419", || { let r = format!("{:?}", { one_i32_format_a_6_a_6_a_6_here_7419(1) }); r });
    t.one("c1::one_bool_format_a_6_a_6_a_6_here_7434", || { let r = format!("{:?}", { one_bool_format_a_6_a_6_a_6_here_7434(1) }); r });
    t.one("c1::one_i32_format_a_a_7449", || { let mut p0: i32 = 3; let r = format!("{:?}", { one_i32_format_a_a_7449(&p0) }); r });
    t.one("c1::one_f64_format_a_a_7464", || { let mut p0: f64 = 3.5; let r = format!("{:?}", { one_f64_format_a_a_7464(&p0) }); r });
    t.one("c1::one_char_a_7477", || { let mut p0: char = 'c'; let r = format!("{:?}", { one_char_a_7477(&p0) }); r });
    t.one("c1::one_arr_a_in_7487", || { let mut p0: Holder<[u8; 2]> = Holder { id: 7, x: [3, 1], name: "h".to_string() }; let r = format!("{:?}", { one_arr_a_in_7487(&p0) }); r });
    t.one("c1::one_usize_a_7497", || { let mut p0: usize = 3; let r = format!("{:?}", { one_usize_a_7497(&p0) }); r });
    t.one("c1::one_bool_a_a_7507", || { let mut p0: bool = true; let r = format!("{:?}", { one_bool_a_a_7507(&p0) }); r });
    t.one("c1::one_pair_a_a_in_7517", || { let mut p0: Holder<Pair> = Holder { id: 7, x: Pair(3, 1), name: "h".to_string() }; let r = format!("{:?}", { one_pair_a_a_in_7517(&p0) }); r });
    t.one("c1::one_u8_a_a_7527", || { let mut p0: u8 = 3; let r = format!("{:?}", { one_u8_a_a_7527(&p0) }); r });
    t.one("c1::one_u8_vec_a_clone_a_clone_7537", || { let mut p0: u8 = 3; let r = format!("{:?}", { one_u8_vec_a_clone_a_clone_7537(&p0) }); r });
    t.one("c1::one_f64_vec_a_clone_a_clone_here_7547", || { let r = format!("{:?}", { one_f64_vec_a_clone_a_clone_here_7547(1) }); r });
    t.one("c1::one_string_vec_a_clone_a_clone_in_7557", || { let mut p0: Holder<String> = Holder { id: 7, x: "cc".to_string(), name: "h".to_string() }; let r = format!("{:?}", { one_string_vec_a_clone_a_clone_in_7557(&p0) }); r });
    t.one("c1::one_kind_vec_a_clone_a_clone_here_7567", || { let r = format!("{:?}", { one_kind_vec_a_clone_a_clone_here_7567(1) }); r });
    t.one("c1::one_opt_vec_a_clone_a_clone_in_7577", || { let mut p0: Holder<Option<String>> = Holder { id: 7, x: Some("c".to_string()), name: "h".to_string() }; let r = format!("{:?}", { one_opt_vec_a_clone_a_clone_in_7577(&p0) }); r });
    t.one("c1::one_arr_vec_a_clone_a_clone_7587", || { let mut p0: [u8; 2] = [3, 1]; let r = format!("{:?}", { one_arr_vec_a_clone_a_clone_7587(&p0) }); r });
    t.one("c1::one_u64_vec_a_clone_3_7597", || { let mut p0: u64 = 3; let r = format!("{:?}", { one_u64_vec_a_clone_3_7597(&p0) }); r });
    t.one("c1::one_char_vec_a_clone_3_here_7607", || { let r = format!("{:?}", { one_char_vec_a_clone_3_here_7607(1) }); r });
    t.one("c1::one_pair_vec_a_clone_3_7617", || { let mut p0: Pair = Pair(3, 1); let r = format!("{:?}", { one_pair_vec_a_clone_3_7617(&p0) }); r });
    t.one("c1::one_tup_vec_a_clone_3_here_7627", || { let r = format!("{:?}", { one_tup_vec_a_clone_3_here_7627(1) }); r });
    t.one("c1::one_boxed_vec_a_clone_3_in_7637", || { let mut p0: Holder<Box<Own>> = Holder { id: 7, x: Box::new(Own::new(3, "c")), name: "h".to_string() }; let r = format!("{:?}", { one_boxed_vec_a_clone_3_in_7637(&p0) }); r });
    t.one("c1::one_boxed_some_a_7647", || { let mut p0: Box<Own> = Box::new(Own::new(3, "c")); let r = format!("{:?}", { one_boxed_some_a_7647(&p0) }); r });
    t.one("c1::one_kind_some_a_in_7657", || { let mut p0: Holder<Kind> = Holder { id: 7, x: Kind::Two(3), name: "h".to_string() }; let r = format!("{:?}", { one_kind_some_a_in_7657(&p0) }); r });
    t.one("c1::one_string_1_a_1_7667", || { let mut p0: String = "cc".to_string(); let r = format!("{:?}", { one_string_1_a_1_7667(&p0) }); r });
    t.one("c1::one_pair_1_a_1_7677", || { let mut p0: Pair = Pair(3, 1); let r = format!("{:?}", { one_pair_1_a_1_7677(&p0) }); r });
    t.one("c1::one_own_a_1_7687", || { let mut p0: Own = Own::new(3, "c"); let r = format!("{:?}", { one_own_a_1_7687(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::one_f64_a_1_in_7697", || { let mut p0: Holder<f64> = Holder { id: 7, x: 3.5, name: "h".to_string() }; let r = format!("{:?}", { one_f64_a_1_in_7697(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::one_boxed_a_1_7707", || { let mut p0: Box<Own> = Box::new(Own::new(3, "c")); let r = format!("{:?}", { one_boxed_a_1_7707(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::one_kind_std_mem_replace_mut_a_1_7717", || { let mut p0: Kind = Kind::Two(3); let r = format!("{:?}", { one_kind_std_mem_replace_mut_a_1_7717(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::one_tup_std_mem_replace_mut_a_1_here_7727", || { let r = format!("{:?}", { one_tup_std_mem_replace_mut_a_1_here_7727(1) }); r });
    t.one("c1::one_i32_std_mem_replace_mut_a_1_in_7737", || { let mut p0: Holder<i32> = Holder { id: 7, x: 3, name: "h".to_string() }; let r = format!("{:?}", { one_i32_std_mem_replace_mut_a_1_in_7737(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::one_pair_std_mem_swap_mut_a_mut_2_7748", || { let mut p0: Pair = Pair(3, 1); let r = format!("{:?}", { one_pair_std_mem_swap_mut_a_mut_2_7748(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::one_boxed_std_mem_swap_mut_a_mut_2_here_7758", || { let r = format!("{:?}", { one_boxed_std_mem_swap_mut_a_mut_2_here_7758(1) }); r });
    t.one("c1::one_own_std_mem_swap_mut_a_mut_2_in_7768", || { let mut p0: Holder<Own> = Holder { id: 7, x: Own::new(3, "c"), name: "h".to_string() }; let r = format!("{:?}", { one_own_std_mem_swap_mut_a_mut_2_in_7768(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::one_usize_std_mem_take_mut_a_in_7778", || { let mut p0: Holder<usize> = Holder { id: 7, x: 3, name: "h".to_string() }; let r = format!("{:?}", { one_usize_std_mem_take_mut_a_in_7778(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::one_char_std_mem_take_mut_a_7788", || { let mut p0: char = 'c'; let r = format!("{:?}", { one_char_std_mem_take_mut_a_7788(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::one_own_std_mem_take_mut_a_in_7798", || { let mut p0: Holder<Own> = Holder { id: 7, x: Own::new(3, "c"), name: "h".to_string() }; let r = format!("{:?}", { one_own_std_mem_take_mut_a_in_7798(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::one_tup_std_mem_take_mut_a_7808", || { let mut p0: (i32, String) = (3, "c".to_string()); let r = format!("{:?}", { one_tup_std_mem_take_mut_a_7808(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::one_boxed_std_mem_take_mut_a_here_7818", || { let r = format!("{:?}", { one_boxed_std_mem_take_mut_a_here_7818(1) }); r });
    t.one("c1::one_i32_a_2_7828", || { let mut p0: i32 = 3; let r = format!("{:?}", { one_i32_a_2_7828(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::one_u8_a_a_2_1_7838", || { let mut p0: u8 = 3; let r = format!("{:?}", { one_u8_a_a_2_1_7838(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::one_usize_a_clone_from_2_7848", || { let mut p0: usize = 3; let r = format!("{:?}", { one_usize_a_clone_from_2_7848(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::one_bool_a_clone_from_2_in_7858", || { let mut p0: Holder<bool> = Holder { id: 7, x: true, name: "h".to_string() }; let r = format!("{:?}", { one_bool_a_clone_from_2_in_7858(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::one_own_a_clone_from_2_7868", || { let mut p0: Own = Own::new(3, "c"); let r = format!("{:?}", { one_own_a_clone_from_2_7868(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::one_odd_a_clone_from_2_in_7879", || { let mut p0: Holder<Odd> = Holder { id: 7, x: Odd(3), name: "h".to_string() }; let r = format!("{:?}", { one_odd_a_clone_from_2_in_7879(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::one_boxed_a_clone_from_2_7889", || { let mut p0: Box<Own> = Box::new(Own::new(3, "c")); let r = format!("{:?}", { one_boxed_a_clone_from_2_7889(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c1::one_dur_a_clone_from_2_here_7899", || { let r = format!("{:?}", { one_dur_a_clone_from_2_here_7899(1) }); r });
    t.one("c1::one_tup_a_7909", || { let r = format!("{:?}", { one_tup_a_7909((3, "c".to_string())) }); r });
    t.one("c1::one_own_a_7919", || { let r = format!("{:?}", { one_own_a_7919(Own::new(3, "c")) }); r });
    t.one("c1::one_i32_some_a_7931", || { let r = format!("{:?}", { one_i32_some_a_7931(3) }); r });
    t.one("c1::one_pair_a_1_here_7941", || { let r = format!("{:?}", { one_pair_a_1_here_7941(1) }); r });
    t.one("c1::one_own_a_1_7951", || { let r = format!("{:?}", { one_own_a_1_7951(Own::new(3, "c")) }); r });
    t.one("c1::one_boxed_vec_a_7961", || { let r = format!("{:?}", { one_boxed_vec_a_7961(Box::new(Own::new(3, "c"))) }); r });
    t.one("c1::one_kind_vec_a_here_7971", || { let r = format!("{:?}", { one_kind_vec_a_here_7971(1) }); r });
    t.one("c1::one_string_box_new_a_7981", || { let r = format!("{:?}", { one_string_box_new_a_7981("cc".to_string()) }); r });
    t.one("c1::one_pair_box_new_a_here_7991", || { let r = format!("{:?}", { one_pair_box_new_a_here_7991(1) }); r });
    t.one("c1::one_text_ok_a_8001", || { let r = format!("{:?}", { one_text_ok_a_8001("cc") }); r });
    t.one("c1::one_opt_ok_a_here_8011", || { let r = format!("{:?}", { one_opt_ok_a_here_8011(1) }); r });
    t.one("c1::one_f64_holder_id_1_x_a_name_string__here_8021", || { let r = format!("{:?}", { one_f64_holder_id_1_x_a_name_string__here_8021(1) }); r });
    t.one("c1::one_string_let_f_move_a_f_here_8031", || { let r = format!("{:?}", { one_string_let_f_move_a_f_here_8031(1) }); r });
    t.one("c1::one_tup_let_f_move_a_f_here_8041", || { let r = format!("{:?}", { one_tup_let_f_move_a_f_here_8041(1) }); r });
    t.one("c1::one_kind_let_b_a_b_8051", || { let r = format!("{:?}", { one_kind_let_b_a_b_8051(Kind::Two(3)) }); r });
    t.one("c1::one_boxed_let_b_a_b_8061", || { let r = format!("{:?}", { one_boxed_let_b_a_b_8061(Box::new(Own::new(3, "c"))) }); r });
    t.one("c1::one_own_a_max_1_8071", || { let r = format!("{:?}", { one_own_a_max_1_8071(Own::new(3, "c")) }); r });
    t.one("c1::one_opt_a_max_1_8081", || { let r = format!("{:?}", { one_opt_a_max_1_8081(Some("c".to_string())) }); r });
}
