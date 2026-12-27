#![allow(warnings)]
use crate::kinds::*;
pub fn optbox_boxed_if_let_some_x_a_let_x_x_k_el_in_6447(h: &Holder<Option<Box<Box<Own>>>>) -> i64 { if let Some(x) = (&h.x) { let x = &**x; x.n } else { 0 } }
pub fn optbox_text_match_a_some_b_let_x_b_as_re_6455(a: &Option<Box<&'static str>>) -> i64 { match a { Some(b) => { let x = b.as_ref(); x.len() as i64 } None => 0 } }
pub fn optbox_pair_a_take_map_x_x_here_6463(_n: i32) -> (Option<Pair>, Option<Box<Pair>>) { #[allow(unused_mut)] let mut a: Option<Box<Pair>> = Some(Box::new(Pair(3, 1))); let r = { a.take().map(|x| *x) }; (r, a) }
pub fn optbox_boxed_if_let_some_x_a_as_mut_x_1_in_6471(h: &mut Holder<Option<Box<Box<Own>>>>) { if let Some(x) = h.x.as_mut() { **x = Box::new(Own::new(1, "a")); } }
pub fn optbox_own_if_let_some_x_a_x_1_here_6479(_n: i32) -> ((), Option<Box<Own>>) { let mut v: Option<Box<Own>> = Some(Box::new(Own::new(3, "c"))); let r = { let a = &mut v; if let Some(x) = a { **x = Own::new(1, "a"); } }; (r, v) }
pub fn optbox_f64_if_let_some_x_a_x_1_in_6487(h: &mut Holder<Option<Box<f64>>>) { if let Some(x) = (&mut h.x) { **x = 1.0; } }
pub fn optbox_boxed_if_let_some_x_a_as_deref_mut_6495(a: &mut Option<Box<Box<Own>>>) { if let Some(x) = a.as_deref_mut() { *x = Box::new(Own::new(1, "a")); } }
pub fn optbox_own_a_some_box_new_1_here_6503(_n: i32) -> ((), Option<Box<Own>>) { let mut v: Option<Box<Own>> = Some(Box::new(Own::new(3, "c"))); let r = { let a = &mut v; *a = Some(Box::new(Own::new(1, "a"))); }; (r, v) }
pub fn optbox_f64_a_none_in_6511(h: &mut Holder<Option<Box<f64>>>) { *(&mut h.x) = None; }
pub fn optbox_opt_a_map_x_x_here_6519(_n: i32) -> Option<Option<String>> { #[allow(unused_mut)] let mut a: Option<Box<Option<String>>> = Some(Box::new(Some("c".to_string()))); a.map(|x| *x) }
pub fn optbox_text_a_unwrap_6527(a: Option<Box<&'static str>>) -> &'static str { *a.unwrap() }
pub fn vecopt_tup_a_iter_flatten_count_in_6535(h: &Holder<Vec<Option<(i32, String)>>>) -> usize { h.x.iter().flatten().count() }
pub fn vecopt_i32_a_iter_flatten_map_x_k_sum_i_here_6543(_n: i32) -> (i64, Vec<Option<i32>>) { #[allow(unused_mut)] let mut a: Vec<Option<i32>> = vec![Some(3), None, Some(1)]; let r = { a.iter().flatten().map(|x| *x as i64).sum::<i64>() }; (r, a) }
pub fn vecopt_text_a_iter_flatten_map_x_k_sum_i_in_6551(h: &Holder<Vec<Option<&'static str>>>) -> i64 { h.x.iter().flatten().map(|x| x.len() as i64).sum::<i64>() }
pub fn vecopt_tup_a_iter_filter_x_x_is_none_co_6559(a: &Vec<Option<(i32, String)>>) -> usize { a.iter().filter(|x| x.is_none()).count() }
pub fn vecopt_i32_a_0_is_some_here_6567(_n: i32) -> (bool, Vec<Option<i32>>) { #[allow(unused_mut)] let mut a: Vec<Option<i32>> = vec![Some(3), None, Some(1)]; let r = { a[0].is_some() }; (r, a) }
pub fn vecopt_kind_a_2_as_ref_6575<'a>(a: &'a Vec<Option<Kind>>) -> Option<&'a Kind> { a[2].as_ref() }
pub fn vecopt_opt_match_a_1_some_x_k_none_1_6583(a: &Vec<Option<Option<String>>>) -> i64 { match &a[1] { Some(x) => x.iter().count() as i64, None => -1 } }
pub fn vecopt_u64_a_iter_cloned_collect_option_6591(a: &Vec<Option<u64>>) -> bool { a.iter().cloned().collect::<Option<Vec<u64>>>().is_none() }
pub fn vecopt_char_a_0_clone_6599(a: &Vec<Option<char>>) -> Option<char> { a[0].clone() }
pub fn vecopt_own_a_0_clone_in_6607(h: &Holder<Vec<Option<Own>>>) -> Option<Own> { h.x[0].clone() }
pub fn vecopt_text_a_0_take_6615(a: &mut Vec<Option<&'static str>>) -> Option<&'static str> { a[0].take() }
pub fn vecopt_pair_a_1_some_2_in_6623(h: &mut Holder<Vec<Option<Pair>>>) { h.x[1] = Some(Pair(2, 2)); }
pub fn vecopt_i32_a_0_none_6631(a: &mut Vec<Option<i32>>) { a[0] = None; }
pub fn vecopt_text_if_let_some_x_mut_a_0_x_1_6639(a: &mut Vec<Option<&'static str>>) { if let Some(x) = &mut a[0] { *x = "a"; } }
pub fn vecopt_pair_if_let_some_some_x_a_get_mut_6647(a: &mut Vec<Option<Pair>>) { if let Some(Some(x)) = a.get_mut(2) { *x = Pair(3, 1); } }
pub fn vecopt_boxed_if_let_some_some_x_a_get_mut_here_6655(_n: i32) -> ((), Vec<Option<Box<Own>>>) { #[allow(unused_mut)] let mut a: Vec<Option<Box<Own>>> = vec![Some(Box::new(Own::new(3, "c"))), None, Some(Box::new(Own::new(1, "a")))]; let r = { if let Some(Some(x)) = a.get_mut(2) { *x = Box::new(Own::new(3, "c")); } }; (r, a) }
pub fn vecopt_own_for_x_in_a_iter_mut_flatten__in_6663(h: &mut Holder<Vec<Option<Own>>>) { for x in h.x.iter_mut().flatten() { *x = Own::new(1, "a"); } }
pub fn vecopt_pair_a_2_as_mut_map_x_x_0_is_some_6671(a: &mut Vec<Option<Pair>>) -> bool { a[2].as_mut().map(|x| *x = Pair(3, 1)).is_some() }
pub fn vecopt_boxed_a_iter_mut_find_x_x_is_none__6679(a: &mut Vec<Option<Box<Own>>>) -> bool { a.iter_mut().find(|x| x.is_none()).map(|x| *x = Some(Box::new(Own::new(1, "a")))).is_some() }
pub fn vecopt_own_a_into_iter_flatten_collect__6687(a: Vec<Option<Own>>) -> Vec<Own> { a.into_iter().flatten().collect::<Vec<_>>() }
pub fn vecopt_pair_a_into_iter_collect_option_v_here_6695(_n: i32) -> Option<Vec<Pair>> { #[allow(unused_mut)] let mut a: Vec<Option<Pair>> = vec![Some(Pair(3, 1)), None, Some(Pair(1, 2))]; a.into_iter().collect::<Option<Vec<_>>>() }
pub fn vecopt_string_a_into_iter_filter_map_x_x_l_6703(a: Vec<Option<String>>) -> Option<String> { a.into_iter().filter_map(|x| x).last() }
pub fn vecvec_pair_a_iter_map_r_r_len_collect_v_6711(a: &Vec<Vec<Pair>>) -> Vec<usize> { a.iter().map(|r| r.len()).collect::<Vec<_>>() }
pub fn vecvec_boxed_a_iter_flatten_map_x_k_sum_i_6719(a: &Vec<Vec<Box<Own>>>) -> i64 { a.iter().flatten().map(|x| x.n).sum::<i64>() }
pub fn vecvec_own_a_0_1_6727<'a>(a: &'a Vec<Vec<Own>>) -> &'a Own { &a[0][1] }
pub fn vecvec_tup_a_2_first_6735<'a>(a: &'a Vec<Vec<(i32, String)>>) -> Option<&'a (i32, String)> { a[2].first() }
pub fn vecvec_string_a_iter_flat_map_r_r_iter_cou_6743(a: &Vec<Vec<String>>) -> usize { a.iter().flat_map(|r| r.iter()).count() }
pub fn vecvec_kind_a_iter_any_r_r_is_empty_6751(a: &Vec<Vec<Kind>>) -> bool { a.iter().any(|r| r.is_empty()) }
pub fn vecvec_tup_a_iter_any_r_r_is_empty_here_6759(_n: i32) -> (bool, Vec<Vec<(i32, String)>>) { #[allow(unused_mut)] let mut a: Vec<Vec<(i32, String)>> = vec![vec![(3, "c".to_string()), (1, "a".to_string())], vec![], vec![(2, "b".to_string())]]; let r = { a.iter().any(|r| r.is_empty()) }; (r, a) }
pub fn vecvec_odd_a_concat_in_6767(h: &Holder<Vec<Vec<Odd>>>) -> Vec<Odd> { h.x.concat() }
pub fn vecvec_boxed_a_0_clone_6775(a: &Vec<Vec<Box<Own>>>) -> Vec<Box<Own>> { a[0].clone() }
pub fn vecvec_text_a_0_contains_1_6783(a: &Vec<Vec<&'static str>>) -> bool { a[0].contains(&"a") }
pub fn vecvec_opt_let_mut_n_0_for_r_in_a_for_x_6791(a: &Vec<Vec<Option<String>>>) -> i64 { { let mut n = 0; for r in a { for x in r { n = n * 2 + x.iter().count() as i64; } } n } }
pub fn vecvec_string_let_mut_n_0_for_r_in_a_for_x_here_6799(_n: i32) -> (i64, Vec<Vec<String>>) { let mut v: Vec<Vec<String>> = vec![vec!["cc".to_string(), "a".to_string()], vec![], vec!["bé".to_string()]]; let r = { let a = &v; { let mut n = 0; for r in a { for x in r { n = n * 2 + x.len() as i64; } } n } }; (r, v) }
pub fn vecvec_f64_a_0_1_0_6808(a: &mut Vec<Vec<f64>>) { a[0][1] = 3.5; }
pub fn vecvec_opt_a_1_extend_0_1_here_6816(_n: i32) -> ((), Vec<Vec<Option<String>>>) { #[allow(unused_mut)] let mut a: Vec<Vec<Option<String>>> = vec![vec![Some("c".to_string()), None], vec![], vec![Some("b".to_string())]]; let r = { a[1].extend([Some("c".to_string()), None]); }; (r, a) }
pub fn vecvec_own_for_r_in_a_iter_mut_r_push_1_6824(a: &mut Vec<Vec<Own>>) { for r in a.iter_mut() { r.push(Own::new(1, "a")); } }
pub fn vecvec_f64_for_r_in_a_iter_mut_for_x_in_in_6832(h: &mut Holder<Vec<Vec<f64>>>) { for r in h.x.iter_mut() { for x in r.iter_mut() { *x = 1.0; } } }
pub fn vecvec_boxed_a_0_swap_0_1_6840(a: &mut Vec<Vec<Box<Own>>>) { a[0].swap(0, 1); }
pub fn vecvec_own_a_swap_0_2_here_6848(_n: i32) -> ((), Vec<Vec<Own>>) { #[allow(unused_mut)] let mut a: Vec<Vec<Own>> = vec![vec![Own::new(3, "c"), Own::new(1, "a")], vec![], vec![Own::new(2, "b")]]; let r = { a.swap(0, 2); }; (r, a) }
pub fn vecvec_pair_a_push_vec_0_6856(a: &mut Vec<Vec<Pair>>) { a.push(vec![Pair(3, 1)]); }
pub fn vecvec_boxed_a_last_mut_unwrap_push_1_here_6864(_n: i32) -> ((), Vec<Vec<Box<Own>>>) { #[allow(unused_mut)] let mut a: Vec<Vec<Box<Own>>> = vec![vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a"))], vec![], vec![Box::new(Own::new(2, "b"))]]; let r = { a.last_mut().unwrap().push(Box::new(Own::new(1, "a"))); }; (r, a) }
pub fn vecvec_text_a_remove_0_6872(a: &mut Vec<Vec<&'static str>>) -> Vec<&'static str> { a.remove(0) }
pub fn vecvec_pair_a_iter_mut_for_each_r_r_clea_in_6880(h: &mut Holder<Vec<Vec<Pair>>>) { h.x.iter_mut().for_each(|r| r.clear()); }
pub fn vecvec_i32_std_mem_take_mut_a_0_6888(a: &mut Vec<Vec<i32>>) -> Vec<i32> { std::mem::take(&mut a[0]) }
pub fn vecvec_text_let_r_mut_a_0_r_reverse_r_pu_here_6896(_n: i32) -> (usize, Vec<Vec<&'static str>>) { #[allow(unused_mut)] let mut a: Vec<Vec<&'static str>> = vec![vec!["cc", "a"], vec![], vec!["bé"]]; let r = { { let r = &mut a[0]; r.reverse(); r.push("cc"); r.len() } }; (r, a) }
pub fn vecvec_tup_a_into_iter_flatten_collect__here_6904(_n: i32) -> Vec<(i32, String)> { #[allow(unused_mut)] let mut a: Vec<Vec<(i32, String)>> = vec![vec![(3, "c".to_string()), (1, "a".to_string())], vec![], vec![(2, "b".to_string())]]; a.into_iter().flatten().collect::<Vec<_>>() }
pub fn vecvec_own_a_into_iter_next_unwrap_6912(a: Vec<Vec<Own>>) -> Vec<Own> { a.into_iter().next().unwrap() }
pub fn one_pair_let_x_a_k_here_6920(_n: i32) -> (i64, Pair) { #[allow(unused_mut)] let mut a: Pair = Pair(3, 1); let r = { { let x = a; x.0 as i64 } }; (r, a) }
pub fn one_i32_let_x_a_k_in_6931(h: &Holder<i32>) -> i64 { { let x = (&h.x); *x as i64 } }
pub fn one_kind_let_x_a_k_6941(a: &Kind) -> i64 { { let x = a; x.size() } }
pub fn one_boxed_let_x_a_p_in_6953(h: &Holder<Box<Own>>) -> bool { { let x = (&h.x); x.n > 1 } }
pub fn one_text_let_x_a_p_here_6964(_n: i32) -> (bool, &'static str) { #[allow(unused_mut)] let mut a: &'static str = "cc"; let r = { { let x = a; x.len() > 1 } }; (r, a) }
pub fn one_pair_let_x_a_p_in_6974(h: &Holder<Pair>) -> bool { { let x = (&h.x); x.0 > 1 } }
pub fn one_u8_a_clone_6982(a: &u8) -> u8 { a.clone() }
pub fn one_u64_a_clone_in_6990(h: &Holder<u64>) -> u64 { h.x.clone() }
pub fn one_char_a_clone_here_6998(_n: i32) -> (char, char) { #[allow(unused_mut)] let mut a: char = 'c'; let r = { a.clone() }; (r, a) }
pub fn one_own_a_clone_here_7006(_n: i32) -> (Own, Own) { #[allow(unused_mut)] let mut a: Own = Own::new(3, "c"); let r = { a.clone() }; (r, a) }
pub fn one_odd_a_clone_7014(a: &Odd) -> Odd { a.clone() }
pub fn one_list_a_clone_here_7024(_n: i32) -> (Vec<i32>, Vec<i32>) { #[allow(unused_mut)] let mut a: Vec<i32> = vec![3, 1]; let r = { a.clone() }; (r, a) }
pub fn one_kind_a_0_7032(a: &Kind) -> bool { *a == Kind::Two(3) }
pub fn one_opt_a_0_here_7040(_n: i32) -> (bool, Option<String>) { let mut v: Option<String> = Some("c".to_string()); let r = { let a = &v; *a == Some("c".to_string()) }; (r, v) }
pub fn one_rc_a_0_7048(a: &Rc<Own>) -> bool { *a == Rc::new(Own::new(3, "c")) }
pub fn one_dur_a_0_in_7056(h: &Holder<Duration>) -> bool { *(&h.x) == Duration::from_millis(3) }
pub fn one_usize_a_0_here_7064(_n: i32) -> (bool, usize) { let mut v: usize = 3; let r = { let a = &v; *a == 3 }; (r, v) }
pub fn one_bool_a_0_7072(a: &bool) -> bool { *a == true }
pub fn one_string_a_0_in_7080(h: &Holder<String>) -> bool { *(&h.x) == "cc".to_string() }
pub fn one_pair_a_0_here_7088(_n: i32) -> (bool, Pair) { let mut v: Pair = Pair(3, 1); let r = { let a = &v; *a == Pair(3, 1) }; (r, v) }
pub fn one_opt_a_eq_1_in_7096(h: &Holder<Option<String>>) -> bool { h.x.eq(&None) }
pub fn one_rc_a_eq_1_here_7104(_n: i32) -> (bool, Rc<Own>) { #[allow(unused_mut)] let mut a: Rc<Own> = Rc::new(Own::new(3, "c")); let r = { a.eq(&Rc::new(Own::new(1, "a"))) }; (r, a) }
pub fn one_i32_a_eq_1_7112(a: &i32) -> bool { a.eq(&1) }
pub fn one_usize_a_eq_1_in_7120(h: &Holder<usize>) -> bool { h.x.eq(&1) }
pub fn one_bool_a_eq_1_here_7128(_n: i32) -> (bool, bool) { #[allow(unused_mut)] let mut a: bool = true; let r = { a.eq(&false) }; (r, a) }
pub fn one_text_a_eq_1_7136(a: &&'static str) -> bool { a.eq(&"a") }
pub fn one_kind_a_eq_1_here_7146(_n: i32) -> (bool, Kind) { #[allow(unused_mut)] let mut a: Kind = Kind::Two(3); let r = { a.eq(&Kind::One) }; (r, a) }
pub fn one_list_a_2_in_7154(h: &Holder<Vec<i32>>) -> bool { *(&h.x) != vec![2, 2, 2] }
pub fn one_arr_a_2_here_7162(_n: i32) -> (bool, [u8; 2]) { let mut v: [u8; 2] = [3, 1]; let r = { let a = &v; *a != [2, 9] }; (r, v) }
pub fn one_u8_a_2_7170(a: &u8) -> bool { *a != 2 }
pub fn one_u64_a_2_in_7178(h: &Holder<u64>) -> bool { *(&h.x) != 2 }
pub fn one_char_a_2_here_7186(_n: i32) -> (bool, char) { let mut v: char = 'c'; let r = { let a = &v; *a != 'ß' }; (r, v) }
pub fn one_own_a_2_7194(a: &Own) -> bool { *a != Own::new(2, "b") }
pub fn one_odd_a_2_7203(a: &Odd) -> bool { *a != Odd(2) }
pub fn one_char_a_cmp_2_here_7211(_n: i32) -> (Ordering, char) { #[allow(unused_mut)] let mut a: char = 'c'; let r = { a.cmp(&'ß') }; (r, a) }
pub fn one_own_a_cmp_2_7219(a: &Own) -> Ordering { a.cmp(&Own::new(2, "b")) }
pub fn one_odd_a_cmp_2_7228(a: &Odd) -> Ordering { a.cmp(&Odd(2)) }
pub fn one_opt_a_cmp_2_in_7236(h: &Holder<Option<String>>) -> Ordering { h.x.cmp(&Some("b".to_string())) }
pub fn one_rc_a_cmp_2_here_7244(_n: i32) -> (Ordering, Rc<Own>) { #[allow(unused_mut)] let mut a: Rc<Own> = Rc::new(Own::new(3, "c")); let r = { a.cmp(&Rc::new(Own::new(2, "b"))) }; (r, a) }
pub fn one_i32_a_cmp_2_7252(a: &i32) -> Ordering { a.cmp(&2) }
pub fn one_usize_a_cmp_2_in_7260(h: &Holder<usize>) -> Ordering { h.x.cmp(&2) }
pub fn one_own_a_2_7268(a: &Own) -> bool { *a < Own::new(2, "b") }
pub fn one_odd_a_2_7277(a: &Odd) -> bool { *a < Odd(2) }
pub fn one_opt_a_2_in_7285(h: &Holder<Option<String>>) -> bool { *(&h.x) < Some("b".to_string()) }
pub fn one_rc_a_2_here_7293(_n: i32) -> (bool, Rc<Own>) { let mut v: Rc<Own> = Rc::new(Own::new(3, "c")); let r = { let a = &v; *a < Rc::new(Own::new(2, "b")) }; (r, v) }
pub fn one_i32_a_2_7301(a: &i32) -> bool { *a < 2 }
pub fn one_usize_a_2_in_7309(h: &Holder<usize>) -> bool { *(&h.x) < 2 }
pub fn one_bool_a_2_here_7317(_n: i32) -> (bool, bool) { let mut v: bool = true; let r = { let a = &v; *a < true }; (r, v) }
pub fn one_own_a_partial_cmp_1_in_7325(h: &Holder<Own>) -> Option<Ordering> { h.x.partial_cmp(&Own::new(1, "a")) }
pub fn one_odd_a_partial_cmp_1_here_7333(_n: i32) -> (Option<Ordering>, Odd) { #[allow(unused_mut)] let mut a: Odd = Odd(3); let r = { a.partial_cmp(&Odd(-1)) }; (r, a) }
pub fn one_list_a_partial_cmp_1_7341(a: &Vec<i32>) -> Option<Ordering> { a.partial_cmp(&vec![1]) }
pub fn one_rc_a_partial_cmp_1_in_7349(h: &Holder<Rc<Own>>) -> Option<Ordering> { h.x.partial_cmp(&Rc::new(Own::new(1, "a"))) }
pub fn one_i32_a_partial_cmp_1_here_7357(_n: i32) -> (Option<Ordering>, i32) { #[allow(unused_mut)] let mut a: i32 = 3; let r = { a.partial_cmp(&1) }; (r, a) }
pub fn one_u64_a_partial_cmp_1_7365(a: &u64) -> Option<Ordering> { a.partial_cmp(&18446744073709551615) }
pub fn one_bool_a_partial_cmp_1_in_7373(h: &Holder<bool>) -> Option<Ordering> { h.x.partial_cmp(&false) }
pub fn one_usize_a_to_string_7381(a: &usize) -> String { a.to_string() }
pub fn one_f64_a_to_string_in_7389(h: &Holder<f64>) -> String { h.x.to_string() }
pub fn one_string_a_to_string_here_7397(_n: i32) -> (String, String) { #[allow(unused_mut)] let mut a: String = "cc".to_string(); let r = { a.to_string() }; (r, a) }
pub fn one_boxed_a_to_string_7405(a: &Box<Own>) -> String { a.to_string() }
pub fn one_boxed_format_a_6_a_6_a_6_7413(a: &Box<Own>) -> String { format!("{a:>6}|{a:<6}|{a:^6}|") }
pub fn one_usize_format_a_6_a_6_a_6_here_7425(_n: i32) -> (String, usize) { let mut v: usize = 3; let r = { let a = &v; format!("{a:>6}|{a:<6}|{a:^6}|") }; (r, v) }
pub fn one_char_format_a_6_a_6_a_6_here_7437(_n: i32) -> (String, char) { let mut v: char = 'c'; let r = { let a = &v; format!("{a:>6}|{a:<6}|{a:^6}|") }; (r, v) }
pub fn one_i32_format_a_a_7449(a: &i32) -> String { format!("{a:?} {a:#?}") }
pub fn one_kind_format_a_a_7461(a: &Kind) -> String { format!("{a:?} {a:#?}") }
pub fn one_f64_a_7473(a: &f64) -> f64 { *a }
pub fn one_text_a_in_7481(h: &Holder<&'static str>) -> &'static str { *(&h.x) }
pub fn one_dur_a_here_7489(_n: i32) -> (Duration, Duration) { let mut v: Duration = Duration::from_millis(3); let r = { let a = &v; *a }; (r, v) }
pub fn one_usize_a_7497(a: &usize) -> usize { *a }
pub fn one_f64_a_a_7505(a: &f64) -> (f64, f64) { (*a, *a) }
pub fn one_text_a_a_7513(a: &&'static str) -> (&'static str, &'static str) { (*a, *a) }
pub fn one_dur_a_a_7521(a: &Duration) -> (Duration, Duration) { (*a, *a) }
pub fn one_u8_a_a_in_7529(h: &Holder<u8>) -> (u8, u8) { (*(&h.x), *(&h.x)) }
pub fn one_u8_vec_a_clone_a_clone_7537(a: &u8) -> Vec<u8> { vec![a.clone(), a.clone()] }
pub fn one_u64_vec_a_clone_a_clone_in_7545(h: &Holder<u64>) -> Vec<u64> { vec![h.x.clone(), h.x.clone()] }
pub fn one_char_vec_a_clone_a_clone_here_7553(_n: i32) -> (Vec<char>, char) { #[allow(unused_mut)] let mut a: char = 'c'; let r = { vec![a.clone(), a.clone()] }; (r, a) }
pub fn one_own_vec_a_clone_a_clone_here_7561(_n: i32) -> (Vec<Own>, Own) { #[allow(unused_mut)] let mut a: Own = Own::new(3, "c"); let r = { vec![a.clone(), a.clone()] }; (r, a) }
pub fn one_odd_vec_a_clone_a_clone_7569(a: &Odd) -> Vec<Odd> { vec![a.clone(), a.clone()] }
pub fn one_opt_vec_a_clone_a_clone_in_7577(h: &Holder<Option<String>>) -> Vec<Option<String>> { vec![h.x.clone(), h.x.clone()] }
pub fn one_rc_vec_a_clone_a_clone_here_7585(_n: i32) -> (Vec<Rc<Own>>, Rc<Own>) { #[allow(unused_mut)] let mut a: Rc<Own> = Rc::new(Own::new(3, "c")); let r = { vec![a.clone(), a.clone()] }; (r, a) }
pub fn one_u8_vec_a_clone_3_in_7593(h: &Holder<u8>) -> Vec<u8> { vec![h.x.clone(); 3] }
pub fn one_f64_vec_a_clone_3_here_7601(_n: i32) -> (Vec<f64>, f64) { #[allow(unused_mut)] let mut a: f64 = 3.5; let r = { vec![a.clone(); 3] }; (r, a) }
pub fn one_string_vec_a_clone_3_7609(a: &String) -> Vec<String> { vec![a.clone(); 3] }
pub fn one_pair_vec_a_clone_3_7617(a: &Pair) -> Vec<Pair> { vec![a.clone(); 3] }
pub fn one_odd_vec_a_clone_3_in_7625(h: &Holder<Odd>) -> Vec<Odd> { vec![h.x.clone(); 3] }
pub fn one_list_vec_a_clone_3_here_7633(_n: i32) -> (Vec<Vec<i32>>, Vec<i32>) { #[allow(unused_mut)] let mut a: Vec<i32> = vec![3, 1]; let r = { vec![a.clone(); 3] }; (r, a) }
pub fn one_arr_vec_a_clone_3_7641(a: &[u8; 2]) -> Vec<[u8; 2]> { vec![a.clone(); 3] }
pub fn one_i32_some_a_in_7649<'a>(h: &'a Holder<i32>) -> Option<&'a i32> { Some((&h.x)) }
pub fn one_kind_some_a_in_7657<'a>(h: &'a Holder<Kind>) -> Option<&'a Kind> { Some((&h.x)) }
pub fn one_opt_some_a_in_7665<'a>(h: &'a Holder<Option<String>>) -> Option<&'a Option<String>> { Some((&h.x)) }
pub fn one_kind_1_a_1_7673<'a>(a: &'a Kind) -> &'a Kind { (1, a).1 }
pub fn one_opt_1_a_1_7681<'a>(a: &'a Option<String>) -> &'a Option<String> { (1, a).1 }
pub fn one_text_a_1_7689(a: &mut &'static str) { *a = "a"; }
pub fn one_f64_a_1_in_7697(h: &mut Holder<f64>) { *(&mut h.x) = 1.0; }
pub fn one_opt_a_1_here_7705(_n: i32) -> ((), Option<String>) { let mut v: Option<String> = Some("c".to_string()); let r = { let a = &mut v; *a = None; }; (r, v) }
pub fn one_own_std_mem_replace_mut_a_1_7713(a: &mut Own) -> Own { std::mem::replace(&mut *a, Own::new(1, "a")) }
pub fn one_f64_std_mem_replace_mut_a_1_here_7721(_n: i32) -> (f64, f64) { let mut v: f64 = 3.5; let r = { let a = &mut v; std::mem::replace(&mut *a, 1.0) }; (r, v) }
pub fn one_opt_std_mem_replace_mut_a_1_7729(a: &mut Option<String>) -> Option<String> { std::mem::replace(&mut *a, None) }
pub fn one_i32_std_mem_replace_mut_a_1_in_7737(h: &mut Holder<i32>) -> i32 { std::mem::replace(&mut *(&mut h.x), 1) }
pub fn one_f64_std_mem_swap_mut_a_mut_2_here_7746(_n: i32) -> ((), f64) { let mut v: f64 = 3.5; let r = { let a = &mut v; std::mem::swap(&mut *a, &mut 2.25); }; (r, v) }
pub fn one_opt_std_mem_swap_mut_a_mut_2_7754(a: &mut Option<String>) { std::mem::swap(&mut *a, &mut Some("b".to_string())); }
pub fn one_i32_std_mem_swap_mut_a_mut_2_in_7762(h: &mut Holder<i32>) { std::mem::swap(&mut *(&mut h.x), &mut 2); }
pub fn one_dur_std_mem_take_mut_a_here_7770(_n: i32) -> (Duration, Duration) { let mut v: Duration = Duration::from_millis(3); let r = { let a = &mut v; std::mem::take(&mut *a) }; (r, v) }
pub fn one_usize_std_mem_take_mut_a_in_7778(h: &mut Holder<usize>) -> usize { std::mem::take(&mut *(&mut h.x)) }
pub fn one_bool_std_mem_take_mut_a_here_7786(_n: i32) -> (bool, bool) { let mut v: bool = true; let r = { let a = &mut v; std::mem::take(&mut *a) }; (r, v) }
pub fn one_text_std_mem_take_mut_a_7794(a: &mut &'static str) -> &'static str { std::mem::take(&mut *a) }
pub fn one_kind_std_mem_take_mut_a_7802(a: &mut Kind) -> Kind { std::mem::take(&mut *a) }
pub fn one_tup_std_mem_take_mut_a_in_7810(h: &mut Holder<(i32, String)>) -> (i32, String) { std::mem::take(&mut *(&mut h.x)) }
pub fn one_boxed_std_mem_take_mut_a_here_7818(_n: i32) -> (Box<Own>, Box<Own>) { let mut v: Box<Own> = Box::new(Own::new(3, "c")); let r = { let a = &mut v; std::mem::take(&mut *a) }; (r, v) }
pub fn one_f64_a_2_7826(a: &mut f64) { *a += 2.25; }
pub fn one_usize_a_2_here_7834(_n: i32) -> ((), usize) { let mut v: usize = 3; let r = { let a = &mut v; *a += 2; }; (r, v) }
pub fn one_usize_a_a_2_1_in_7842(h: &mut Holder<usize>) { *(&mut h.x) = *(&mut h.x) * 2 - 1; }
pub fn one_u64_a_clone_from_2_7850(a: &mut u64) { a.clone_from(&2); }
pub fn one_bool_a_clone_from_2_in_7858(h: &mut Holder<bool>) { h.x.clone_from(&true); }
pub fn one_text_a_clone_from_2_here_7866(_n: i32) -> ((), &'static str) { #[allow(unused_mut)] let mut a: &'static str = "cc"; let r = { a.clone_from(&"bé"); }; (r, a) }
pub fn one_kind_a_clone_from_2_7874(a: &mut Kind) { a.clone_from(&Kind::Named { a: 2, b: "b".to_string() }); }
pub fn one_opt_a_clone_from_2_7883(a: &mut Option<String>) { a.clone_from(&Some("b".to_string())); }
pub fn one_boxed_a_clone_from_2_in_7891(h: &mut Holder<Box<Own>>) { h.x.clone_from(&Box::new(Own::new(2, "b"))); }
pub fn one_dur_a_clone_from_2_here_7899(_n: i32) -> ((), Duration) { #[allow(unused_mut)] let mut a: Duration = Duration::from_millis(3); let r = { a.clone_from(&Duration::from_millis(2)); }; (r, a) }
pub fn one_pair_a_7907(a: Pair) -> Pair { a }
pub fn one_i32_a_7915(a: i32) -> i32 { a }
pub fn one_f64_some_a_here_7923(_n: i32) -> Option<f64> { #[allow(unused_mut)] let mut a: f64 = 3.5; Some(a) }
pub fn one_string_some_a_7933(a: String) -> Option<String> { Some(a) }
pub fn one_pair_a_1_here_7941(_n: i32) -> (Pair, i32) { #[allow(unused_mut)] let mut a: Pair = Pair(3, 1); (a, 1) }
pub fn one_string_a_1_7949(a: String) -> (String, i32) { (a, 1) }
pub fn one_f64_a_1_here_7957(_n: i32) -> (f64, i32) { #[allow(unused_mut)] let mut a: f64 = 3.5; (a, 1) }
pub fn one_string_vec_a_7965(a: String) -> Vec<String> { vec![a] }
pub fn one_f64_vec_a_here_7973(_n: i32) -> Vec<f64> { #[allow(unused_mut)] let mut a: f64 = 3.5; vec![a] }
pub fn one_string_box_new_a_7981(a: String) -> Box<String> { Box::new(a) }
pub fn one_f64_box_new_a_here_7989(_n: i32) -> Box<f64> { #[allow(unused_mut)] let mut a: f64 = 3.5; Box::new(a) }
pub fn one_string_ok_a_7997(a: String) -> Result<String, String> { Ok(a) }
pub fn one_f64_ok_a_here_8005(_n: i32) -> Result<f64, String> { #[allow(unused_mut)] let mut a: f64 = 3.5; Ok(a) }
pub fn one_i32_holder_id_1_x_a_name_string__here_8013(_n: i32) -> Holder<i32> { #[allow(unused_mut)] let mut a: i32 = 3; Holder { id: 1, x: a, name: String::new() } }
pub fn one_f64_holder_id_1_x_a_name_string__here_8021(_n: i32) -> Holder<f64> { #[allow(unused_mut)] let mut a: f64 = 3.5; Holder { id: 1, x: a, name: String::new() } }
pub fn one_boxed_holder_id_1_x_a_name_string__here_8029(_n: i32) -> Holder<Box<Own>> { #[allow(unused_mut)] let mut a: Box<Own> = Box::new(Own::new(3, "c")); Holder { id: 1, x: a, name: String::new() } }
pub fn one_f64_let_f_move_a_f_here_8037(_n: i32) -> f64 { #[allow(unused_mut)] let mut a: f64 = 3.5; { let f = move || a; f() } }
pub fn one_boxed_let_f_move_a_f_here_8045(_n: i32) -> Box<Own> { #[allow(unused_mut)] let mut a: Box<Own> = Box::new(Own::new(3, "c")); { let f = move || a; f() } }
pub fn one_f64_let_b_a_b_8053(a: f64) -> f64 { { let b = a; b } }
pub fn one_boxed_let_b_a_b_8061(a: Box<Own>) -> Box<Own> { { let b = a; b } }
pub fn one_string_a_max_1_8069(a: String) -> String { a.max("a".to_string()) }
pub fn one_odd_a_max_1_8077(a: Odd) -> Odd { a.max(Odd(-1)) }
pub fn one_boxed_a_max_1_8085(a: Box<Own>) -> Box<Own> { a.max(Box::new(Own::new(1, "a"))) }
pub fn one_i32_a_max_1_8093(a: i32) -> i32 { a.max(1) }
pub fn one_bool_a_max_1_8101(a: bool) -> bool { a.max(false) }
pub fn one_odd_std_cmp_min_a_2_8109(a: Odd) -> Odd { std::cmp::min(a, Odd(2)) }
pub fn one_boxed_std_cmp_min_a_2_8117(a: Box<Own>) -> Box<Own> { std::cmp::min(a, Box::new(Own::new(2, "b"))) }
pub fn one_i32_std_cmp_min_a_2_8125(a: i32) -> i32 { std::cmp::min(a, 2) }
pub fn one_bool_std_cmp_min_a_2_8133(a: bool) -> bool { std::cmp::min(a, true) }
pub fn one_f64_if_1_2_a_else_1_8141(a: f64) -> f64 { if 1 > 2 { a } else { 1.0 } }
pub fn one_boxed_if_1_2_a_else_1_8149(a: Box<Own>) -> Box<Own> { if 1 > 2 { a } else { Box::new(Own::new(1, "a")) } }
pub fn one_kind_match_3_1_1___a_8157(a: Kind) -> Kind { match 3 { 1 => Kind::One, _ => a } }
pub fn one_opt_match_3_1_1___a_here_8165(_n: i32) -> Option<String> { #[allow(unused_mut)] let mut a: Option<String> = Some("c".to_string()); match 3 { 1 => None, _ => a } }
pub fn one_own_match_3_1_1___a_here_8173(_n: i32) -> Own { #[allow(unused_mut)] let mut a: Own = Own::new(3, "c"); match 3 { 1 => Own::new(1, "a"), _ => a } }
pub fn one_opt_std_iter_once_a_collect_vec_here_8181(_n: i32) -> Vec<Option<String>> { #[allow(unused_mut)] let mut a: Option<String> = Some("c".to_string()); std::iter::once(a).collect::<Vec<_>>() }
pub fn one_own_std_iter_once_a_collect_vec_here_8189(_n: i32) -> Vec<Own> { #[allow(unused_mut)] let mut a: Own = Own::new(3, "c"); std::iter::once(a).collect::<Vec<_>>() }
pub fn one_f64_std_iter_repeat_a_take_2_col_here_8197(_n: i32) -> Vec<f64> { #[allow(unused_mut)] let mut a: f64 = 3.5; std::iter::repeat(a).take(2).collect::<Vec<_>>() }
pub fn one_own_std_iter_repeat_a_take_2_col_8205(a: Own) -> Vec<Own> { std::iter::repeat(a).take(2).collect::<Vec<_>>() }
pub fn one_tup_std_iter_repeat_a_take_2_col_8213(a: (i32, String)) -> Vec<(i32, String)> { std::iter::repeat(a).take(2).collect::<Vec<_>>() }
pub fn one_rc_std_iter_repeat_a_take_2_col_8221(a: Rc<Own>) -> Vec<Rc<Own>> { std::iter::repeat(a).take(2).collect::<Vec<_>>() }
pub fn one_u8_std_iter_repeat_a_take_2_col_8229(a: u8) -> Vec<u8> { std::iter::repeat(a).take(2).collect::<Vec<_>>() }
pub fn one_boxed_let_mut_l_vec_new_l_push_a_l_here_8237(_n: i32) -> Vec<Box<Own>> { #[allow(unused_mut)] let mut a: Box<Own> = Box::new(Own::new(3, "c")); { let mut l = Vec::new(); l.push(a); l } }
pub fn one_kind_let_mut_l_vec_new_l_push_a_l_8245(a: Kind) -> Vec<Kind> { { let mut l = Vec::new(); l.push(a); l } }
pub fn one_boxed_let_mut_m_hashmap_new_m_inse_here_8253(_n: i32) -> Option<Box<Own>> { #[allow(unused_mut)] let mut a: Box<Own> = Box::new(Own::new(3, "c")); { let mut m = HashMap::new(); m.insert(1, a); m.remove(&1) } }
pub fn one_kind_let_mut_m_hashmap_new_m_inse_8261(a: Kind) -> Option<Kind> { { let mut m = HashMap::new(); m.insert(1, a); m.remove(&1) } }
pub fn one_u8_let___a_default_default_8269(a: u8) -> u8 { { let _ = a; Default::default() } }
pub fn one_bool_let___a_default_default_here_8277(_n: i32) -> bool { #[allow(unused_mut)] let mut a: bool = true; { let _ = a; Default::default() } }
pub fn one_pair_let___a_default_default_8285(a: Pair) -> Pair { { let _ = a; Default::default() } }
pub fn one_opt_let___a_default_default_8293(a: Option<String>) -> Option<String> { { let _ = a; Default::default() } }
pub fn one_arr_let___a_default_default_8301(a: [u8; 2]) -> [u8; 2] { { let _ = a; Default::default() } }
pub fn one_u64_let___a_t_default_here_8309(_n: i32) -> u64 { #[allow(unused_mut)] let mut a: u64 = 3; { let _ = a; <u64>::default() } }
pub fn one_string_let___a_t_default_here_8317(_n: i32) -> String { #[allow(unused_mut)] let mut a: String = "cc".to_string(); { let _ = a; <String>::default() } }
pub fn one_odd_let___a_t_default_8325(a: Odd) -> Odd { { let _ = a; <Odd>::default() } }
pub fn one_boxed_let___a_t_default_8333(a: Box<Own>) -> Box<Own> { { let _ = a; <Box<Own>>::default() } }
pub fn one_i32_let___a_t_default_8341(a: i32) -> i32 { { let _ = a; <i32>::default() } }
pub fn str1_a_is_empty_8349(a: &String) -> bool { a.is_empty() }
pub fn str1_a_trim_end_8357<'a>(a: &'a String) -> &'a str { a.trim_end() }
pub fn str0_a_trim_matches_c_char_c_is_a_8365<'a>(a: &'a str) -> &'a str { a.trim_matches(|c: char| !c.is_alphanumeric()) }
pub fn str3_a_to_lowercase_8373(_n: i32) -> String { let a = String::from(" Hello, wörld: a=1; b = 22 "); let a = &a; a.to_lowercase() }
pub fn str4_a_eq_ignore_ascii_case_x_8381(h: &Holder<String>) -> bool { h.x.eq_ignore_ascii_case("x") }
pub fn str1_a_contains_char_is_numeric_8389(a: &String) -> bool { a.contains(char::is_numeric) }
pub fn str1_a_contains_x_1_8397(a: &String) -> bool { a.contains(&['x', '1'][..]) }
pub fn str3_a_contains_lo_to_string_8405(_n: i32) -> bool { let a = String::from(" Hello, wörld: a=1; b = 22 "); let a = &a; a.contains(&"lo".to_string()) }
pub fn str4_a_starts_with_8413(h: &Holder<String>) -> bool { h.x.starts_with(' ') }
pub fn str1_a_ends_with_22_8421(a: &String) -> bool { a.ends_with("22 ") }
pub fn str1_a_find_ö_8429(a: &String) -> Option<usize> { a.find('ö') }
pub fn str2_a_find_8437(a: &mut String) -> Option<usize> { a.find(&[',', ';'][..]) }
pub fn str4_a_rfind_zz_8445(h: &Holder<String>) -> Option<usize> { h.x.rfind("zz") }
pub fn str0_a_replacen_l___2_8453(a: &str) -> String { a.replacen("l", "_", 2) }
pub fn str3_a_split_map_s_s_len_collect__8461(_n: i32) -> Vec<usize> { let a = String::from(" Hello, wörld: a=1; b = 22 "); let a = &a; a.split(", ").map(|s| s.len()).collect::<Vec<_>>() }
pub fn str1_a_split_last_8469<'a>(a: &'a String) -> Option<&'a str> { a.split(&[',', ';'][..]).last() }
pub fn str1_a_rsplitn_2_nth_1_8477<'a>(a: &'a String) -> Option<&'a str> { a.rsplitn(2, ' ').nth(1) }
pub fn str1_a_split_inclusive_collect_ve_8485<'a>(a: &'a String) -> Vec<&'a str> { a.split_inclusive(' ').collect::<Vec<_>>() }
pub fn str1_a_split_ascii_whitespace_cou_8493(a: &String) -> usize { a.split_ascii_whitespace().count() }
pub fn str1_a_split_whitespace_last_8501<'a>(a: &'a String) -> Option<&'a str> { a.split_whitespace().last() }
pub fn str2_a_rsplit_once_is_some_8509(a: &mut String) -> bool { a.rsplit_once(' ').is_some() }
pub fn str0_a_lines_map_l_l_trim_len_max_8517(a: &str) -> Option<usize> { a.lines().map(|l| l.trim().len()).max() }
pub fn str1_a_chars_count_8525(a: &String) -> usize { a.chars().count() }
pub fn str3_a_chars_filter_c_c_is_alphab_8533(_n: i32) -> String { let a = String::from(" Hello, wörld: a=1; b = 22 "); let a = &a; a.chars().filter(|c| c.is_alphabetic()).collect::<String>() }
pub fn str3_a_chars_next_8541(_n: i32) -> Option<char> { let a = String::from(" Hello, wörld: a=1; b = 22 "); let a = &a; a.chars().next() }
pub fn str0_a_chars_next_back_8549(a: &str) -> Option<char> { a.chars().next_back() }
pub fn str1_a_chars_any_char_is_uppercas_8557(a: &String) -> bool { a.chars().any(char::is_uppercase) }
pub fn str2_a_chars_flat_map_c_c_to_uppe_8565(a: &mut String) -> String { a.chars().flat_map(|c| c.to_uppercase()).collect::<String>() }
pub fn str3_a_chars_position_c_c_w_8573(_n: i32) -> Option<usize> { let a = String::from(" Hello, wörld: a=1; b = 22 "); let a = &a; a.chars().position(|c| c == 'w') }
pub fn str4_a_chars_collect_vec_char_8581(h: &Holder<String>) -> Vec<char> { h.x.chars().collect::<Vec<char>>() }
pub fn str1_a_chars_zip_a_chars_skip_1_f_8589(a: &String) -> usize { a.chars().zip(a.chars().skip(1)).filter(|(x, y)| x == y).count() }
pub fn str1_a_chars_skip_while_c_c_is_wh_8597(a: &String) -> String { a.chars().skip_while(|c| c.is_whitespace()).take_while(|c| !c.is_whitespace()).collect::<String>() }
pub fn str3_a_char_indices_rev_next_8605(_n: i32) -> Option<(usize, char)> { let a = String::from(" Hello, wörld: a=1; b = 22 "); let a = &a; a.char_indices().rev().next() }
pub fn str1_a_bytes_rev_next_8613(a: &String) -> Option<u8> { a.bytes().rev().next() }
pub fn str3_a_as_bytes_len_8621(_n: i32) -> usize { let a = String::from(" Hello, wörld: a=1; b = 22 "); let a = &a; a.as_bytes().len() }
pub fn str0_a_as_bytes_3_8629<'a>(a: &'a str) -> &'a [u8] { &a.as_bytes()[..3] }
pub fn str1_a_as_bytes_first_copied_8637(a: &String) -> Option<u8> { a.as_bytes().first().copied() }
pub fn str1_a_2_8645<'a>(a: &'a String) -> &'a str { &a[..2] }
pub fn str0_a_get_100_is_none_8653(a: &str) -> bool { a.get(100..).is_none() }
pub fn str0_a_strip_prefix_8661<'a>(a: &'a str) -> Option<&'a str> { a.strip_prefix(" ") }
pub fn str1_a_matches_l_count_8669(a: &String) -> usize { a.matches("l").count() }
pub fn str0_a_repeat_2_8677(a: &str) -> String { a.repeat(2) }
pub fn str0_a_parse_i32_map_err_e_e_to_s_8685(a: &str) -> Result<i32, String> { a.parse::<i32>().map_err(|e| e.to_string()) }
pub fn str3_a_to_string_8694(_n: i32) -> String { let a = String::from(" Hello, wörld: a=1; b = 22 "); let a = &a; a.to_string() }
pub fn str1_a_is_ascii_8703(a: &String) -> bool { a.is_ascii() }
pub fn str1_a_char_indices_map_i_c_i_c_l_8711(a: &String) -> Option<usize> { a.char_indices().map(|(i, c)| i + c.len_utf8()).last() }
pub fn str2_a_x_8722(a: &mut String) -> bool { &a[..] == "x" }
pub fn str3_a_as_bytes_iter_rev_map_b_b__8730(_n: i32) -> String { let a = String::from(" Hello, wörld: a=1; b = 22 "); let a = &a; a.as_bytes().iter().rev().map(|b| *b as char).collect::<String>() }
pub fn str4_a_as_bytes_chunks_4_map_c_c__8738(h: &Holder<String>) -> Vec<usize> { h.x.as_bytes().chunks(4).map(|c| c.len()).collect::<Vec<_>>() }
pub fn str1_format_a_8746(a: &String) -> String { format!("{:?}", a) }
pub fn str1_some_a_len_filter_n_n_3_8754(a: &String) -> Option<usize> { Some(a.len()).filter(|n| *n > 3) }
pub fn str3_let_mut_it_a_chars_peekable__8762(_n: i32) -> Vec<u32> { let a = String::from(" Hello, wörld: a=1; b = 22 "); let a = &a; { let mut it = a.chars().peekable(); let mut o = vec![]; while let Some(c) = it.next() { if c.is_ascii_digit() { let mut n = c.to_digit(10).unwrap(); while let Some(d) = it.peek().and_then(|c| c.to_digit(10)) { n = n * 10 + d; it.next(); } o.push(n); } } o } }
pub fn str4_let_b_a_as_bytes_let_mut_i_0_8770(h: &Holder<String>) -> usize { { let b = h.x.as_bytes(); let mut i = 0; while i < b.len() && b[i] == b' ' { i += 1; } i } }
pub fn str1_cow_from_a_len_8778(a: &String) -> usize { Cow::from(&a[..]).len() }
pub fn str1_path_new_a_components_count_8786(a: &String) -> usize { Path::new(&a[..]).components().count() }
pub fn strm_a_push_str_2_to_string_8794(a: &mut String) { a.push_str(&2.to_string()); }
pub fn strm_a_insert_str_1_in_8802(h: &mut Holder<String>) { let a = &mut h.x; a.insert_str(1, ">>"); }
pub fn strm_a_truncate_4_here_8810(_n: i32) -> ((), String) { let mut s = " Hello, wörld: a=1; b = 22 ".to_string(); let a = &mut s; let r = { a.truncate(4); }; (r, s) }
pub fn strm_a_drain_3_collect_string_8818(a: &mut String) -> String { a.drain(..3).collect::<String>() }
pub fn strm_a_extend_a_b_in_8826(h: &mut Holder<String>) { let a = &mut h.x; a.extend(['a', 'b']); }
pub fn strm_a_make_ascii_uppercase_here_8834(_n: i32) -> ((), String) { let mut s = " Hello, wörld: a=1; b = 22 ".to_string(); let a = &mut s; let r = { a.make_ascii_uppercase(); }; (r, s) }
pub fn strm_a_a_trim_to_string_8842(a: &mut String) { *a = a.trim().to_string(); }
pub fn strm_a_format_a_a_in_8850(h: &mut Holder<String>) { let a = &mut h.x; *a = format!("{a}{a}"); }
pub fn strm_use_std_fmt_write_write_a_02_in_8859(h: &mut Holder<String>) { let a = &mut h.x; { use std::fmt::Write; write!(a, "{}-{:02}", 1, 2).unwrap(); } }
pub fn strm_while_a_ends_with_a_pop_here_8867(_n: i32) -> ((), String) { let mut s = " Hello, wörld: a=1; b = 22 ".to_string(); let a = &mut s; let r = { while a.ends_with(' ') { a.pop(); } }; (r, s) }
pub fn strm_let_n_a_len_a_push_n_8875(a: &mut String) -> usize { { let n = a.len(); a.push('!'); n } }
pub fn stro_a_chars_rev_collect_string_8883(a: String) -> String { a.chars().rev().collect::<String>() + "!" }
pub fn stro_a_x_to_string_8891(a: String) -> bool { a > "x".to_string() }
pub fn stro_a_x_to_string_concat_8899(a: String) -> String { [a, "x".to_string()].concat() }
pub fn num_a_parse_i64_unwrap_8907(a: &str) -> i64 { a.parse::<i64>().unwrap() }
pub fn num_a_parse_string_unwrap_8915(a: &str) -> String { a.parse::<String>().unwrap() }
pub fn num_a_bytes_map_b_b_b_0_collect__8923(a: &str) -> Vec<u8> { a.bytes().map(|b| b - b'0').collect::<Vec<u8>>() }
pub fn char_a_is_whitespace_8931(a: char) -> bool { a.is_whitespace() }
pub fn char_a_is_ascii_8939(a: char) -> bool { a.is_ascii() }
pub fn char_a_is_ascii_alphanumeric_8947(a: char) -> bool { a.is_ascii_alphanumeric() }
pub fn char_a_is_ascii_whitespace_8955(a: char) -> bool { a.is_ascii_whitespace() }
pub fn char_a_to_digit_36_8963(a: char) -> Option<u32> { a.to_digit(36) }
pub fn char_a_to_uppercase_collect_strin_8971(a: char) -> String { a.to_uppercase().collect::<String>() }
pub fn char_a_as_u32_8979(a: char) -> u32 { a as u32 }
pub fn char_a_to_string_8987(a: char) -> String { a.to_string() }
pub fn char_char_from_u32_a_as_u32_1_8995(a: char) -> Option<char> { char::from_u32(a as u32 + 1) }
pub fn char_a_max_b_9003(a: char) -> char { a.max('b') }
pub fn char_a_encode_utf8_mut_0_4_len_9011(a: char) -> usize { a.encode_utf8(&mut [0; 4]).len() }
pub fn char_a_x_iter_collect_string_9019(a: char) -> String { [a, 'x'].iter().collect::<String>() }
pub fn int_i32_a_b_9027(a: i32, b: i32) -> i32 { a + b }
pub fn int_i8_a_b_9035(a: i8, b: i8) -> i8 { a * b }
pub fn int_usize_a_b_9043(a: usize, b: usize) -> usize { a % b }
pub fn int_i16_a_9051(a: i16, b: i16) -> i16 { !a }
pub fn int_u64_a_b_9059(a: u64, b: u64) -> u64 { a | b }
pub fn int_i32_a_2_9067(a: i32, b: i32) -> i32 { a << 2 }
pub fn int_i8_a_pow_2_9075(a: i8, b: i8) -> i8 { a.pow(2) }
pub fn int_usize_a_min_b_9083(a: usize, b: usize) -> usize { a.min(b) }
pub fn int_i16_a_clamp_2_3_9091(a: i16, b: i16) -> i16 { a.clamp(2, 3) }
pub fn int_u64_a_checked_sub_b_9099(a: u64, b: u64) -> Option<u64> { a.checked_sub(b) }
pub fn int_i32_a_checked_div_0_9107(a: i32, b: i32) -> Option<i32> { a.checked_div(0) }
pub fn int_i8_a_checked_pow_9_9115(a: i8, b: i8) -> Option<i8> { a.checked_pow(9) }
pub fn int_usize_a_saturating_sub_n_max_9123(a: usize, b: usize) -> usize { a.saturating_sub(usize::MAX) }
pub fn int_i16_a_wrapping_add_n_max_9131(a: i16, b: i16) -> i16 { a.wrapping_add(i16::MAX) }
pub fn int_u64_a_wrapping_mul_n_max_9139(a: u64, b: u64) -> u64 { a.wrapping_mul(u64::MAX) }
pub fn int_i32_a_wrapping_shl_3_9147(a: i32, b: i32) -> i32 { a.wrapping_shl(3) }
pub fn int_i8_a_overflowing_sub_b_9155(a: i8, b: i8) -> (i8, bool) { a.overflowing_sub(b) }
pub fn int_usize_a_rem_euclid_b_9163(a: usize, b: usize) -> usize { a.rem_euclid(b) }
pub fn int_i16_a_count_ones_9171(a: i16, b: i16) -> u32 { a.count_ones() }
pub fn int_u64_a_leading_zeros_9179(a: u64, b: u64) -> u32 { a.leading_zeros() }
pub fn int_i32_a_rotate_left_3_9187(a: i32, b: i32) -> i32 { a.rotate_left(3) }
pub fn int_i8_a_swap_bytes_9195(a: i8, b: i8) -> i8 { a.swap_bytes() }
pub fn int_usize_a_isqrt_9203(a: usize, b: usize) -> usize { a.isqrt() }
pub fn int_i16_a_to_be_bytes_len_9211(a: i16, b: i16) -> usize { a.to_be_bytes().len() }
pub fn int_u64_n_from_be_bytes_a_to_be_byte_9219(a: u64, b: u64) -> bool { u64::from_be_bytes(a.to_be_bytes()) == a }
pub fn int_i32_a_cmp_b_9227(a: i32, b: i32) -> Ordering { a.cmp(&b) }
pub fn int_i8_a_b_9235(a: i8, b: i8) -> bool { a == b }
pub fn int_usize_a_b_9243(a: usize, b: usize) -> bool { a >= b }
pub fn int_i16_n_min_9251(a: i16, b: i16) -> i16 { i16::MIN }
pub fn int_u64_a_as_f64_2_0_9259(a: u64, b: u64) -> f64 { a as f64 / 2.0 }
pub fn int_i32_a_as_i8_9267(a: i32, b: i32) -> i8 { a as i8 }
pub fn int_i8_a_as_usize_9275(a: i8, b: i8) -> usize { a as usize }
pub fn int_usize_a_as_i64_300_as_u8_9283(a: usize, b: usize) -> u8 { (a as i64 - 300) as u8 }
pub fn int_i16_u8_try_from_a_is_ok_9291(a: i16, b: i16) -> bool { u8::try_from(a).is_ok() }
pub fn int_u64_n_try_from_5i64_unwrap_9299(a: u64, b: u64) -> u64 { u64::try_from(5i64).unwrap() }
pub fn int_i32_let_n_result_u16___a_as_i64__9307(a: i32, b: i32) -> bool { { let n: Result<u16, _> = (a as i64 * 99999).try_into(); n.is_err() } }
pub fn int_i8_u128_from_a_as_u64_2_9315(a: i8, b: i8) -> u128 { u128::from(a as u64) * 2 }
pub fn int_usize_0_a_map_x_x_x_collect_vec_9323(a: usize, b: usize) -> Vec<usize> { (0..a).map(|x| x * x).collect::<Vec<_>>() }
pub fn int_i16_1_a_rev_collect_vec_n_9331(a: i16, b: i16) -> Vec<i16> { (1..=a).rev().collect::<Vec<i16>>() }
pub fn int_u64_0_a_contains_b_9339(a: u64, b: u64) -> bool { (0..a).contains(&b) }
pub fn int_i32_0_a_filter_x_x_2_0_max_9347(a: i32, b: i32) -> Option<i32> { (0..a).filter(|x| x % 2 == 0).max() }
pub fn int_i8_0_b_flat_map_x_0_x_map_move__9355(a: i8, b: i8) -> usize { (0..b).flat_map(|x| (0..x).map(move |y| (x, y))).count() }
pub fn int_usize_0_take_3_collect_vec_n_9363(a: usize, b: usize) -> Vec<usize> { (0..).take(3).collect::<Vec<usize>>() }
pub fn int_i16_let_mut_n_0_for_i_in_0_a_if__9371(a: i16, b: i16) -> i16 { { let mut n = 0; for i in 0..a { if i == b { continue; } n += i; } n } }
pub fn int_u64_let_mut_n_0_for_i_in_0_a_rev_9379(a: u64, b: u64) -> u64 { { let mut n = 0; for i in (0..=a).rev() { n = i; } n } }
pub fn int_i32_let_mut_x_a_x_1_x_1_x_7_x_2__9387(a: i32, b: i32) -> i32 { { let mut x = a; x <<= 1; x |= 1; x &= 7; x ^= 2; x >>= 1; x } }
pub fn int_i8_o_loop_for_i_in_0_a_if_i_i_a_9395(a: i8, b: i8) -> i8 { { 'o: loop { for i in 0..a { if i * i > a { break 'o i; } } break a; } } }
pub fn int_usize_if_a_b_a_else_if_a_b_0_else__9403(a: usize, b: usize) -> usize { if a > b { a } else if a == b { 0 } else { b } }
pub fn int_i16_a_b_iter_copied_max_9411(a: i16, b: i16) -> Option<i16> { [a, b].iter().copied().max() }
pub fn int_u64_1_2_3_4_5_6_7_a_as_usize_9419(a: u64, b: u64) -> u64 { [1, 2, 3, 4, 5, 6, 7][a as usize] }
pub fn int_i32_format_a_04_a_5_a_5_a_5_a_9427(a: i32, b: i32) -> String { format!("{a:04}|{a:>5}|{a:<5}|{a:^5}|{a:+}") }
pub fn int_i8_format_width_1_2_a_5_b_width_9435(a: i8, b: i8) -> String { format!("{:width$}|{:>1$}|{2:?}", a, 5, b, width = 6) }
pub fn int_usize_some_a_map_or_0_x_x_b_9443(a: usize, b: usize) -> usize { Some(a).map_or(0, |x| x + b) }
pub fn int_i16_let_f_x_n_x_b_f_a_9451(a: i16, b: i16) -> i16 { { let f = |x: i16| x + b; f(a) } }
pub fn int_u64_std_num_nonzerou32_new_a_as__9459(a: u64, b: u64) -> Option<u32> { std::num::NonZeroU32::new(a as u32).map(|n| n.get()) }
pub fn int_i32_std_iter_successors_some_a_x_9467(a: i32, b: i32) -> Vec<i32> { std::iter::successors(Some(a), |x| if *x > 1 { Some(x / 2) } else { None }).collect::<Vec<_>>() }
pub fn int_i8_let_mut_i_0_std_iter_from_fn_9475(a: i8, b: i8) -> i32 { { let mut i = 0; std::iter::from_fn(|| { i += 1; if i < 4 { Some(i) } else { None } }).sum::<i32>() } }
pub fn sint_i32_a_signum_9483(a: i32) -> i32 { a.signum() }
pub fn sint_i32_a_is_positive_9491(a: i32) -> bool { a.is_positive() }
pub fn sint_i32_a_9499(a: i32) -> i32 { -a }
pub fn sint_i32_a_wrapping_abs_9507(a: i32) -> i32 { a.wrapping_abs() }
pub fn sint_i32_a_2_9515(a: i32) -> i32 { a / 2 }
pub fn sint_i32_a_rem_euclid_3_9523(a: i32) -> i32 { a.rem_euclid(3) }
pub fn sint_i32_a_as_u8_9531(a: i32) -> u8 { a as u8 }
pub fn sint_i64_a_checked_abs_9540(a: i64) -> Option<i64> { a.checked_abs() }
pub fn uint_u8_a_next_power_of_two_9548(a: u8) -> u8 { a.next_power_of_two() }
pub fn uint_u8_a_div_ceil_3_9556(a: u8) -> u8 { a.div_ceil(3) }
pub fn intm_i32_a_a_3_9565(a: &mut i32) { *a = *a * 3; }
pub fn intm_i32_for___in_0_3_a_1_9573(a: &mut i32) { for _ in 0..3 { *a += 1; } }
pub fn intm_u8_a_1_9582(a: &mut u8) { *a <<= 1; }
pub fn intm_u64_std_mem_swap_a_mut_9_9590(a: &mut u64) { std::mem::swap(a, &mut 9); }
pub fn intm_usize_a_a_wrapping_add_250_as_n_9599(a: &mut usize) { *a = a.wrapping_add(250 as usize); }
pub fn intm_i64_a_2_9607(a: &mut i64) { *a += 2; }
pub fn intm_i64_a_1_9615(a: &mut i64) { *a <<= 1; }
pub fn big_i128_a_7_9623(a: i128) -> i128 { a % 7 }
pub fn big_i128_a_as_u64_9631(a: i128) -> u64 { a as u64 }
pub fn big_i128_a_3_as_u32_9639(a: i128) -> u32 { (a >> 3) as u32 }
pub fn big_i128_vec_a_a_iter_sum_n_9647(a: i128) -> i128 { vec![a, a].iter().sum::<i128>() }
pub fn float_f32_a_b_9655(a: f32, b: f32) -> f32 { a - b }
pub fn float_f32_a_9663(a: f32, b: f32) -> f32 { -a }
pub fn float_f32_a_powi_3_9671(a: f32, b: f32) -> f32 { a.powi(3) }
pub fn float_f32_a_log10_9679(a: f32, b: f32) -> f32 { a.log10() }
pub fn float_f32_a_cos_9687(a: f32, b: f32) -> f32 { a.cos() }
pub fn float_f32_a_tanh_9695(a: f32, b: f32) -> f32 { a.tanh() }
pub fn run(t: &mut Told) {
    t.one("c2::optbox_boxed_if_let_some_x_a_let_x_x_k_el_in_6447", || { let mut p0: Holder<Option<Box<Box<Own>>>> = Holder { id: 7, x: Some(Box::new(Box::new(Own::new(3, "c")))), name: "h".to_string() }; let r = format!("{:?}", { optbox_boxed_if_let_some_x_a_let_x_x_k_el_in_6447(&p0) }); r });
    t.one("c2::optbox_text_match_a_some_b_let_x_b_as_re_6455", || { let mut p0: Option<Box<&'static str>> = Some(Box::new("cc")); let r = format!("{:?}", { optbox_text_match_a_some_b_let_x_b_as_re_6455(&p0) }); r });
    t.one("c2::optbox_pair_a_take_map_x_x_here_6463", || { let r = format!("{:?}", { optbox_pair_a_take_map_x_x_here_6463(1) }); r });
    t.one("c2::optbox_boxed_if_let_some_x_a_as_mut_x_1_in_6471", || { let mut p0: Holder<Option<Box<Box<Own>>>> = Holder { id: 7, x: Some(Box::new(Box::new(Own::new(3, "c")))), name: "h".to_string() }; let r = format!("{:?}", { optbox_boxed_if_let_some_x_a_as_mut_x_1_in_6471(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::optbox_own_if_let_some_x_a_x_1_here_6479", || { let r = format!("{:?}", { optbox_own_if_let_some_x_a_x_1_here_6479(1) }); r });
    t.one("c2::optbox_f64_if_let_some_x_a_x_1_in_6487", || { let mut p0: Holder<Option<Box<f64>>> = Holder { id: 7, x: Some(Box::new(3.5)), name: "h".to_string() }; let r = format!("{:?}", { optbox_f64_if_let_some_x_a_x_1_in_6487(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::optbox_boxed_if_let_some_x_a_as_deref_mut_6495", || { let mut p0: Option<Box<Box<Own>>> = Some(Box::new(Box::new(Own::new(3, "c")))); let r = format!("{:?}", { optbox_boxed_if_let_some_x_a_as_deref_mut_6495(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::optbox_own_a_some_box_new_1_here_6503", || { let r = format!("{:?}", { optbox_own_a_some_box_new_1_here_6503(1) }); r });
    t.one("c2::optbox_f64_a_none_in_6511", || { let mut p0: Holder<Option<Box<f64>>> = Holder { id: 7, x: Some(Box::new(3.5)), name: "h".to_string() }; let r = format!("{:?}", { optbox_f64_a_none_in_6511(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::optbox_opt_a_map_x_x_here_6519", || { let r = format!("{:?}", { optbox_opt_a_map_x_x_here_6519(1) }); r });
    t.one("c2::optbox_text_a_unwrap_6527", || { let r = format!("{:?}", { optbox_text_a_unwrap_6527(Some(Box::new("cc"))) }); r });
    t.one("c2::vecopt_tup_a_iter_flatten_count_in_6535", || { let mut p0: Holder<Vec<Option<(i32, String)>>> = Holder { id: 7, x: vec![Some((3, "c".to_string())), None, Some((1, "a".to_string()))], name: "h".to_string() }; let r = format!("{:?}", { vecopt_tup_a_iter_flatten_count_in_6535(&p0) }); r });
    t.one("c2::vecopt_i32_a_iter_flatten_map_x_k_sum_i_here_6543", || { let r = format!("{:?}", { vecopt_i32_a_iter_flatten_map_x_k_sum_i_here_6543(1) }); r });
    t.one("c2::vecopt_text_a_iter_flatten_map_x_k_sum_i_in_6551", || { let mut p0: Holder<Vec<Option<&'static str>>> = Holder { id: 7, x: vec![Some("cc"), None, Some("a")], name: "h".to_string() }; let r = format!("{:?}", { vecopt_text_a_iter_flatten_map_x_k_sum_i_in_6551(&p0) }); r });
    t.one("c2::vecopt_tup_a_iter_filter_x_x_is_none_co_6559", || { let mut p0: Vec<Option<(i32, String)>> = vec![Some((3, "c".to_string())), None, Some((1, "a".to_string()))]; let r = format!("{:?}", { vecopt_tup_a_iter_filter_x_x_is_none_co_6559(&p0) }); r });
    t.one("c2::vecopt_i32_a_0_is_some_here_6567", || { let r = format!("{:?}", { vecopt_i32_a_0_is_some_here_6567(1) }); r });
    t.one("c2::vecopt_kind_a_2_as_ref_6575", || { let mut p0: Vec<Option<Kind>> = vec![Some(Kind::Two(3)), None, Some(Kind::One)]; let r = format!("{:?}", { vecopt_kind_a_2_as_ref_6575(&p0) }); r });
    t.one("c2::vecopt_opt_match_a_1_some_x_k_none_1_6583", || { let mut p0: Vec<Option<Option<String>>> = vec![Some(Some("c".to_string())), None, Some(None)]; let r = format!("{:?}", { vecopt_opt_match_a_1_some_x_k_none_1_6583(&p0) }); r });
    t.one("c2::vecopt_u64_a_iter_cloned_collect_option_6591", || { let mut p0: Vec<Option<u64>> = vec![Some(3), None, Some(18446744073709551615)]; let r = format!("{:?}", { vecopt_u64_a_iter_cloned_collect_option_6591(&p0) }); r });
    t.one("c2::vecopt_char_a_0_clone_6599", || { let mut p0: Vec<Option<char>> = vec![Some('c'), None, Some('a')]; let r = format!("{:?}", { vecopt_char_a_0_clone_6599(&p0) }); r });
    t.one("c2::vecopt_own_a_0_clone_in_6607", || { let mut p0: Holder<Vec<Option<Own>>> = Holder { id: 7, x: vec![Some(Own::new(3, "c")), None, Some(Own::new(1, "a"))], name: "h".to_string() }; let r = format!("{:?}", { vecopt_own_a_0_clone_in_6607(&p0) }); r });
    t.one("c2::vecopt_text_a_0_take_6615", || { let mut p0: Vec<Option<&'static str>> = vec![Some("cc"), None, Some("a")]; let r = format!("{:?}", { vecopt_text_a_0_take_6615(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::vecopt_pair_a_1_some_2_in_6623", || { let mut p0: Holder<Vec<Option<Pair>>> = Holder { id: 7, x: vec![Some(Pair(3, 1)), None, Some(Pair(1, 2))], name: "h".to_string() }; let r = format!("{:?}", { vecopt_pair_a_1_some_2_in_6623(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::vecopt_i32_a_0_none_6631", || { let mut p0: Vec<Option<i32>> = vec![Some(3), None, Some(1)]; let r = format!("{:?}", { vecopt_i32_a_0_none_6631(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::vecopt_text_if_let_some_x_mut_a_0_x_1_6639", || { let mut p0: Vec<Option<&'static str>> = vec![Some("cc"), None, Some("a")]; let r = format!("{:?}", { vecopt_text_if_let_some_x_mut_a_0_x_1_6639(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::vecopt_pair_if_let_some_some_x_a_get_mut_6647", || { let mut p0: Vec<Option<Pair>> = vec![Some(Pair(3, 1)), None, Some(Pair(1, 2))]; let r = format!("{:?}", { vecopt_pair_if_let_some_some_x_a_get_mut_6647(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::vecopt_boxed_if_let_some_some_x_a_get_mut_here_6655", || { let r = format!("{:?}", { vecopt_boxed_if_let_some_some_x_a_get_mut_here_6655(1) }); r });
    t.one("c2::vecopt_own_for_x_in_a_iter_mut_flatten__in_6663", || { let mut p0: Holder<Vec<Option<Own>>> = Holder { id: 7, x: vec![Some(Own::new(3, "c")), None, Some(Own::new(1, "a"))], name: "h".to_string() }; let r = format!("{:?}", { vecopt_own_for_x_in_a_iter_mut_flatten__in_6663(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::vecopt_pair_a_2_as_mut_map_x_x_0_is_some_6671", || { let mut p0: Vec<Option<Pair>> = vec![Some(Pair(3, 1)), None, Some(Pair(1, 2))]; let r = format!("{:?}", { vecopt_pair_a_2_as_mut_map_x_x_0_is_some_6671(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::vecopt_boxed_a_iter_mut_find_x_x_is_none__6679", || { let mut p0: Vec<Option<Box<Own>>> = vec![Some(Box::new(Own::new(3, "c"))), None, Some(Box::new(Own::new(1, "a")))]; let r = format!("{:?}", { vecopt_boxed_a_iter_mut_find_x_x_is_none__6679(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::vecopt_own_a_into_iter_flatten_collect__6687", || { let r = format!("{:?}", { vecopt_own_a_into_iter_flatten_collect__6687(vec![Some(Own::new(3, "c")), None, Some(Own::new(1, "a"))]) }); r });
    t.one("c2::vecopt_pair_a_into_iter_collect_option_v_here_6695", || { let r = format!("{:?}", { vecopt_pair_a_into_iter_collect_option_v_here_6695(1) }); r });
    t.one("c2::vecopt_string_a_into_iter_filter_map_x_x_l_6703", || { let r = format!("{:?}", { vecopt_string_a_into_iter_filter_map_x_x_l_6703(vec![Some("cc".to_string()), None, Some("a".to_string())]) }); r });
    t.one("c2::vecvec_pair_a_iter_map_r_r_len_collect_v_6711", || { let mut p0: Vec<Vec<Pair>> = vec![vec![Pair(3, 1), Pair(1, 2)], vec![], vec![Pair(2, 2)]]; let r = format!("{:?}", { vecvec_pair_a_iter_map_r_r_len_collect_v_6711(&p0) }); r });
    t.one("c2::vecvec_boxed_a_iter_flatten_map_x_k_sum_i_6719", || { let mut p0: Vec<Vec<Box<Own>>> = vec![vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a"))], vec![], vec![Box::new(Own::new(2, "b"))]]; let r = format!("{:?}", { vecvec_boxed_a_iter_flatten_map_x_k_sum_i_6719(&p0) }); r });
    t.one("c2::vecvec_own_a_0_1_6727", || { let mut p0: Vec<Vec<Own>> = vec![vec![Own::new(3, "c"), Own::new(1, "a")], vec![], vec![Own::new(2, "b")]]; let r = format!("{:?}", { vecvec_own_a_0_1_6727(&p0) }); r });
    t.one("c2::vecvec_tup_a_2_first_6735", || { let mut p0: Vec<Vec<(i32, String)>> = vec![vec![(3, "c".to_string()), (1, "a".to_string())], vec![], vec![(2, "b".to_string())]]; let r = format!("{:?}", { vecvec_tup_a_2_first_6735(&p0) }); r });
    t.one("c2::vecvec_string_a_iter_flat_map_r_r_iter_cou_6743", || { let mut p0: Vec<Vec<String>> = vec![vec!["cc".to_string(), "a".to_string()], vec![], vec!["bé".to_string()]]; let r = format!("{:?}", { vecvec_string_a_iter_flat_map_r_r_iter_cou_6743(&p0) }); r });
    t.one("c2::vecvec_kind_a_iter_any_r_r_is_empty_6751", || { let mut p0: Vec<Vec<Kind>> = vec![vec![Kind::Two(3), Kind::One], vec![], vec![Kind::Named { a: 2, b: "b".to_string() }]]; let r = format!("{:?}", { vecvec_kind_a_iter_any_r_r_is_empty_6751(&p0) }); r });
    t.one("c2::vecvec_tup_a_iter_any_r_r_is_empty_here_6759", || { let r = format!("{:?}", { vecvec_tup_a_iter_any_r_r_is_empty_here_6759(1) }); r });
    t.one("c2::vecvec_odd_a_concat_in_6767", || { let mut p0: Holder<Vec<Vec<Odd>>> = Holder { id: 7, x: vec![vec![Odd(3), Odd(-1)], vec![], vec![Odd(2)]], name: "h".to_string() }; let r = format!("{:?}", { vecvec_odd_a_concat_in_6767(&p0) }); r });
    t.one("c2::vecvec_boxed_a_0_clone_6775", || { let mut p0: Vec<Vec<Box<Own>>> = vec![vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a"))], vec![], vec![Box::new(Own::new(2, "b"))]]; let r = format!("{:?}", { vecvec_boxed_a_0_clone_6775(&p0) }); r });
    t.one("c2::vecvec_text_a_0_contains_1_6783", || { let mut p0: Vec<Vec<&'static str>> = vec![vec!["cc", "a"], vec![], vec!["bé"]]; let r = format!("{:?}", { vecvec_text_a_0_contains_1_6783(&p0) }); r });
    t.one("c2::vecvec_opt_let_mut_n_0_for_r_in_a_for_x_6791", || { let mut p0: Vec<Vec<Option<String>>> = vec![vec![Some("c".to_string()), None], vec![], vec![Some("b".to_string())]]; let r = format!("{:?}", { vecvec_opt_let_mut_n_0_for_r_in_a_for_x_6791(&p0) }); r });
    t.one("c2::vecvec_string_let_mut_n_0_for_r_in_a_for_x_here_6799", || { let r = format!("{:?}", { vecvec_string_let_mut_n_0_for_r_in_a_for_x_here_6799(1) }); r });
    t.one("c2::vecvec_f64_a_0_1_0_6808", || { let mut p0: Vec<Vec<f64>> = vec![vec![3.5, 1.0], vec![], vec![2.25]]; let r = format!("{:?}", { vecvec_f64_a_0_1_0_6808(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::vecvec_opt_a_1_extend_0_1_here_6816", || { let r = format!("{:?}", { vecvec_opt_a_1_extend_0_1_here_6816(1) }); r });
    t.one("c2::vecvec_own_for_r_in_a_iter_mut_r_push_1_6824", || { let mut p0: Vec<Vec<Own>> = vec![vec![Own::new(3, "c"), Own::new(1, "a")], vec![], vec![Own::new(2, "b")]]; let r = format!("{:?}", { vecvec_own_for_r_in_a_iter_mut_r_push_1_6824(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::vecvec_f64_for_r_in_a_iter_mut_for_x_in_in_6832", || { let mut p0: Holder<Vec<Vec<f64>>> = Holder { id: 7, x: vec![vec![3.5, 1.0], vec![], vec![2.25]], name: "h".to_string() }; let r = format!("{:?}", { vecvec_f64_for_r_in_a_iter_mut_for_x_in_in_6832(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::vecvec_boxed_a_0_swap_0_1_6840", || { let mut p0: Vec<Vec<Box<Own>>> = vec![vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a"))], vec![], vec![Box::new(Own::new(2, "b"))]]; let r = format!("{:?}", { vecvec_boxed_a_0_swap_0_1_6840(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::vecvec_own_a_swap_0_2_here_6848", || { let r = format!("{:?}", { vecvec_own_a_swap_0_2_here_6848(1) }); r });
    t.one("c2::vecvec_pair_a_push_vec_0_6856", || { let mut p0: Vec<Vec<Pair>> = vec![vec![Pair(3, 1), Pair(1, 2)], vec![], vec![Pair(2, 2)]]; let r = format!("{:?}", { vecvec_pair_a_push_vec_0_6856(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::vecvec_boxed_a_last_mut_unwrap_push_1_here_6864", || { let r = format!("{:?}", { vecvec_boxed_a_last_mut_unwrap_push_1_here_6864(1) }); r });
    t.one("c2::vecvec_text_a_remove_0_6872", || { let mut p0: Vec<Vec<&'static str>> = vec![vec!["cc", "a"], vec![], vec!["bé"]]; let r = format!("{:?}", { vecvec_text_a_remove_0_6872(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::vecvec_pair_a_iter_mut_for_each_r_r_clea_in_6880", || { let mut p0: Holder<Vec<Vec<Pair>>> = Holder { id: 7, x: vec![vec![Pair(3, 1), Pair(1, 2)], vec![], vec![Pair(2, 2)]], name: "h".to_string() }; let r = format!("{:?}", { vecvec_pair_a_iter_mut_for_each_r_r_clea_in_6880(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::vecvec_i32_std_mem_take_mut_a_0_6888", || { let mut p0: Vec<Vec<i32>> = vec![vec![3, 1], vec![], vec![2]]; let r = format!("{:?}", { vecvec_i32_std_mem_take_mut_a_0_6888(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::vecvec_text_let_r_mut_a_0_r_reverse_r_pu_here_6896", || { let r = format!("{:?}", { vecvec_text_let_r_mut_a_0_r_reverse_r_pu_here_6896(1) }); r });
    t.one("c2::vecvec_tup_a_into_iter_flatten_collect__here_6904", || { let r = format!("{:?}", { vecvec_tup_a_into_iter_flatten_collect__here_6904(1) }); r });
    t.one("c2::vecvec_own_a_into_iter_next_unwrap_6912", || { let r = format!("{:?}", { vecvec_own_a_into_iter_next_unwrap_6912(vec![vec![Own::new(3, "c"), Own::new(1, "a")], vec![], vec![Own::new(2, "b")]]) }); r });
    t.one("c2::one_pair_let_x_a_k_here_6920", || { let r = format!("{:?}", { one_pair_let_x_a_k_here_6920(1) }); r });
    t.one("c2::one_i32_let_x_a_k_in_6931", || { let mut p0: Holder<i32> = Holder { id: 7, x: 3, name: "h".to_string() }; let r = format!("{:?}", { one_i32_let_x_a_k_in_6931(&p0) }); r });
    t.one("c2::one_kind_let_x_a_k_6941", || { let mut p0: Kind = Kind::Two(3); let r = format!("{:?}", { one_kind_let_x_a_k_6941(&p0) }); r });
    t.one("c2::one_boxed_let_x_a_p_in_6953", || { let mut p0: Holder<Box<Own>> = Holder { id: 7, x: Box::new(Own::new(3, "c")), name: "h".to_string() }; let r = format!("{:?}", { one_boxed_let_x_a_p_in_6953(&p0) }); r });
    t.one("c2::one_text_let_x_a_p_here_6964", || { let r = format!("{:?}", { one_text_let_x_a_p_here_6964(1) }); r });
    t.one("c2::one_pair_let_x_a_p_in_6974", || { let mut p0: Holder<Pair> = Holder { id: 7, x: Pair(3, 1), name: "h".to_string() }; let r = format!("{:?}", { one_pair_let_x_a_p_in_6974(&p0) }); r });
    t.one("c2::one_u8_a_clone_6982", || { let mut p0: u8 = 3; let r = format!("{:?}", { one_u8_a_clone_6982(&p0) }); r });
    t.one("c2::one_u64_a_clone_in_6990", || { let mut p0: Holder<u64> = Holder { id: 7, x: 3, name: "h".to_string() }; let r = format!("{:?}", { one_u64_a_clone_in_6990(&p0) }); r });
    t.one("c2::one_char_a_clone_here_6998", || { let r = format!("{:?}", { one_char_a_clone_here_6998(1) }); r });
    t.one("c2::one_own_a_clone_here_7006", || { let r = format!("{:?}", { one_own_a_clone_here_7006(1) }); r });
    t.one("c2::one_odd_a_clone_7014", || { let mut p0: Odd = Odd(3); let r = format!("{:?}", { one_odd_a_clone_7014(&p0) }); r });
    t.one("c2::one_list_a_clone_here_7024", || { let r = format!("{:?}", { one_list_a_clone_here_7024(1) }); r });
    t.one("c2::one_kind_a_0_7032", || { let mut p0: Kind = Kind::Two(3); let r = format!("{:?}", { one_kind_a_0_7032(&p0) }); r });
    t.one("c2::one_opt_a_0_here_7040", || { let r = format!("{:?}", { one_opt_a_0_here_7040(1) }); r });
    t.one("c2::one_rc_a_0_7048", || { let mut p0: Rc<Own> = Rc::new(Own::new(3, "c")); let r = format!("{:?}", { one_rc_a_0_7048(&p0) }); r });
    t.one("c2::one_dur_a_0_in_7056", || { let mut p0: Holder<Duration> = Holder { id: 7, x: Duration::from_millis(3), name: "h".to_string() }; let r = format!("{:?}", { one_dur_a_0_in_7056(&p0) }); r });
    t.one("c2::one_usize_a_0_here_7064", || { let r = format!("{:?}", { one_usize_a_0_here_7064(1) }); r });
    t.one("c2::one_bool_a_0_7072", || { let mut p0: bool = true; let r = format!("{:?}", { one_bool_a_0_7072(&p0) }); r });
    t.one("c2::one_string_a_0_in_7080", || { let mut p0: Holder<String> = Holder { id: 7, x: "cc".to_string(), name: "h".to_string() }; let r = format!("{:?}", { one_string_a_0_in_7080(&p0) }); r });
    t.one("c2::one_pair_a_0_here_7088", || { let r = format!("{:?}", { one_pair_a_0_here_7088(1) }); r });
    t.one("c2::one_opt_a_eq_1_in_7096", || { let mut p0: Holder<Option<String>> = Holder { id: 7, x: Some("c".to_string()), name: "h".to_string() }; let r = format!("{:?}", { one_opt_a_eq_1_in_7096(&p0) }); r });
    t.one("c2::one_rc_a_eq_1_here_7104", || { let r = format!("{:?}", { one_rc_a_eq_1_here_7104(1) }); r });
    t.one("c2::one_i32_a_eq_1_7112", || { let mut p0: i32 = 3; let r = format!("{:?}", { one_i32_a_eq_1_7112(&p0) }); r });
    t.one("c2::one_usize_a_eq_1_in_7120", || { let mut p0: Holder<usize> = Holder { id: 7, x: 3, name: "h".to_string() }; let r = format!("{:?}", { one_usize_a_eq_1_in_7120(&p0) }); r });
    t.one("c2::one_bool_a_eq_1_here_7128", || { let r = format!("{:?}", { one_bool_a_eq_1_here_7128(1) }); r });
    t.one("c2::one_text_a_eq_1_7136", || { let mut p0: &'static str = "cc"; let r = format!("{:?}", { one_text_a_eq_1_7136(&p0) }); r });
    t.one("c2::one_kind_a_eq_1_here_7146", || { let r = format!("{:?}", { one_kind_a_eq_1_here_7146(1) }); r });
    t.one("c2::one_list_a_2_in_7154", || { let mut p0: Holder<Vec<i32>> = Holder { id: 7, x: vec![3, 1], name: "h".to_string() }; let r = format!("{:?}", { one_list_a_2_in_7154(&p0) }); r });
    t.one("c2::one_arr_a_2_here_7162", || { let r = format!("{:?}", { one_arr_a_2_here_7162(1) }); r });
    t.one("c2::one_u8_a_2_7170", || { let mut p0: u8 = 3; let r = format!("{:?}", { one_u8_a_2_7170(&p0) }); r });
    t.one("c2::one_u64_a_2_in_7178", || { let mut p0: Holder<u64> = Holder { id: 7, x: 3, name: "h".to_string() }; let r = format!("{:?}", { one_u64_a_2_in_7178(&p0) }); r });
    t.one("c2::one_char_a_2_here_7186", || { let r = format!("{:?}", { one_char_a_2_here_7186(1) }); r });
    t.one("c2::one_own_a_2_7194", || { let mut p0: Own = Own::new(3, "c"); let r = format!("{:?}", { one_own_a_2_7194(&p0) }); r });
    t.one("c2::one_odd_a_2_7203", || { let mut p0: Odd = Odd(3); let r = format!("{:?}", { one_odd_a_2_7203(&p0) }); r });
    t.one("c2::one_char_a_cmp_2_here_7211", || { let r = format!("{:?}", { one_char_a_cmp_2_here_7211(1) }); r });
    t.one("c2::one_own_a_cmp_2_7219", || { let mut p0: Own = Own::new(3, "c"); let r = format!("{:?}", { one_own_a_cmp_2_7219(&p0) }); r });
    t.one("c2::one_odd_a_cmp_2_7228", || { let mut p0: Odd = Odd(3); let r = format!("{:?}", { one_odd_a_cmp_2_7228(&p0) }); r });
    t.one("c2::one_opt_a_cmp_2_in_7236", || { let mut p0: Holder<Option<String>> = Holder { id: 7, x: Some("c".to_string()), name: "h".to_string() }; let r = format!("{:?}", { one_opt_a_cmp_2_in_7236(&p0) }); r });
    t.one("c2::one_rc_a_cmp_2_here_7244", || { let r = format!("{:?}", { one_rc_a_cmp_2_here_7244(1) }); r });
    t.one("c2::one_i32_a_cmp_2_7252", || { let mut p0: i32 = 3; let r = format!("{:?}", { one_i32_a_cmp_2_7252(&p0) }); r });
    t.one("c2::one_usize_a_cmp_2_in_7260", || { let mut p0: Holder<usize> = Holder { id: 7, x: 3, name: "h".to_string() }; let r = format!("{:?}", { one_usize_a_cmp_2_in_7260(&p0) }); r });
    t.one("c2::one_own_a_2_7268", || { let mut p0: Own = Own::new(3, "c"); let r = format!("{:?}", { one_own_a_2_7268(&p0) }); r });
    t.one("c2::one_odd_a_2_7277", || { let mut p0: Odd = Odd(3); let r = format!("{:?}", { one_odd_a_2_7277(&p0) }); r });
    t.one("c2::one_opt_a_2_in_7285", || { let mut p0: Holder<Option<String>> = Holder { id: 7, x: Some("c".to_string()), name: "h".to_string() }; let r = format!("{:?}", { one_opt_a_2_in_7285(&p0) }); r });
    t.one("c2::one_rc_a_2_here_7293", || { let r = format!("{:?}", { one_rc_a_2_here_7293(1) }); r });
    t.one("c2::one_i32_a_2_7301", || { let mut p0: i32 = 3; let r = format!("{:?}", { one_i32_a_2_7301(&p0) }); r });
    t.one("c2::one_usize_a_2_in_7309", || { let mut p0: Holder<usize> = Holder { id: 7, x: 3, name: "h".to_string() }; let r = format!("{:?}", { one_usize_a_2_in_7309(&p0) }); r });
    t.one("c2::one_bool_a_2_here_7317", || { let r = format!("{:?}", { one_bool_a_2_here_7317(1) }); r });
    t.one("c2::one_own_a_partial_cmp_1_in_7325", || { let mut p0: Holder<Own> = Holder { id: 7, x: Own::new(3, "c"), name: "h".to_string() }; let r = format!("{:?}", { one_own_a_partial_cmp_1_in_7325(&p0) }); r });
    t.one("c2::one_odd_a_partial_cmp_1_here_7333", || { let r = format!("{:?}", { one_odd_a_partial_cmp_1_here_7333(1) }); r });
    t.one("c2::one_list_a_partial_cmp_1_7341", || { let mut p0: Vec<i32> = vec![3, 1]; let r = format!("{:?}", { one_list_a_partial_cmp_1_7341(&p0) }); r });
    t.one("c2::one_rc_a_partial_cmp_1_in_7349", || { let mut p0: Holder<Rc<Own>> = Holder { id: 7, x: Rc::new(Own::new(3, "c")), name: "h".to_string() }; let r = format!("{:?}", { one_rc_a_partial_cmp_1_in_7349(&p0) }); r });
    t.one("c2::one_i32_a_partial_cmp_1_here_7357", || { let r = format!("{:?}", { one_i32_a_partial_cmp_1_here_7357(1) }); r });
    t.one("c2::one_u64_a_partial_cmp_1_7365", || { let mut p0: u64 = 3; let r = format!("{:?}", { one_u64_a_partial_cmp_1_7365(&p0) }); r });
    t.one("c2::one_bool_a_partial_cmp_1_in_7373", || { let mut p0: Holder<bool> = Holder { id: 7, x: true, name: "h".to_string() }; let r = format!("{:?}", { one_bool_a_partial_cmp_1_in_7373(&p0) }); r });
    t.one("c2::one_usize_a_to_string_7381", || { let mut p0: usize = 3; let r = format!("{:?}", { one_usize_a_to_string_7381(&p0) }); r });
    t.one("c2::one_f64_a_to_string_in_7389", || { let mut p0: Holder<f64> = Holder { id: 7, x: 3.5, name: "h".to_string() }; let r = format!("{:?}", { one_f64_a_to_string_in_7389(&p0) }); r });
    t.one("c2::one_string_a_to_string_here_7397", || { let r = format!("{:?}", { one_string_a_to_string_here_7397(1) }); r });
    t.one("c2::one_boxed_a_to_string_7405", || { let mut p0: Box<Own> = Box::new(Own::new(3, "c")); let r = format!("{:?}", { one_boxed_a_to_string_7405(&p0) }); r });
    t.one("c2::one_boxed_format_a_6_a_6_a_6_7413", || { let mut p0: Box<Own> = Box::new(Own::new(3, "c")); let r = format!("{:?}", { one_boxed_format_a_6_a_6_a_6_7413(&p0) }); r });
    t.one("c2::one_usize_format_a_6_a_6_a_6_here_7425", || { let r = format!("{:?}", { one_usize_format_a_6_a_6_a_6_here_7425(1) }); r });
    t.one("c2::one_char_format_a_6_a_6_a_6_here_7437", || { let r = format!("{:?}", { one_char_format_a_6_a_6_a_6_here_7437(1) }); r });
    t.one("c2::one_i32_format_a_a_7449", || { let mut p0: i32 = 3; let r = format!("{:?}", { one_i32_format_a_a_7449(&p0) }); r });
    t.one("c2::one_kind_format_a_a_7461", || { let mut p0: Kind = Kind::Two(3); let r = format!("{:?}", { one_kind_format_a_a_7461(&p0) }); r });
    t.one("c2::one_f64_a_7473", || { let mut p0: f64 = 3.5; let r = format!("{:?}", { one_f64_a_7473(&p0) }); r });
    t.one("c2::one_text_a_in_7481", || { let mut p0: Holder<&'static str> = Holder { id: 7, x: "cc", name: "h".to_string() }; let r = format!("{:?}", { one_text_a_in_7481(&p0) }); r });
    t.one("c2::one_dur_a_here_7489", || { let r = format!("{:?}", { one_dur_a_here_7489(1) }); r });
    t.one("c2::one_usize_a_7497", || { let mut p0: usize = 3; let r = format!("{:?}", { one_usize_a_7497(&p0) }); r });
    t.one("c2::one_f64_a_a_7505", || { let mut p0: f64 = 3.5; let r = format!("{:?}", { one_f64_a_a_7505(&p0) }); r });
    t.one("c2::one_text_a_a_7513", || { let mut p0: &'static str = "cc"; let r = format!("{:?}", { one_text_a_a_7513(&p0) }); r });
    t.one("c2::one_dur_a_a_7521", || { let mut p0: Duration = Duration::from_millis(3); let r = format!("{:?}", { one_dur_a_a_7521(&p0) }); r });
    t.one("c2::one_u8_a_a_in_7529", || { let mut p0: Holder<u8> = Holder { id: 7, x: 3, name: "h".to_string() }; let r = format!("{:?}", { one_u8_a_a_in_7529(&p0) }); r });
    t.one("c2::one_u8_vec_a_clone_a_clone_7537", || { let mut p0: u8 = 3; let r = format!("{:?}", { one_u8_vec_a_clone_a_clone_7537(&p0) }); r });
    t.one("c2::one_u64_vec_a_clone_a_clone_in_7545", || { let mut p0: Holder<u64> = Holder { id: 7, x: 3, name: "h".to_string() }; let r = format!("{:?}", { one_u64_vec_a_clone_a_clone_in_7545(&p0) }); r });
    t.one("c2::one_char_vec_a_clone_a_clone_here_7553", || { let r = format!("{:?}", { one_char_vec_a_clone_a_clone_here_7553(1) }); r });
    t.one("c2::one_own_vec_a_clone_a_clone_here_7561", || { let r = format!("{:?}", { one_own_vec_a_clone_a_clone_here_7561(1) }); r });
    t.one("c2::one_odd_vec_a_clone_a_clone_7569", || { let mut p0: Odd = Odd(3); let r = format!("{:?}", { one_odd_vec_a_clone_a_clone_7569(&p0) }); r });
    t.one("c2::one_opt_vec_a_clone_a_clone_in_7577", || { let mut p0: Holder<Option<String>> = Holder { id: 7, x: Some("c".to_string()), name: "h".to_string() }; let r = format!("{:?}", { one_opt_vec_a_clone_a_clone_in_7577(&p0) }); r });
    t.one("c2::one_rc_vec_a_clone_a_clone_here_7585", || { let r = format!("{:?}", { one_rc_vec_a_clone_a_clone_here_7585(1) }); r });
    t.one("c2::one_u8_vec_a_clone_3_in_7593", || { let mut p0: Holder<u8> = Holder { id: 7, x: 3, name: "h".to_string() }; let r = format!("{:?}", { one_u8_vec_a_clone_3_in_7593(&p0) }); r });
    t.one("c2::one_f64_vec_a_clone_3_here_7601", || { let r = format!("{:?}", { one_f64_vec_a_clone_3_here_7601(1) }); r });
    t.one("c2::one_string_vec_a_clone_3_7609", || { let mut p0: String = "cc".to_string(); let r = format!("{:?}", { one_string_vec_a_clone_3_7609(&p0) }); r });
    t.one("c2::one_pair_vec_a_clone_3_7617", || { let mut p0: Pair = Pair(3, 1); let r = format!("{:?}", { one_pair_vec_a_clone_3_7617(&p0) }); r });
    t.one("c2::one_odd_vec_a_clone_3_in_7625", || { let mut p0: Holder<Odd> = Holder { id: 7, x: Odd(3), name: "h".to_string() }; let r = format!("{:?}", { one_odd_vec_a_clone_3_in_7625(&p0) }); r });
    t.one("c2::one_list_vec_a_clone_3_here_7633", || { let r = format!("{:?}", { one_list_vec_a_clone_3_here_7633(1) }); r });
    t.one("c2::one_arr_vec_a_clone_3_7641", || { let mut p0: [u8; 2] = [3, 1]; let r = format!("{:?}", { one_arr_vec_a_clone_3_7641(&p0) }); r });
    t.one("c2::one_i32_some_a_in_7649", || { let mut p0: Holder<i32> = Holder { id: 7, x: 3, name: "h".to_string() }; let r = format!("{:?}", { one_i32_some_a_in_7649(&p0) }); r });
    t.one("c2::one_kind_some_a_in_7657", || { let mut p0: Holder<Kind> = Holder { id: 7, x: Kind::Two(3), name: "h".to_string() }; let r = format!("{:?}", { one_kind_some_a_in_7657(&p0) }); r });
    t.one("c2::one_opt_some_a_in_7665", || { let mut p0: Holder<Option<String>> = Holder { id: 7, x: Some("c".to_string()), name: "h".to_string() }; let r = format!("{:?}", { one_opt_some_a_in_7665(&p0) }); r });
    t.one("c2::one_kind_1_a_1_7673", || { let mut p0: Kind = Kind::Two(3); let r = format!("{:?}", { one_kind_1_a_1_7673(&p0) }); r });
    t.one("c2::one_opt_1_a_1_7681", || { let mut p0: Option<String> = Some("c".to_string()); let r = format!("{:?}", { one_opt_1_a_1_7681(&p0) }); r });
    t.one("c2::one_text_a_1_7689", || { let mut p0: &'static str = "cc"; let r = format!("{:?}", { one_text_a_1_7689(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::one_f64_a_1_in_7697", || { let mut p0: Holder<f64> = Holder { id: 7, x: 3.5, name: "h".to_string() }; let r = format!("{:?}", { one_f64_a_1_in_7697(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::one_opt_a_1_here_7705", || { let r = format!("{:?}", { one_opt_a_1_here_7705(1) }); r });
    t.one("c2::one_own_std_mem_replace_mut_a_1_7713", || { let mut p0: Own = Own::new(3, "c"); let r = format!("{:?}", { one_own_std_mem_replace_mut_a_1_7713(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::one_f64_std_mem_replace_mut_a_1_here_7721", || { let r = format!("{:?}", { one_f64_std_mem_replace_mut_a_1_here_7721(1) }); r });
    t.one("c2::one_opt_std_mem_replace_mut_a_1_7729", || { let mut p0: Option<String> = Some("c".to_string()); let r = format!("{:?}", { one_opt_std_mem_replace_mut_a_1_7729(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::one_i32_std_mem_replace_mut_a_1_in_7737", || { let mut p0: Holder<i32> = Holder { id: 7, x: 3, name: "h".to_string() }; let r = format!("{:?}", { one_i32_std_mem_replace_mut_a_1_in_7737(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::one_f64_std_mem_swap_mut_a_mut_2_here_7746", || { let r = format!("{:?}", { one_f64_std_mem_swap_mut_a_mut_2_here_7746(1) }); r });
    t.one("c2::one_opt_std_mem_swap_mut_a_mut_2_7754", || { let mut p0: Option<String> = Some("c".to_string()); let r = format!("{:?}", { one_opt_std_mem_swap_mut_a_mut_2_7754(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::one_i32_std_mem_swap_mut_a_mut_2_in_7762", || { let mut p0: Holder<i32> = Holder { id: 7, x: 3, name: "h".to_string() }; let r = format!("{:?}", { one_i32_std_mem_swap_mut_a_mut_2_in_7762(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::one_dur_std_mem_take_mut_a_here_7770", || { let r = format!("{:?}", { one_dur_std_mem_take_mut_a_here_7770(1) }); r });
    t.one("c2::one_usize_std_mem_take_mut_a_in_7778", || { let mut p0: Holder<usize> = Holder { id: 7, x: 3, name: "h".to_string() }; let r = format!("{:?}", { one_usize_std_mem_take_mut_a_in_7778(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::one_bool_std_mem_take_mut_a_here_7786", || { let r = format!("{:?}", { one_bool_std_mem_take_mut_a_here_7786(1) }); r });
    t.one("c2::one_text_std_mem_take_mut_a_7794", || { let mut p0: &'static str = "cc"; let r = format!("{:?}", { one_text_std_mem_take_mut_a_7794(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::one_kind_std_mem_take_mut_a_7802", || { let mut p0: Kind = Kind::Two(3); let r = format!("{:?}", { one_kind_std_mem_take_mut_a_7802(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::one_tup_std_mem_take_mut_a_in_7810", || { let mut p0: Holder<(i32, String)> = Holder { id: 7, x: (3, "c".to_string()), name: "h".to_string() }; let r = format!("{:?}", { one_tup_std_mem_take_mut_a_in_7810(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::one_boxed_std_mem_take_mut_a_here_7818", || { let r = format!("{:?}", { one_boxed_std_mem_take_mut_a_here_7818(1) }); r });
    t.one("c2::one_f64_a_2_7826", || { let mut p0: f64 = 3.5; let r = format!("{:?}", { one_f64_a_2_7826(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::one_usize_a_2_here_7834", || { let r = format!("{:?}", { one_usize_a_2_here_7834(1) }); r });
    t.one("c2::one_usize_a_a_2_1_in_7842", || { let mut p0: Holder<usize> = Holder { id: 7, x: 3, name: "h".to_string() }; let r = format!("{:?}", { one_usize_a_a_2_1_in_7842(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::one_u64_a_clone_from_2_7850", || { let mut p0: u64 = 3; let r = format!("{:?}", { one_u64_a_clone_from_2_7850(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::one_bool_a_clone_from_2_in_7858", || { let mut p0: Holder<bool> = Holder { id: 7, x: true, name: "h".to_string() }; let r = format!("{:?}", { one_bool_a_clone_from_2_in_7858(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::one_text_a_clone_from_2_here_7866", || { let r = format!("{:?}", { one_text_a_clone_from_2_here_7866(1) }); r });
    t.one("c2::one_kind_a_clone_from_2_7874", || { let mut p0: Kind = Kind::Two(3); let r = format!("{:?}", { one_kind_a_clone_from_2_7874(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::one_opt_a_clone_from_2_7883", || { let mut p0: Option<String> = Some("c".to_string()); let r = format!("{:?}", { one_opt_a_clone_from_2_7883(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::one_boxed_a_clone_from_2_in_7891", || { let mut p0: Holder<Box<Own>> = Holder { id: 7, x: Box::new(Own::new(3, "c")), name: "h".to_string() }; let r = format!("{:?}", { one_boxed_a_clone_from_2_in_7891(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::one_dur_a_clone_from_2_here_7899", || { let r = format!("{:?}", { one_dur_a_clone_from_2_here_7899(1) }); r });
    t.one("c2::one_pair_a_7907", || { let r = format!("{:?}", { one_pair_a_7907(Pair(3, 1)) }); r });
    t.one("c2::one_i32_a_7915", || { let r = format!("{:?}", { one_i32_a_7915(3) }); r });
    t.one("c2::one_f64_some_a_here_7923", || { let r = format!("{:?}", { one_f64_some_a_here_7923(1) }); r });
    t.one("c2::one_string_some_a_7933", || { let r = format!("{:?}", { one_string_some_a_7933("cc".to_string()) }); r });
    t.one("c2::one_pair_a_1_here_7941", || { let r = format!("{:?}", { one_pair_a_1_here_7941(1) }); r });
    t.one("c2::one_string_a_1_7949", || { let r = format!("{:?}", { one_string_a_1_7949("cc".to_string()) }); r });
    t.one("c2::one_f64_a_1_here_7957", || { let r = format!("{:?}", { one_f64_a_1_here_7957(1) }); r });
    t.one("c2::one_string_vec_a_7965", || { let r = format!("{:?}", { one_string_vec_a_7965("cc".to_string()) }); r });
    t.one("c2::one_f64_vec_a_here_7973", || { let r = format!("{:?}", { one_f64_vec_a_here_7973(1) }); r });
    t.one("c2::one_string_box_new_a_7981", || { let r = format!("{:?}", { one_string_box_new_a_7981("cc".to_string()) }); r });
    t.one("c2::one_f64_box_new_a_here_7989", || { let r = format!("{:?}", { one_f64_box_new_a_here_7989(1) }); r });
    t.one("c2::one_string_ok_a_7997", || { let r = format!("{:?}", { one_string_ok_a_7997("cc".to_string()) }); r });
    t.one("c2::one_f64_ok_a_here_8005", || { let r = format!("{:?}", { one_f64_ok_a_here_8005(1) }); r });
    t.one("c2::one_i32_holder_id_1_x_a_name_string__here_8013", || { let r = format!("{:?}", { one_i32_holder_id_1_x_a_name_string__here_8013(1) }); r });
    t.one("c2::one_f64_holder_id_1_x_a_name_string__here_8021", || { let r = format!("{:?}", { one_f64_holder_id_1_x_a_name_string__here_8021(1) }); r });
    t.one("c2::one_boxed_holder_id_1_x_a_name_string__here_8029", || { let r = format!("{:?}", { one_boxed_holder_id_1_x_a_name_string__here_8029(1) }); r });
    t.one("c2::one_f64_let_f_move_a_f_here_8037", || { let r = format!("{:?}", { one_f64_let_f_move_a_f_here_8037(1) }); r });
    t.one("c2::one_boxed_let_f_move_a_f_here_8045", || { let r = format!("{:?}", { one_boxed_let_f_move_a_f_here_8045(1) }); r });
    t.one("c2::one_f64_let_b_a_b_8053", || { let r = format!("{:?}", { one_f64_let_b_a_b_8053(3.5) }); r });
    t.one("c2::one_boxed_let_b_a_b_8061", || { let r = format!("{:?}", { one_boxed_let_b_a_b_8061(Box::new(Own::new(3, "c"))) }); r });
    t.one("c2::one_string_a_max_1_8069", || { let r = format!("{:?}", { one_string_a_max_1_8069("cc".to_string()) }); r });
    t.one("c2::one_odd_a_max_1_8077", || { let r = format!("{:?}", { one_odd_a_max_1_8077(Odd(3)) }); r });
    t.one("c2::one_boxed_a_max_1_8085", || { let r = format!("{:?}", { one_boxed_a_max_1_8085(Box::new(Own::new(3, "c"))) }); r });
    t.one("c2::one_i32_a_max_1_8093", || { let r = format!("{:?}", { one_i32_a_max_1_8093(3) }); r });
    t.one("c2::one_bool_a_max_1_8101", || { let r = format!("{:?}", { one_bool_a_max_1_8101(true) }); r });
    t.one("c2::one_odd_std_cmp_min_a_2_8109", || { let r = format!("{:?}", { one_odd_std_cmp_min_a_2_8109(Odd(3)) }); r });
    t.one("c2::one_boxed_std_cmp_min_a_2_8117", || { let r = format!("{:?}", { one_boxed_std_cmp_min_a_2_8117(Box::new(Own::new(3, "c"))) }); r });
    t.one("c2::one_i32_std_cmp_min_a_2_8125", || { let r = format!("{:?}", { one_i32_std_cmp_min_a_2_8125(3) }); r });
    t.one("c2::one_bool_std_cmp_min_a_2_8133", || { let r = format!("{:?}", { one_bool_std_cmp_min_a_2_8133(true) }); r });
    t.one("c2::one_f64_if_1_2_a_else_1_8141", || { let r = format!("{:?}", { one_f64_if_1_2_a_else_1_8141(3.5) }); r });
    t.one("c2::one_boxed_if_1_2_a_else_1_8149", || { let r = format!("{:?}", { one_boxed_if_1_2_a_else_1_8149(Box::new(Own::new(3, "c"))) }); r });
    t.one("c2::one_kind_match_3_1_1___a_8157", || { let r = format!("{:?}", { one_kind_match_3_1_1___a_8157(Kind::Two(3)) }); r });
    t.one("c2::one_opt_match_3_1_1___a_here_8165", || { let r = format!("{:?}", { one_opt_match_3_1_1___a_here_8165(1) }); r });
    t.one("c2::one_own_match_3_1_1___a_here_8173", || { let r = format!("{:?}", { one_own_match_3_1_1___a_here_8173(1) }); r });
    t.one("c2::one_opt_std_iter_once_a_collect_vec_here_8181", || { let r = format!("{:?}", { one_opt_std_iter_once_a_collect_vec_here_8181(1) }); r });
    t.one("c2::one_own_std_iter_once_a_collect_vec_here_8189", || { let r = format!("{:?}", { one_own_std_iter_once_a_collect_vec_here_8189(1) }); r });
    t.one("c2::one_f64_std_iter_repeat_a_take_2_col_here_8197", || { let r = format!("{:?}", { one_f64_std_iter_repeat_a_take_2_col_here_8197(1) }); r });
    t.one("c2::one_own_std_iter_repeat_a_take_2_col_8205", || { let r = format!("{:?}", { one_own_std_iter_repeat_a_take_2_col_8205(Own::new(3, "c")) }); r });
    t.one("c2::one_tup_std_iter_repeat_a_take_2_col_8213", || { let r = format!("{:?}", { one_tup_std_iter_repeat_a_take_2_col_8213((3, "c".to_string())) }); r });
    t.one("c2::one_rc_std_iter_repeat_a_take_2_col_8221", || { let r = format!("{:?}", { one_rc_std_iter_repeat_a_take_2_col_8221(Rc::new(Own::new(3, "c"))) }); r });
    t.one("c2::one_u8_std_iter_repeat_a_take_2_col_8229", || { let r = format!("{:?}", { one_u8_std_iter_repeat_a_take_2_col_8229(3) }); r });
    t.one("c2::one_boxed_let_mut_l_vec_new_l_push_a_l_here_8237", || { let r = format!("{:?}", { one_boxed_let_mut_l_vec_new_l_push_a_l_here_8237(1) }); r });
    t.one("c2::one_kind_let_mut_l_vec_new_l_push_a_l_8245", || { let r = format!("{:?}", { one_kind_let_mut_l_vec_new_l_push_a_l_8245(Kind::Two(3)) }); r });
    t.one("c2::one_boxed_let_mut_m_hashmap_new_m_inse_here_8253", || { let r = format!("{:?}", { one_boxed_let_mut_m_hashmap_new_m_inse_here_8253(1) }); r });
    t.one("c2::one_kind_let_mut_m_hashmap_new_m_inse_8261", || { let r = format!("{:?}", { one_kind_let_mut_m_hashmap_new_m_inse_8261(Kind::Two(3)) }); r });
    t.one("c2::one_u8_let___a_default_default_8269", || { let r = format!("{:?}", { one_u8_let___a_default_default_8269(3) }); r });
    t.one("c2::one_bool_let___a_default_default_here_8277", || { let r = format!("{:?}", { one_bool_let___a_default_default_here_8277(1) }); r });
    t.one("c2::one_pair_let___a_default_default_8285", || { let r = format!("{:?}", { one_pair_let___a_default_default_8285(Pair(3, 1)) }); r });
    t.one("c2::one_opt_let___a_default_default_8293", || { let r = format!("{:?}", { one_opt_let___a_default_default_8293(Some("c".to_string())) }); r });
    t.one("c2::one_arr_let___a_default_default_8301", || { let r = format!("{:?}", { one_arr_let___a_default_default_8301([3, 1]) }); r });
    t.one("c2::one_u64_let___a_t_default_here_8309", || { let r = format!("{:?}", { one_u64_let___a_t_default_here_8309(1) }); r });
    t.one("c2::one_string_let___a_t_default_here_8317", || { let r = format!("{:?}", { one_string_let___a_t_default_here_8317(1) }); r });
    t.one("c2::one_odd_let___a_t_default_8325", || { let r = format!("{:?}", { one_odd_let___a_t_default_8325(Odd(3)) }); r });
    t.one("c2::one_boxed_let___a_t_default_8333", || { let r = format!("{:?}", { one_boxed_let___a_t_default_8333(Box::new(Own::new(3, "c"))) }); r });
    t.one("c2::one_i32_let___a_t_default_8341", || { let r = format!("{:?}", { one_i32_let___a_t_default_8341(3) }); r });
    t.one("c2::str1_a_is_empty_8349", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { str1_a_is_empty_8349(&p0) }); r });
    t.one("c2::str1_a_trim_end_8357", || { let mut p0: String = "line one\nline two\r\n\nlast".to_string(); let r = format!("{:?}", { str1_a_trim_end_8357(&p0) }); r });
    t.one("c2::str0_a_trim_matches_c_char_c_is_a_8365", || { let r = format!("{:?}", { str0_a_trim_matches_c_char_c_is_a_8365(" Hello, wörld: a=1; b = 22 ") }); r });
    t.one("c2::str3_a_to_lowercase_8373", || { let r = format!("{:?}", { str3_a_to_lowercase_8373(1) }); r });
    t.one("c2::str4_a_eq_ignore_ascii_case_x_8381", || { let mut p0: Holder<String> = Holder { id: 7, x: " Hello, wörld: a=1; b = 22 ".to_string(), name: "h".to_string() }; let r = format!("{:?}", { str4_a_eq_ignore_ascii_case_x_8381(&p0) }); r });
    t.one("c2::str1_a_contains_char_is_numeric_8389", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { str1_a_contains_char_is_numeric_8389(&p0) }); r });
    t.one("c2::str1_a_contains_x_1_8397", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { str1_a_contains_x_1_8397(&p0) }); r });
    t.one("c2::str3_a_contains_lo_to_string_8405", || { let r = format!("{:?}", { str3_a_contains_lo_to_string_8405(1) }); r });
    t.one("c2::str4_a_starts_with_8413", || { let mut p0: Holder<String> = Holder { id: 7, x: " Hello, wörld: a=1; b = 22 ".to_string(), name: "h".to_string() }; let r = format!("{:?}", { str4_a_starts_with_8413(&p0) }); r });
    t.one("c2::str1_a_ends_with_22_8421", || { let mut p0: String = "line one\nline two\r\n\nlast".to_string(); let r = format!("{:?}", { str1_a_ends_with_22_8421(&p0) }); r });
    t.one("c2::str1_a_find_ö_8429", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { str1_a_find_ö_8429(&p0) }); r });
    t.one("c2::str2_a_find_8437", || { let mut p0: String = "line one\nline two\r\n\nlast".to_string(); let r = format!("{:?}", { str2_a_find_8437(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::str4_a_rfind_zz_8445", || { let mut p0: Holder<String> = Holder { id: 7, x: " Hello, wörld: a=1; b = 22 ".to_string(), name: "h".to_string() }; let r = format!("{:?}", { str4_a_rfind_zz_8445(&p0) }); r });
    t.one("c2::str0_a_replacen_l___2_8453", || { let r = format!("{:?}", { str0_a_replacen_l___2_8453(" Hello, wörld: a=1; b = 22 ") }); r });
    t.one("c2::str3_a_split_map_s_s_len_collect__8461", || { let r = format!("{:?}", { str3_a_split_map_s_s_len_collect__8461(1) }); r });
    t.one("c2::str1_a_split_last_8469", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { str1_a_split_last_8469(&p0) }); r });
    t.one("c2::str1_a_rsplitn_2_nth_1_8477", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { str1_a_rsplitn_2_nth_1_8477(&p0) }); r });
    t.one("c2::str1_a_split_inclusive_collect_ve_8485", || { let mut p0: String = "line one\nline two\r\n\nlast".to_string(); let r = format!("{:?}", { str1_a_split_inclusive_collect_ve_8485(&p0) }); r });
    t.one("c2::str1_a_split_ascii_whitespace_cou_8493", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { str1_a_split_ascii_whitespace_cou_8493(&p0) }); r });
    t.one("c2::str1_a_split_whitespace_last_8501", || { let mut p0: String = "line one\nline two\r\n\nlast".to_string(); let r = format!("{:?}", { str1_a_split_whitespace_last_8501(&p0) }); r });
    t.one("c2::str2_a_rsplit_once_is_some_8509", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { str2_a_rsplit_once_is_some_8509(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::str0_a_lines_map_l_l_trim_len_max_8517", || { let r = format!("{:?}", { str0_a_lines_map_l_l_trim_len_max_8517("line one\nline two\r\n\nlast") }); r });
    t.one("c2::str1_a_chars_count_8525", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { str1_a_chars_count_8525(&p0) }); r });
    t.one("c2::str3_a_chars_filter_c_c_is_alphab_8533", || { let r = format!("{:?}", { str3_a_chars_filter_c_c_is_alphab_8533(1) }); r });
    t.one("c2::str3_a_chars_next_8541", || { let r = format!("{:?}", { str3_a_chars_next_8541(1) }); r });
    t.one("c2::str0_a_chars_next_back_8549", || { let r = format!("{:?}", { str0_a_chars_next_back_8549(" Hello, wörld: a=1; b = 22 ") }); r });
    t.one("c2::str1_a_chars_any_char_is_uppercas_8557", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { str1_a_chars_any_char_is_uppercas_8557(&p0) }); r });
    t.one("c2::str2_a_chars_flat_map_c_c_to_uppe_8565", || { let mut p0: String = "line one\nline two\r\n\nlast".to_string(); let r = format!("{:?}", { str2_a_chars_flat_map_c_c_to_uppe_8565(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::str3_a_chars_position_c_c_w_8573", || { let r = format!("{:?}", { str3_a_chars_position_c_c_w_8573(1) }); r });
    t.one("c2::str4_a_chars_collect_vec_char_8581", || { let mut p0: Holder<String> = Holder { id: 7, x: " Hello, wörld: a=1; b = 22 ".to_string(), name: "h".to_string() }; let r = format!("{:?}", { str4_a_chars_collect_vec_char_8581(&p0) }); r });
    t.one("c2::str1_a_chars_zip_a_chars_skip_1_f_8589", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { str1_a_chars_zip_a_chars_skip_1_f_8589(&p0) }); r });
    t.one("c2::str1_a_chars_skip_while_c_c_is_wh_8597", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { str1_a_chars_skip_while_c_c_is_wh_8597(&p0) }); r });
    t.one("c2::str3_a_char_indices_rev_next_8605", || { let r = format!("{:?}", { str3_a_char_indices_rev_next_8605(1) }); r });
    t.one("c2::str1_a_bytes_rev_next_8613", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { str1_a_bytes_rev_next_8613(&p0) }); r });
    t.one("c2::str3_a_as_bytes_len_8621", || { let r = format!("{:?}", { str3_a_as_bytes_len_8621(1) }); r });
    t.one("c2::str0_a_as_bytes_3_8629", || { let r = format!("{:?}", { str0_a_as_bytes_3_8629(" Hello, wörld: a=1; b = 22 ") }); r });
    t.one("c2::str1_a_as_bytes_first_copied_8637", || { let mut p0: String = "line one\nline two\r\n\nlast".to_string(); let r = format!("{:?}", { str1_a_as_bytes_first_copied_8637(&p0) }); r });
    t.one("c2::str1_a_2_8645", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { str1_a_2_8645(&p0) }); r });
    t.one("c2::str0_a_get_100_is_none_8653", || { let r = format!("{:?}", { str0_a_get_100_is_none_8653(" Hello, wörld: a=1; b = 22 ") }); r });
    t.one("c2::str0_a_strip_prefix_8661", || { let r = format!("{:?}", { str0_a_strip_prefix_8661(" Hello, wörld: a=1; b = 22 ") }); r });
    t.one("c2::str1_a_matches_l_count_8669", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { str1_a_matches_l_count_8669(&p0) }); r });
    t.one("c2::str0_a_repeat_2_8677", || { let r = format!("{:?}", { str0_a_repeat_2_8677(" Hello, wörld: a=1; b = 22 ") }); r });
    t.one("c2::str0_a_parse_i32_map_err_e_e_to_s_8685", || { let r = format!("{:?}", { str0_a_parse_i32_map_err_e_e_to_s_8685(" Hello, wörld: a=1; b = 22 ") }); r });
    t.one("c2::str3_a_to_string_8694", || { let r = format!("{:?}", { str3_a_to_string_8694(1) }); r });
    t.one("c2::str1_a_is_ascii_8703", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { str1_a_is_ascii_8703(&p0) }); r });
    t.one("c2::str1_a_char_indices_map_i_c_i_c_l_8711", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { str1_a_char_indices_map_i_c_i_c_l_8711(&p0) }); r });
    t.one("c2::str2_a_x_8722", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { str2_a_x_8722(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::str3_a_as_bytes_iter_rev_map_b_b__8730", || { let r = format!("{:?}", { str3_a_as_bytes_iter_rev_map_b_b__8730(1) }); r });
    t.one("c2::str4_a_as_bytes_chunks_4_map_c_c__8738", || { let mut p0: Holder<String> = Holder { id: 7, x: " Hello, wörld: a=1; b = 22 ".to_string(), name: "h".to_string() }; let r = format!("{:?}", { str4_a_as_bytes_chunks_4_map_c_c__8738(&p0) }); r });
    t.one("c2::str1_format_a_8746", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { str1_format_a_8746(&p0) }); r });
    t.one("c2::str1_some_a_len_filter_n_n_3_8754", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { str1_some_a_len_filter_n_n_3_8754(&p0) }); r });
    t.one("c2::str3_let_mut_it_a_chars_peekable__8762", || { let r = format!("{:?}", { str3_let_mut_it_a_chars_peekable__8762(1) }); r });
    t.one("c2::str4_let_b_a_as_bytes_let_mut_i_0_8770", || { let mut p0: Holder<String> = Holder { id: 7, x: " Hello, wörld: a=1; b = 22 ".to_string(), name: "h".to_string() }; let r = format!("{:?}", { str4_let_b_a_as_bytes_let_mut_i_0_8770(&p0) }); r });
    t.one("c2::str1_cow_from_a_len_8778", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { str1_cow_from_a_len_8778(&p0) }); r });
    t.one("c2::str1_path_new_a_components_count_8786", || { let mut p0: String = "line one\nline two\r\n\nlast".to_string(); let r = format!("{:?}", { str1_path_new_a_components_count_8786(&p0) }); r });
    t.one("c2::strm_a_push_str_2_to_string_8794", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { strm_a_push_str_2_to_string_8794(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::strm_a_insert_str_1_in_8802", || { let mut p0: Holder<String> = Holder { id: 7, x: " Hello, wörld: a=1; b = 22 ".to_string(), name: "h".to_string() }; let r = format!("{:?}", { strm_a_insert_str_1_in_8802(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::strm_a_truncate_4_here_8810", || { let r = format!("{:?}", { strm_a_truncate_4_here_8810(1) }); r });
    t.one("c2::strm_a_drain_3_collect_string_8818", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { strm_a_drain_3_collect_string_8818(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::strm_a_extend_a_b_in_8826", || { let mut p0: Holder<String> = Holder { id: 7, x: " Hello, wörld: a=1; b = 22 ".to_string(), name: "h".to_string() }; let r = format!("{:?}", { strm_a_extend_a_b_in_8826(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::strm_a_make_ascii_uppercase_here_8834", || { let r = format!("{:?}", { strm_a_make_ascii_uppercase_here_8834(1) }); r });
    t.one("c2::strm_a_a_trim_to_string_8842", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { strm_a_a_trim_to_string_8842(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::strm_a_format_a_a_in_8850", || { let mut p0: Holder<String> = Holder { id: 7, x: " Hello, wörld: a=1; b = 22 ".to_string(), name: "h".to_string() }; let r = format!("{:?}", { strm_a_format_a_a_in_8850(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::strm_use_std_fmt_write_write_a_02_in_8859", || { let mut p0: Holder<String> = Holder { id: 7, x: " Hello, wörld: a=1; b = 22 ".to_string(), name: "h".to_string() }; let r = format!("{:?}", { strm_use_std_fmt_write_write_a_02_in_8859(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::strm_while_a_ends_with_a_pop_here_8867", || { let r = format!("{:?}", { strm_while_a_ends_with_a_pop_here_8867(1) }); r });
    t.one("c2::strm_let_n_a_len_a_push_n_8875", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { strm_let_n_a_len_a_push_n_8875(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::stro_a_chars_rev_collect_string_8883", || { let r = format!("{:?}", { stro_a_chars_rev_collect_string_8883(" Hello, wörld: a=1; b = 22 ".to_string()) }); r });
    t.one("c2::stro_a_x_to_string_8891", || { let r = format!("{:?}", { stro_a_x_to_string_8891(" Hello, wörld: a=1; b = 22 ".to_string()) }); r });
    t.one("c2::stro_a_x_to_string_concat_8899", || { let r = format!("{:?}", { stro_a_x_to_string_concat_8899(" Hello, wörld: a=1; b = 22 ".to_string()) }); r });
    t.one("c2::num_a_parse_i64_unwrap_8907", || { let r = format!("{:?}", { num_a_parse_i64_unwrap_8907("42") }); r });
    t.one("c2::num_a_parse_string_unwrap_8915", || { let r = format!("{:?}", { num_a_parse_string_unwrap_8915("42") }); r });
    t.one("c2::num_a_bytes_map_b_b_b_0_collect__8923", || { let r = format!("{:?}", { num_a_bytes_map_b_b_b_0_collect__8923("42") }); r });
    t.one("c2::char_a_is_whitespace_8931", || { let r = format!("{:?}", { char_a_is_whitespace_8931('f') }); r });
    t.one("c2::char_a_is_ascii_8939", || { let r = format!("{:?}", { char_a_is_ascii_8939('f') }); r });
    t.one("c2::char_a_is_ascii_alphanumeric_8947", || { let r = format!("{:?}", { char_a_is_ascii_alphanumeric_8947('f') }); r });
    t.one("c2::char_a_is_ascii_whitespace_8955", || { let r = format!("{:?}", { char_a_is_ascii_whitespace_8955('f') }); r });
    t.one("c2::char_a_to_digit_36_8963", || { let r = format!("{:?}", { char_a_to_digit_36_8963('f') }); r });
    t.one("c2::char_a_to_uppercase_collect_strin_8971", || { let r = format!("{:?}", { char_a_to_uppercase_collect_strin_8971('f') }); r });
    t.one("c2::char_a_as_u32_8979", || { let r = format!("{:?}", { char_a_as_u32_8979('f') }); r });
    t.one("c2::char_a_to_string_8987", || { let r = format!("{:?}", { char_a_to_string_8987('f') }); r });
    t.one("c2::char_char_from_u32_a_as_u32_1_8995", || { let r = format!("{:?}", { char_char_from_u32_a_as_u32_1_8995('f') }); r });
    t.one("c2::char_a_max_b_9003", || { let r = format!("{:?}", { char_a_max_b_9003('f') }); r });
    t.one("c2::char_a_encode_utf8_mut_0_4_len_9011", || { let r = format!("{:?}", { char_a_encode_utf8_mut_0_4_len_9011('f') }); r });
    t.one("c2::char_a_x_iter_collect_string_9019", || { let r = format!("{:?}", { char_a_x_iter_collect_string_9019('f') }); r });
    t.one("c2::int_i32_a_b_9027", || { let r = format!("{:?}", { int_i32_a_b_9027(5, 2) }); r });
    t.one("c2::int_i8_a_b_9035", || { let r = format!("{:?}", { int_i8_a_b_9035(5, 2) }); r });
    t.one("c2::int_usize_a_b_9043", || { let r = format!("{:?}", { int_usize_a_b_9043(5, 2) }); r });
    t.one("c2::int_i16_a_9051", || { let r = format!("{:?}", { int_i16_a_9051(5, 2) }); r });
    t.one("c2::int_u64_a_b_9059", || { let r = format!("{:?}", { int_u64_a_b_9059(5, 2) }); r });
    t.one("c2::int_i32_a_2_9067", || { let r = format!("{:?}", { int_i32_a_2_9067(5, 2) }); r });
    t.one("c2::int_i8_a_pow_2_9075", || { let r = format!("{:?}", { int_i8_a_pow_2_9075(5, 2) }); r });
    t.one("c2::int_usize_a_min_b_9083", || { let r = format!("{:?}", { int_usize_a_min_b_9083(5, 2) }); r });
    t.one("c2::int_i16_a_clamp_2_3_9091", || { let r = format!("{:?}", { int_i16_a_clamp_2_3_9091(5, 2) }); r });
    t.one("c2::int_u64_a_checked_sub_b_9099", || { let r = format!("{:?}", { int_u64_a_checked_sub_b_9099(5, 2) }); r });
    t.one("c2::int_i32_a_checked_div_0_9107", || { let r = format!("{:?}", { int_i32_a_checked_div_0_9107(5, 2) }); r });
    t.one("c2::int_i8_a_checked_pow_9_9115", || { let r = format!("{:?}", { int_i8_a_checked_pow_9_9115(5, 2) }); r });
    t.one("c2::int_usize_a_saturating_sub_n_max_9123", || { let r = format!("{:?}", { int_usize_a_saturating_sub_n_max_9123(5, 2) }); r });
    t.one("c2::int_i16_a_wrapping_add_n_max_9131", || { let r = format!("{:?}", { int_i16_a_wrapping_add_n_max_9131(5, 2) }); r });
    t.one("c2::int_u64_a_wrapping_mul_n_max_9139", || { let r = format!("{:?}", { int_u64_a_wrapping_mul_n_max_9139(5, 2) }); r });
    t.one("c2::int_i32_a_wrapping_shl_3_9147", || { let r = format!("{:?}", { int_i32_a_wrapping_shl_3_9147(5, 2) }); r });
    t.one("c2::int_i8_a_overflowing_sub_b_9155", || { let r = format!("{:?}", { int_i8_a_overflowing_sub_b_9155(5, 2) }); r });
    t.one("c2::int_usize_a_rem_euclid_b_9163", || { let r = format!("{:?}", { int_usize_a_rem_euclid_b_9163(5, 2) }); r });
    t.one("c2::int_i16_a_count_ones_9171", || { let r = format!("{:?}", { int_i16_a_count_ones_9171(5, 2) }); r });
    t.one("c2::int_u64_a_leading_zeros_9179", || { let r = format!("{:?}", { int_u64_a_leading_zeros_9179(5, 2) }); r });
    t.one("c2::int_i32_a_rotate_left_3_9187", || { let r = format!("{:?}", { int_i32_a_rotate_left_3_9187(5, 2) }); r });
    t.one("c2::int_i8_a_swap_bytes_9195", || { let r = format!("{:?}", { int_i8_a_swap_bytes_9195(5, 2) }); r });
    t.one("c2::int_usize_a_isqrt_9203", || { let r = format!("{:?}", { int_usize_a_isqrt_9203(5, 2) }); r });
    t.one("c2::int_i16_a_to_be_bytes_len_9211", || { let r = format!("{:?}", { int_i16_a_to_be_bytes_len_9211(5, 2) }); r });
    t.one("c2::int_u64_n_from_be_bytes_a_to_be_byte_9219", || { let r = format!("{:?}", { int_u64_n_from_be_bytes_a_to_be_byte_9219(5, 2) }); r });
    t.one("c2::int_i32_a_cmp_b_9227", || { let r = format!("{:?}", { int_i32_a_cmp_b_9227(5, 2) }); r });
    t.one("c2::int_i8_a_b_9235", || { let r = format!("{:?}", { int_i8_a_b_9235(5, 2) }); r });
    t.one("c2::int_usize_a_b_9243", || { let r = format!("{:?}", { int_usize_a_b_9243(5, 2) }); r });
    t.one("c2::int_i16_n_min_9251", || { let r = format!("{:?}", { int_i16_n_min_9251(5, 2) }); r });
    t.one("c2::int_u64_a_as_f64_2_0_9259", || { let r = format!("{:?}", { int_u64_a_as_f64_2_0_9259(5, 2) }); r });
    t.one("c2::int_i32_a_as_i8_9267", || { let r = format!("{:?}", { int_i32_a_as_i8_9267(5, 2) }); r });
    t.one("c2::int_i8_a_as_usize_9275", || { let r = format!("{:?}", { int_i8_a_as_usize_9275(5, 2) }); r });
    t.one("c2::int_usize_a_as_i64_300_as_u8_9283", || { let r = format!("{:?}", { int_usize_a_as_i64_300_as_u8_9283(5, 2) }); r });
    t.one("c2::int_i16_u8_try_from_a_is_ok_9291", || { let r = format!("{:?}", { int_i16_u8_try_from_a_is_ok_9291(5, 2) }); r });
    t.one("c2::int_u64_n_try_from_5i64_unwrap_9299", || { let r = format!("{:?}", { int_u64_n_try_from_5i64_unwrap_9299(5, 2) }); r });
    t.one("c2::int_i32_let_n_result_u16___a_as_i64__9307", || { let r = format!("{:?}", { int_i32_let_n_result_u16___a_as_i64__9307(5, 2) }); r });
    t.one("c2::int_i8_u128_from_a_as_u64_2_9315", || { let r = format!("{:?}", { int_i8_u128_from_a_as_u64_2_9315(5, 2) }); r });
    t.one("c2::int_usize_0_a_map_x_x_x_collect_vec_9323", || { let r = format!("{:?}", { int_usize_0_a_map_x_x_x_collect_vec_9323(5, 2) }); r });
    t.one("c2::int_i16_1_a_rev_collect_vec_n_9331", || { let r = format!("{:?}", { int_i16_1_a_rev_collect_vec_n_9331(5, 2) }); r });
    t.one("c2::int_u64_0_a_contains_b_9339", || { let r = format!("{:?}", { int_u64_0_a_contains_b_9339(5, 2) }); r });
    t.one("c2::int_i32_0_a_filter_x_x_2_0_max_9347", || { let r = format!("{:?}", { int_i32_0_a_filter_x_x_2_0_max_9347(5, 2) }); r });
    t.one("c2::int_i8_0_b_flat_map_x_0_x_map_move__9355", || { let r = format!("{:?}", { int_i8_0_b_flat_map_x_0_x_map_move__9355(5, 2) }); r });
    t.one("c2::int_usize_0_take_3_collect_vec_n_9363", || { let r = format!("{:?}", { int_usize_0_take_3_collect_vec_n_9363(5, 2) }); r });
    t.one("c2::int_i16_let_mut_n_0_for_i_in_0_a_if__9371", || { let r = format!("{:?}", { int_i16_let_mut_n_0_for_i_in_0_a_if__9371(5, 2) }); r });
    t.one("c2::int_u64_let_mut_n_0_for_i_in_0_a_rev_9379", || { let r = format!("{:?}", { int_u64_let_mut_n_0_for_i_in_0_a_rev_9379(5, 2) }); r });
    t.one("c2::int_i32_let_mut_x_a_x_1_x_1_x_7_x_2__9387", || { let r = format!("{:?}", { int_i32_let_mut_x_a_x_1_x_1_x_7_x_2__9387(5, 2) }); r });
    t.one("c2::int_i8_o_loop_for_i_in_0_a_if_i_i_a_9395", || { let r = format!("{:?}", { int_i8_o_loop_for_i_in_0_a_if_i_i_a_9395(5, 2) }); r });
    t.one("c2::int_usize_if_a_b_a_else_if_a_b_0_else__9403", || { let r = format!("{:?}", { int_usize_if_a_b_a_else_if_a_b_0_else__9403(5, 2) }); r });
    t.one("c2::int_i16_a_b_iter_copied_max_9411", || { let r = format!("{:?}", { int_i16_a_b_iter_copied_max_9411(5, 2) }); r });
    t.one("c2::int_u64_1_2_3_4_5_6_7_a_as_usize_9419", || { let r = format!("{:?}", { int_u64_1_2_3_4_5_6_7_a_as_usize_9419(5, 2) }); r });
    t.one("c2::int_i32_format_a_04_a_5_a_5_a_5_a_9427", || { let r = format!("{:?}", { int_i32_format_a_04_a_5_a_5_a_5_a_9427(5, 2) }); r });
    t.one("c2::int_i8_format_width_1_2_a_5_b_width_9435", || { let r = format!("{:?}", { int_i8_format_width_1_2_a_5_b_width_9435(5, 2) }); r });
    t.one("c2::int_usize_some_a_map_or_0_x_x_b_9443", || { let r = format!("{:?}", { int_usize_some_a_map_or_0_x_x_b_9443(5, 2) }); r });
    t.one("c2::int_i16_let_f_x_n_x_b_f_a_9451", || { let r = format!("{:?}", { int_i16_let_f_x_n_x_b_f_a_9451(5, 2) }); r });
    t.one("c2::int_u64_std_num_nonzerou32_new_a_as__9459", || { let r = format!("{:?}", { int_u64_std_num_nonzerou32_new_a_as__9459(5, 2) }); r });
    t.one("c2::int_i32_std_iter_successors_some_a_x_9467", || { let r = format!("{:?}", { int_i32_std_iter_successors_some_a_x_9467(5, 2) }); r });
    t.one("c2::int_i8_let_mut_i_0_std_iter_from_fn_9475", || { let r = format!("{:?}", { int_i8_let_mut_i_0_std_iter_from_fn_9475(5, 2) }); r });
    t.one("c2::sint_i32_a_signum_9483", || { let r = format!("{:?}", { sint_i32_a_signum_9483(-7) }); r });
    t.one("c2::sint_i32_a_is_positive_9491", || { let r = format!("{:?}", { sint_i32_a_is_positive_9491(-7) }); r });
    t.one("c2::sint_i32_a_9499", || { let r = format!("{:?}", { sint_i32_a_9499(-7) }); r });
    t.one("c2::sint_i32_a_wrapping_abs_9507", || { let r = format!("{:?}", { sint_i32_a_wrapping_abs_9507(-7) }); r });
    t.one("c2::sint_i32_a_2_9515", || { let r = format!("{:?}", { sint_i32_a_2_9515(-7) }); r });
    t.one("c2::sint_i32_a_rem_euclid_3_9523", || { let r = format!("{:?}", { sint_i32_a_rem_euclid_3_9523(-7) }); r });
    t.one("c2::sint_i32_a_as_u8_9531", || { let r = format!("{:?}", { sint_i32_a_as_u8_9531(-7) }); r });
    t.one("c2::sint_i64_a_checked_abs_9540", || { let r = format!("{:?}", { sint_i64_a_checked_abs_9540(-7) }); r });
    t.one("c2::uint_u8_a_next_power_of_two_9548", || { let r = format!("{:?}", { uint_u8_a_next_power_of_two_9548(12) }); r });
    t.one("c2::uint_u8_a_div_ceil_3_9556", || { let r = format!("{:?}", { uint_u8_a_div_ceil_3_9556(12) }); r });
    t.one("c2::intm_i32_a_a_3_9565", || { let mut p0: i32 = 5; let r = format!("{:?}", { intm_i32_a_a_3_9565(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::intm_i32_for___in_0_3_a_1_9573", || { let mut p0: i32 = 5; let r = format!("{:?}", { intm_i32_for___in_0_3_a_1_9573(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::intm_u8_a_1_9582", || { let mut p0: u8 = 5; let r = format!("{:?}", { intm_u8_a_1_9582(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::intm_u64_std_mem_swap_a_mut_9_9590", || { let mut p0: u64 = 5; let r = format!("{:?}", { intm_u64_std_mem_swap_a_mut_9_9590(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::intm_usize_a_a_wrapping_add_250_as_n_9599", || { let mut p0: usize = 5; let r = format!("{:?}", { intm_usize_a_a_wrapping_add_250_as_n_9599(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::intm_i64_a_2_9607", || { let mut p0: i64 = 5; let r = format!("{:?}", { intm_i64_a_2_9607(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::intm_i64_a_1_9615", || { let mut p0: i64 = 5; let r = format!("{:?}", { intm_i64_a_1_9615(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::big_i128_a_7_9623", || { let r = format!("{:?}", { big_i128_a_7_9623(123456789012) }); r });
    t.one("c2::big_i128_a_as_u64_9631", || { let r = format!("{:?}", { big_i128_a_as_u64_9631(123456789012) }); r });
    t.one("c2::big_i128_a_3_as_u32_9639", || { let r = format!("{:?}", { big_i128_a_3_as_u32_9639(123456789012) }); r });
    t.one("c2::big_i128_vec_a_a_iter_sum_n_9647", || { let r = format!("{:?}", { big_i128_vec_a_a_iter_sum_n_9647(123456789012) }); r });
    t.one("c2::float_f32_a_b_9655", || { let r = format!("{:?}", { float_f32_a_b_9655(2.75, 0.5) }); r });
    t.one("c2::float_f32_a_9663", || { let r = format!("{:?}", { float_f32_a_9663(2.75, 0.5) }); r });
    t.one("c2::float_f32_a_powi_3_9671", || { let r = format!("{:?}", { float_f32_a_powi_3_9671(2.75, 0.5) }); r });
    t.one("c2::float_f32_a_log10_9679", || { let r = format!("{:?}", { float_f32_a_log10_9679(2.75, 0.5) }); r });
    t.one("c2::float_f32_a_cos_9687", || { let r = format!("{:?}", { float_f32_a_cos_9687(2.75, 0.5) }); r });
    t.one("c2::float_f32_a_tanh_9695", || { let r = format!("{:?}", { float_f32_a_tanh_9695(2.75, 0.5) }); r });
}
