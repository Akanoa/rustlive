#![allow(warnings)]
use crate::kinds::*;
pub fn vec_string_a_len_3(a: &Vec<String>) -> usize { a.len() }
pub fn vec_kind_a_is_empty_in_11(h: &Holder<Vec<Kind>>) -> bool { h.x.is_empty() }
pub fn vec_opt_a_first_in_19<'a>(h: &'a Holder<Vec<Option<String>>>) -> Option<&'a Option<String>> { h.x.first() }
pub fn vec_text_a_get_1_in_27<'a>(h: &'a Holder<Vec<&'static str>>) -> Option<&'a &'static str> { h.x.get(1) }
pub fn vec_tup_a_get_9_is_none_here_35(_n: i32) -> (bool, Vec<(i32, String)>) { #[allow(unused_mut)] let mut a: Vec<(i32, String)> = vec![(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]; let r = { a.get(9).is_none() }; (r, a) }
pub fn vec_i32_a_get_1_3_map_x_x_len_in_43(h: &Holder<Vec<i32>>) -> Option<usize> { h.x.get(1..3).map(|x| x.len()) }
pub fn vec_f64_a_1_3_in_51<'a>(h: &'a Holder<Vec<f64>>) -> &'a [f64] { &h.x[1..3] }
pub fn vec_i32_a_1_59<'a>(a: &'a Vec<i32>) -> &'a [i32] { &a[1..] }
pub fn vec_f64_a_1_67<'a>(a: &'a Vec<f64>) -> &'a [f64] { &a[..=1] }
pub fn vec_i32_a_split_first_map_x_r_x_r_le_75<'a>(a: &'a Vec<i32>) -> Option<(&'a i32, usize)> { a.split_first().map(|(x, r)| (x, r.len())) }
pub fn vec_kind_a_split_last_map_x_r_r_len_x_in_83<'a>(h: &'a Holder<Vec<Kind>>) -> Option<(usize, &'a Kind)> { h.x.split_last().map(|(x, r)| (r.len(), x)) }
pub fn vec_boxed_a_iter_count_91(a: &Vec<Box<Own>>) -> usize { a.iter().count() }
pub fn vec_own_a_iter_position_x_p_in_99(h: &Holder<Vec<Own>>) -> Option<usize> { h.x.iter().position(|x| x.n > 1) }
pub fn vec_pair_a_iter_rposition_x_p_107(a: &Vec<Pair>) -> Option<usize> { a.iter().rposition(|x| x.0 > 1) }
pub fn vec_boxed_a_iter_any_x_p_here_115(_n: i32) -> (bool, Vec<Box<Own>>) { #[allow(unused_mut)] let mut a: Vec<Box<Own>> = vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]; let r = { a.iter().any(|x| x.n > 1) }; (r, a) }
pub fn vec_own_a_iter_all_x_p_in_123(h: &Holder<Vec<Own>>) -> bool { h.x.iter().all(|x| x.n > 1) }
pub fn vec_tup_a_iter_filter_x_let_x_x_p_co_131(a: &Vec<(i32, String)>) -> usize { a.iter().filter(|x| {let x = *x; x.0 > 1}).count() }
pub fn vec_i32_a_iter_map_x_k_collect_vec_in_139(h: &Holder<Vec<i32>>) -> Vec<i64> { h.x.iter().map(|x| *x as i64).collect::<Vec<_>>() }
pub fn vec_kind_a_iter_map_x_k_sum_i64_147(a: &Vec<Kind>) -> i64 { a.iter().map(|x| x.size()).sum::<i64>() }
pub fn vec_tup_a_iter_map_x_k_max_here_155(_n: i32) -> (Option<i64>, Vec<(i32, String)>) { #[allow(unused_mut)] let mut a: Vec<(i32, String)> = vec![(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]; let r = { a.iter().map(|x| x.0 as i64).max() }; (r, a) }
pub fn vec_i32_a_iter_map_x_k_min_in_163(h: &Holder<Vec<i32>>) -> Option<i64> { h.x.iter().map(|x| *x as i64).min() }
pub fn vec_kind_a_iter_rev_map_x_k_collect_v_171(a: &Vec<Kind>) -> Vec<i64> { a.iter().rev().map(|x| x.size()).collect::<Vec<i64>>() }
pub fn vec_tup_a_iter_enumerate_map_i_x_i_a_here_179(_n: i32) -> (Vec<i64>, Vec<(i32, String)>) { #[allow(unused_mut)] let mut a: Vec<(i32, String)> = vec![(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]; let r = { a.iter().enumerate().map(|(i, x)| i as i64 * (x.0 as i64)).collect::<Vec<_>>() }; (r, a) }
pub fn vec_string_a_iter_skip_1_step_by_2_map__187(a: &Vec<String>) -> Vec<i64> { a.iter().skip(1).step_by(2).map(|x| x.len() as i64).collect::<Vec<_>>() }
pub fn vec_f64_a_iter_take_2_collect_vec_195<'a>(a: &'a Vec<f64>) -> Vec<&'a f64> { a.iter().take(2).collect::<Vec<_>>() }
pub fn vec_opt_a_iter_take_while_x_let_x_x__in_203(h: &Holder<Vec<Option<String>>>) -> usize { h.x.iter().take_while(|x| {let x = *x; x.is_some()}).count() }
pub fn vec_own_a_iter_map_while_x_if_p_some_211(a: &Vec<Own>) -> Vec<i64> { a.iter().map_while(|x| if x.n > 1 { Some(x.n) } else { None }).collect::<Vec<_>>() }
pub fn vec_f64_a_iter_filter_map_x_if_p_som_here_219(_n: i32) -> (Vec<i64>, Vec<f64>) { #[allow(unused_mut)] let mut a: Vec<f64> = vec![3.5, 1.0, 2.25, 1.0]; let r = { a.iter().filter_map(|x| if *x > 1.0 { Some(*x as i64) } else { None }).collect::<Vec<_>>() }; (r, a) }
pub fn vec_boxed_a_iter_flat_map_x_vec_k_2_co_227(a: &Vec<Box<Own>>) -> Vec<i64> { a.iter().flat_map(|x| vec![x.n; 2]).collect::<Vec<_>>() }
pub fn vec_own_a_iter_zip_a_iter_skip_1_map_in_235(h: &Holder<Vec<Own>>) -> Vec<i64> { h.x.iter().zip(h.x.iter().skip(1)).map(|(x, y)| (x.n) - { let x = y; x.n }).collect::<Vec<_>>() }
pub fn vec_pair_a_iter_chain_a_iter_count_243(a: &Vec<Pair>) -> usize { a.iter().chain(a.iter()).count() }
pub fn vec_boxed_a_iter_fold_0i64_n_x_n_3_k_here_251(_n: i32) -> (i64, Vec<Box<Own>>) { #[allow(unused_mut)] let mut a: Vec<Box<Own>> = vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]; let r = { a.iter().fold(0i64, |n, x| n * 3 + x.n) }; (r, a) }
pub fn vec_own_a_iter_try_fold_0i64_n_x_if__in_259(h: &Holder<Vec<Own>>) -> Option<i64> { h.x.iter().try_fold(0i64, |n, x| if x.n > 1 { Some(n + x.n) } else { None }) }
pub fn vec_pair_a_iter_partition_vec_t___x_l_267<'a>(a: &'a Vec<Pair>) -> (Vec<&'a Pair>, Vec<&'a Pair>) { a.iter().partition::<Vec<&Pair>, _>(|x| {let x = *x; x.0 > 1}) }
pub fn vec_string_a_iter_min_by_key_x_let_x_x__275<'a>(a: &'a Vec<String>) -> Option<&'a String> { a.iter().min_by_key(|x| {let x = *x; x.len() as i64}) }
pub fn vec_pair_a_iter_last_283<'a>(a: &'a Vec<Pair>) -> Option<&'a Pair> { a.iter().last() }
pub fn vec_i32_a_iter_nth_2_in_291<'a>(h: &'a Holder<Vec<i32>>) -> Option<&'a i32> { h.x.iter().nth(2) }
pub fn vec_f64_a_iter_next_back_in_299<'a>(h: &'a Holder<Vec<f64>>) -> Option<&'a f64> { h.x.iter().next_back() }
pub fn vec_boxed_a_iter_inspect___count_here_307(_n: i32) -> (usize, Vec<Box<Own>>) { #[allow(unused_mut)] let mut a: Vec<Box<Own>> = vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]; let r = { a.iter().inspect(|_| ()).count() }; (r, a) }
pub fn vec_own_a_iter_peekable_peek_map_x_l_in_315(h: &Holder<Vec<Own>>) -> Option<i64> { h.x.iter().peekable().peek().map(|x| {let x = *x; x.n}) }
pub fn vec_pair_a_windows_2_map_w_let_x_w_1__323(a: &Vec<Pair>) -> Vec<i64> { a.windows(2).map(|w| {let x = &w[1]; x.0 as i64}).collect::<Vec<_>>() }
pub fn vec_boxed_a_chunks_3_map_c_c_len_colle_here_331(_n: i32) -> (Vec<usize>, Vec<Box<Own>>) { #[allow(unused_mut)] let mut a: Vec<Box<Own>> = vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]; let r = { a.chunks(3).map(|c| c.len()).collect::<Vec<_>>() }; (r, a) }
pub fn vec_text_a_chunks_exact_2_map_c_let_x_339(a: &Vec<&'static str>) -> Vec<i64> { a.chunks_exact(2).map(|c| {let x = &c[0]; x.len() as i64}).collect::<Vec<_>>() }
pub fn vec_pair_a_rchunks_3_map_c_c_len_coll_in_347(h: &Holder<Vec<Pair>>) -> Vec<usize> { h.x.rchunks(3).map(|c| c.len()).collect::<Vec<_>>() }
pub fn vec_i32_a_split_x_p_map_c_c_len_coll_355(a: &Vec<i32>) -> Vec<usize> { a.split(|x| *x > 1).map(|c| c.len()).collect::<Vec<_>>() }
pub fn vec_text_a_binary_search_by_x_k_cmp_2_here_363(_n: i32) -> (bool, Vec<&'static str>) { #[allow(unused_mut)] let mut a: Vec<&'static str> = vec!["cc", "a", "bé", "a"]; let r = { a.binary_search_by(|x| (x.len() as i64).cmp(&2)).is_ok() }; (r, a) }
pub fn vec_pair_a_binary_search_by_key_2_x_k_in_371(h: &Holder<Vec<Pair>>) -> bool { h.x.binary_search_by_key(&2, |x| x.0 as i64).is_ok() }
pub fn vec_i32_a_is_sorted_by_key_x_k_379(a: &Vec<i32>) -> bool { a.is_sorted_by_key(|x| *x as i64) }
pub fn vec_i32_a_to_vec_here_387(_n: i32) -> (Vec<i32>, Vec<i32>) { #[allow(unused_mut)] let mut a: Vec<i32> = vec![3, 1, 2, 1]; let r = { a.to_vec() }; (r, a) }
pub fn vec_f64_a_first_cloned_395(a: &Vec<f64>) -> Option<f64> { a.first().cloned() }
pub fn vec_string_a_last_cloned_unwrap_in_403(h: &Holder<Vec<String>>) -> String { h.x.last().cloned().unwrap() }
pub fn vec_kind_a_2_clone_here_411(_n: i32) -> (Kind, Vec<Kind>) { #[allow(unused_mut)] let mut a: Vec<Kind> = vec![Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]; let r = { a[2].clone() }; (r, a) }
pub fn vec_opt_a_iter_cloned_collect_vec_in_419(h: &Holder<Vec<Option<String>>>) -> Vec<Option<String>> { h.x.iter().cloned().collect::<Vec<_>>() }
pub fn vec_arr_a_1_to_vec_427(a: &Vec<[u8; 2]>) -> Vec<[u8; 2]> { a[1..].to_vec() }
pub fn vec_u8_a_iter_max_by_key_x_let_x_x__here_435(_n: i32) -> (Option<u8>, Vec<u8>) { #[allow(unused_mut)] let mut a: Vec<u8> = vec![3, 1, 2, 1]; let r = { a.iter().max_by_key(|x| {let x = *x; *x as i64}).cloned() }; (r, a) }
pub fn vec_u8_a_0_443(a: &Vec<u8>) -> u8 { a[0] }
pub fn vec_f64_a_iter_copied_collect_vec_in_451(h: &Holder<Vec<f64>>) -> Vec<f64> { h.x.iter().copied().collect::<Vec<_>>() }
pub fn vec_pair_a_first_copied_459(a: &Vec<Pair>) -> Option<Pair> { a.first().copied() }
pub fn vec_i32_a_iter_copied_last_unwrap_here_467(_n: i32) -> (i32, Vec<i32>) { #[allow(unused_mut)] let mut a: Vec<i32> = vec![3, 1, 2, 1]; let r = { a.iter().copied().last().unwrap() }; (r, a) }
pub fn vec_usize_a_contains_2_in_475(h: &Holder<Vec<usize>>) -> bool { h.x.contains(&2) }
pub fn vec_char_a_ends_with_0_1_483(a: &Vec<char>) -> bool { a.ends_with(&['c', 'a']) }
pub fn vec_own_a_iter_position_x_x_2_here_491(_n: i32) -> (Option<usize>, Vec<Own>) { #[allow(unused_mut)] let mut a: Vec<Own> = vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]; let r = { a.iter().position(|x| *x == Own::new(2, "b")) }; (r, a) }
pub fn vec_tup_a_iter_filter_x_x_1_count_in_500(h: &Holder<Vec<(i32, String)>>) -> usize { h.x.iter().filter(|x| **x != (1, "a".to_string())).count() }
pub fn vec_rc_a_1_a_3_508(a: &Vec<Rc<Own>>) -> bool { a[1] == a[3] }
pub fn vec_i32_a_2_a_2_here_516(_n: i32) -> (bool, Vec<i32>) { #[allow(unused_mut)] let mut a: Vec<i32> = vec![3, 1, 2, 1]; let r = { a[..2] == a[2..] }; (r, a) }
pub fn vec_u64_a_iter_eq_a_iter_in_524(h: &Holder<Vec<u64>>) -> bool { h.x.iter().eq(h.x.iter()) }
pub fn vec_bool_a_iter_min_in_532<'a>(h: &'a Holder<Vec<bool>>) -> Option<&'a bool> { h.x.iter().min() }
pub fn vec_own_a_iter_is_sorted_here_540(_n: i32) -> (bool, Vec<Own>) { #[allow(unused_mut)] let mut a: Vec<Own> = vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]; let r = { a.iter().is_sorted() }; (r, a) }
pub fn vec_odd_a_0_a_1_in_548(h: &Holder<Vec<Odd>>) -> bool { h.x[0] < h.x[1] }
pub fn vec_boxed_a_iter_max_by_x_y_x_cmp_y_556<'a>(a: &'a Vec<Box<Own>>) -> Option<&'a Box<Own>> { a.iter().max_by(|x, y| x.cmp(y)) }
pub fn vec_i32_a_iter_cmp_a_iter_rev_in_564(h: &Holder<Vec<i32>>) -> Ordering { h.x.iter().cmp(h.x.iter().rev()) }
pub fn vec_bool_a_iter_map_x_reverse_x_max_m_in_572<'a>(h: &'a Holder<Vec<bool>>) -> Option<&'a bool> { h.x.iter().map(|x| Reverse(x)).max().map(|x| x.0) }
pub fn vec_i32_a_iter_max_by_x_y_x_partial__580<'a>(a: &'a Vec<i32>) -> Option<&'a i32> { a.iter().max_by(|x, y| x.partial_cmp(y).unwrap()) }
pub fn vec_f64_a_0_partial_cmp_a_1_in_588(h: &Holder<Vec<f64>>) -> Option<Ordering> { h.x[0].partial_cmp(&h.x[1]) }
pub fn vec_text_a_0_a_2_596(a: &Vec<&'static str>) -> bool { a[0] >= a[2] }
pub fn vec_usize_a_iter_collect_hashset___len_here_604(_n: i32) -> (usize, Vec<usize>) { #[allow(unused_mut)] let mut a: Vec<usize> = vec![3, 1, 2, 1]; let r = { a.iter().collect::<HashSet<_>>().len() }; (r, a) }
pub fn vec_char_a_iter_fold_hashmap_new_mut__in_612(h: &Holder<Vec<char>>) -> usize { h.x.iter().fold(HashMap::new(), |mut m: HashMap<&char, i32>, x| { *m.entry(x).or_insert(0) += 1; m }).len() }
pub fn vec_f64_a_iter_copied_sum_t_620(a: &Vec<f64>) -> f64 { a.iter().copied().sum::<f64>() }
pub fn vec_usize_a_iter_product_t_here_628(_n: i32) -> (usize, Vec<usize>) { #[allow(unused_mut)] let mut a: Vec<usize> = vec![3, 1, 2, 1]; let r = { a.iter().product::<usize>() }; (r, a) }
pub fn vec_u8_a_iter_map_x_x_to_string_col_636(a: &Vec<u8>) -> String { a.iter().map(|x| x.to_string()).collect::<Vec<_>>().join("-") }
pub fn vec_f64_a_iter_map_x_format_x_4_coll_in_644(h: &Holder<Vec<f64>>) -> String { h.x.iter().map(|x| format!("{x:>4}")).collect::<String>() }
pub fn vec_text_a_concat_652(a: &Vec<&'static str>) -> String { a.concat() }
pub fn vec_f64_format_a_660(a: &Vec<f64>) -> String { format!("{:?}", a) }
pub fn vec_opt_format_a_iter_map_x_k_collec_here_668(_n: i32) -> (String, Vec<Option<String>>) { #[allow(unused_mut)] let mut a: Vec<Option<String>> = vec![Some("c".to_string()), None, Some("b".to_string()), None]; let r = { format!("{:?}", a.iter().map(|x| x.iter().count() as i64).collect::<Vec<_>>()) }; (r, a) }
pub fn vec_string_let_mut_n_0_for_x_in_a_iter__in_676(h: &Holder<Vec<String>>) -> i64 { { let mut n = 0; for x in h.x.iter() { n = n * 2 + x.len() as i64; } n } }
pub fn vec_f64_let_mut_i_0_let_mut_n_0_whil_684(a: &Vec<f64>) -> i64 { { let mut i = 0; let mut n = 0; while i < a.len() { let x = &a[i]; n += *x as i64; i += 1; } n } }
pub fn vec_opt_match_a_x___k_1___2_here_692(_n: i32) -> (i64, Vec<Option<String>>) { #[allow(unused_mut)] let mut a: Vec<Option<String>> = vec![Some("c".to_string()), None, Some("b".to_string()), None]; let r = { match &a[..] { [x, .., _] => x.iter().count() as i64, [] => -1, _ => -2 } }; (r, a) }
pub fn vec_own_if_let_x_y_rest_a_k_rest_len_700(a: &Vec<Own>) -> i64 { if let [x, y, rest @ ..] = &a[..] { (x.n) + rest.len() as i64 } else { 0 } }
pub fn array_f64_a_len_in_708(h: &Holder<[f64; 4]>) -> usize { h.x.len() }
pub fn array_i32_a_get_1_3_map_x_x_len_here_716(_n: i32) -> (Option<usize>, [i32; 4]) { #[allow(unused_mut)] let mut a: [i32; 4] = [3, 1, 2, 1]; let r = { a.get(1..3).map(|x| x.len()) }; (r, a) }
pub fn array_f64_a_1_in_724<'a>(h: &'a Holder<[f64; 4]>) -> &'a [f64] { &h.x[1..] }
pub fn array_i32_a_iter_count_here_732(_n: i32) -> (usize, [i32; 4]) { #[allow(unused_mut)] let mut a: [i32; 4] = [3, 1, 2, 1]; let r = { a.iter().count() }; (r, a) }
pub fn array_kind_a_iter_all_x_p_here_740(_n: i32) -> (bool, [Kind; 4]) { #[allow(unused_mut)] let mut a: [Kind; 4] = [Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]; let r = { a.iter().all(|x| !matches!(x, Kind::One)) }; (r, a) }
pub fn array_opt_a_iter_map_x_k_sum_i64_here_748(_n: i32) -> (i64, [Option<String>; 4]) { #[allow(unused_mut)] let mut a: [Option<String>; 4] = [Some("c".to_string()), None, Some("b".to_string()), None]; let r = { a.iter().map(|x| x.iter().count() as i64).sum::<i64>() }; (r, a) }
pub fn array_own_a_iter_rev_map_x_k_collect_v_here_756(_n: i32) -> (Vec<i64>, [Own; 4]) { #[allow(unused_mut)] let mut a: [Own; 4] = [Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]; let r = { a.iter().rev().map(|x| x.n).collect::<Vec<i64>>() }; (r, a) }
pub fn array_pair_a_iter_take_while_x_let_x_x__here_764(_n: i32) -> (usize, [Pair; 4]) { #[allow(unused_mut)] let mut a: [Pair; 4] = [Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]; let r = { a.iter().take_while(|x| {let x = *x; x.0 > 1}).count() }; (r, a) }
pub fn array_i32_a_iter_flat_map_x_vec_k_2_co_here_772(_n: i32) -> (Vec<i64>, [i32; 4]) { #[allow(unused_mut)] let mut a: [i32; 4] = [3, 1, 2, 1]; let r = { a.iter().flat_map(|x| vec![*x as i64; 2]).collect::<Vec<_>>() }; (r, a) }
pub fn array_kind_a_iter_try_fold_0i64_n_x_if__here_780(_n: i32) -> (Option<i64>, [Kind; 4]) { #[allow(unused_mut)] let mut a: [Kind; 4] = [Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]; let r = { a.iter().try_fold(0i64, |n, x| if !matches!(x, Kind::One) { Some(n + x.size()) } else { None }) }; (r, a) }
pub fn array_boxed_a_iter_max_by_key_x_let_x_x__in_788<'a>(h: &'a Holder<[Box<Own>; 4]>) -> Option<&'a Box<Own>> { h.x.iter().max_by_key(|x| {let x = *x; x.n}) }
pub fn array_kind_a_iter_peekable_peek_map_x_l_here_796(_n: i32) -> (Option<i64>, [Kind; 4]) { #[allow(unused_mut)] let mut a: [Kind; 4] = [Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]; let r = { a.iter().peekable().peek().map(|x| {let x = *x; x.size()}) }; (r, a) }
pub fn array_opt_a_chunks_exact_2_map_c_let_x_here_804(_n: i32) -> (Vec<i64>, [Option<String>; 4]) { #[allow(unused_mut)] let mut a: [Option<String>; 4] = [Some("c".to_string()), None, Some("b".to_string()), None]; let r = { a.chunks_exact(2).map(|c| {let x = &c[0]; x.iter().count() as i64}).collect::<Vec<_>>() }; (r, a) }
pub fn array_own_a_binary_search_by_key_2_x_k_here_812(_n: i32) -> (bool, [Own; 4]) { #[allow(unused_mut)] let mut a: [Own; 4] = [Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]; let r = { a.binary_search_by_key(&2, |x| x.n).is_ok() }; (r, a) }
pub fn array_f64_a_first_cloned_here_820(_n: i32) -> (Option<f64>, [f64; 4]) { #[allow(unused_mut)] let mut a: [f64; 4] = [3.5, 1.0, 2.25, 1.0]; let r = { a.first().cloned() }; (r, a) }
pub fn array_own_a_iter_cloned_rev_collect_ve_828(a: &[Own; 4]) -> VecDeque<Own> { a.iter().cloned().rev().collect::<VecDeque<_>>() }
pub fn array_usize_a_iter_copied_collect_vec_836(a: &[usize; 4]) -> Vec<usize> { a.iter().copied().collect::<Vec<_>>() }
pub fn array_bool_a_starts_with_0_844(a: &[bool; 4]) -> bool { a.starts_with(&[true]) }
pub fn array_own_a_1_a_3_852(a: &[Own; 4]) -> bool { a[1] == a[3] }
pub fn array_pair_a_iter_min_in_860<'a>(h: &'a Holder<[Pair; 4]>) -> Option<&'a Pair> { h.x.iter().min() }
pub fn array_list_a_iter_map_x_reverse_x_max_m_868<'a>(a: &'a [Vec<i32>; 4]) -> Option<&'a Vec<i32>> { a.iter().map(|x| Reverse(x)).max().map(|x| x.0) }
pub fn array_odd_a_0_a_2_876(a: &[Odd; 4]) -> bool { a[0] >= a[2] }
pub fn array_usize_a_iter_copied_sum_t_884(a: &[usize; 4]) -> usize { a.iter().copied().sum::<usize>() }
pub fn array_text_a_join_892(a: &[&'static str; 4]) -> String { a.join("/") }
pub fn array_boxed_let_mut_n_0_for_x_in_a_iter__900(a: &[Box<Own>; 4]) -> i64 { { let mut n = 0; for x in a.iter() { n = n * 2 + x.n; } n } }
pub fn array_text_if_let_x_y_rest_a_k_rest_len_908(a: &[&'static str; 4]) -> i64 { if let [x, y, rest @ ..] = &a[..] { (x.len() as i64) + rest.len() as i64 } else { 0 } }
pub fn slice_i32_a_last_916<'a>(a: &'a [i32]) -> Option<&'a i32> { a.last() }
pub fn slice_opt_a_1_924<'a>(a: &'a [Option<String>]) -> &'a Option<String> { &a[1] }
pub fn slice_pair_a_1_932<'a>(a: &'a [Pair]) -> &'a [Pair] { &a[..=1] }
pub fn slice_kind_a_split_at_1_1_940<'a>(a: &'a [Kind]) -> &'a [Kind] { a.split_at(1).1 }
pub fn slice_own_a_iter_any_x_p_948(a: &[Own]) -> bool { a.iter().any(|x| x.n > 1) }
pub fn slice_i32_a_iter_map_x_k_collect_vec_956(a: &[i32]) -> Vec<i64> { a.iter().map(|x| *x as i64).collect::<Vec<_>>() }
pub fn slice_opt_a_iter_map_x_k_product_i64_964(a: &[Option<String>]) -> i64 { a.iter().map(|x| x.iter().count() as i64).product::<i64>() }
pub fn slice_pair_a_iter_take_2_collect_vec_972<'a>(a: &'a [Pair]) -> Vec<&'a Pair> { a.iter().take(2).collect::<Vec<_>>() }
pub fn slice_kind_a_iter_filter_map_x_if_p_som_980(a: &[Kind]) -> Vec<i64> { a.iter().filter_map(|x| if !matches!(x, Kind::One) { Some(x.size()) } else { None }).collect::<Vec<_>>() }
pub fn slice_own_a_iter_fold_0i64_n_x_n_3_k_988(a: &[Own]) -> i64 { a.iter().fold(0i64, |n, x| n * 3 + x.n) }
pub fn slice_i32_a_iter_min_by_key_x_let_x_x__996<'a>(a: &'a [i32]) -> Option<&'a i32> { a.iter().min_by_key(|x| {let x = *x; *x as i64}) }
pub fn slice_opt_a_iter_next_1004<'a>(a: &'a [Option<String>]) -> Option<&'a Option<String>> { a.iter().next() }
pub fn slice_pair_a_iter_cycle_take_6_map_x_k__1012(a: &[Pair]) -> Vec<i64> { a.iter().cycle().take(6).map(|x| x.0 as i64).collect::<Vec<_>>() }
pub fn slice_kind_a_rchunks_3_map_c_c_len_coll_1020(a: &[Kind]) -> Vec<usize> { a.rchunks(3).map(|c| c.len()).collect::<Vec<_>>() }
pub fn slice_own_a_partition_point_x_p_1028(a: &[Own]) -> usize { a.partition_point(|x| x.n > 1) }
pub fn slice_boxed_a_last_cloned_unwrap_1036(a: &[Box<Own>]) -> Box<Own> { a.last().cloned().unwrap() }
pub fn slice_f64_a_1_to_vec_1044(a: &[f64]) -> Vec<f64> { a[1..].to_vec() }
pub fn slice_arr_a_first_copied_1052(a: &[[u8; 2]]) -> Option<[u8; 2]> { a.first().copied() }
pub fn slice_boxed_a_ends_with_0_1_1060(a: &[Box<Own>]) -> bool { a.ends_with(&[Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a"))]) }
pub fn slice_f64_a_2_a_2_1068(a: &[f64]) -> bool { a[..2] == a[2..] }
pub fn slice_u8_a_iter_is_sorted_1076(a: &[u8]) -> bool { a.iter().is_sorted() }
pub fn slice_pair_a_iter_cmp_a_iter_rev_1084(a: &[Pair]) -> Ordering { a.iter().cmp(a.iter().rev()) }
pub fn slice_list_a_0_partial_cmp_a_1_1092(a: &[Vec<i32>]) -> Option<Ordering> { a[0].partial_cmp(&a[1]) }
pub fn slice_f64_a_iter_sum_t_1100(a: &[f64]) -> f64 { a.iter().sum::<f64>() }
pub fn slice_boxed_a_iter_map_x_format_x_4_coll_1108(a: &[Box<Own>]) -> String { a.iter().map(|x| format!("{x:>4}")).collect::<String>() }
pub fn slice_opt_format_a_iter_map_x_k_collec_1116(a: &[Option<String>]) -> String { format!("{:?}", a.iter().map(|x| x.iter().count() as i64).collect::<Vec<_>>()) }
pub fn slice_pair_match_a_x___k_1___2_1124(a: &[Pair]) -> i64 { match &a[..] { [x, .., _] => x.0 as i64, [] => -1, _ => -2 } }
pub fn vec_own_a_reverse_1132(a: &mut Vec<Own>) { a.reverse(); }
pub fn vec_f64_a_swap_0_2_here_1140(_n: i32) -> ((), Vec<f64>) { #[allow(unused_mut)] let mut a: Vec<f64> = vec![3.5, 1.0, 2.25, 1.0]; let r = { a.swap(0, 2); }; (r, a) }
pub fn vec_opt_a_rotate_left_1_in_1148(h: &mut Holder<Vec<Option<String>>>) { h.x.rotate_left(1); }
pub fn vec_own_a_1_0_1156(a: &mut Vec<Own>) { a[1] = Own::new(3, "c"); }
pub fn vec_f64_a_0_2_reverse_here_1164(_n: i32) -> ((), Vec<f64>) { #[allow(unused_mut)] let mut a: Vec<f64> = vec![3.5, 1.0, 2.25, 1.0]; let r = { a[0..2].reverse(); }; (r, a) }
pub fn vec_boxed_a_first_mut_map_x_x_2_is_som_1172(a: &mut Vec<Box<Own>>) -> bool { a.first_mut().map(|x| *x = Box::new(Own::new(2, "b"))).is_some() }
pub fn vec_own_if_let_some_x_a_last_mut_x_0_in_1180(h: &mut Holder<Vec<Own>>) { if let Some(x) = h.x.last_mut() { *x = Own::new(3, "c"); } }
pub fn vec_pair_if_let_some_x_a_get_mut_1_x__1188(a: &mut Vec<Pair>) { if let Some(x) = a.get_mut(1) { *x = Pair(3, 1); } }
pub fn vec_boxed_for_x_in_a_iter_mut_x_1_here_1196(_n: i32) -> ((), Vec<Box<Own>>) { #[allow(unused_mut)] let mut a: Vec<Box<Own>> = vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]; let r = { for x in a.iter_mut() { *x = Box::new(Own::new(1, "a")); } }; (r, a) }
pub fn vec_own_for_i_x_in_a_iter_mut_enumer_in_1204(h: &mut Holder<Vec<Own>>) { for (i, x) in h.x.iter_mut().enumerate() { if i % 2 == 0 { *x = Own::new(2, "b"); } } }
pub fn vec_pair_a_iter_mut_filter_x_let_x_x__1212(a: &mut Vec<Pair>) -> usize { a.iter_mut().filter(|x| {let x = &**x; x.0 > 1}).count() }
pub fn vec_boxed_a_sort_by_x_y_k_cmp_let_x_y__here_1220(_n: i32) -> ((), Vec<Box<Own>>) { #[allow(unused_mut)] let mut a: Vec<Box<Own>> = vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]; let r = { a.sort_by(|x, y| (x.n).cmp(&{ let x = y; x.n })); }; (r, a) }
pub fn vec_text_a_sort_by_key_x_k_1228(a: &mut Vec<&'static str>) { a.sort_by_key(|x| x.len() as i64); }
pub fn vec_pair_a_sort_by_key_x_reverse_k_in_1236(h: &mut Holder<Vec<Pair>>) { h.x.sort_by_key(|x| Reverse(x.0 as i64)); }
pub fn vec_i32_a_sort_by_cached_key_x_k_1244(a: &mut Vec<i32>) { a.sort_by_cached_key(|x| *x as i64); }
pub fn vec_text_a_sort_unstable_by_key_x_k_here_1252(_n: i32) -> ((), Vec<&'static str>) { #[allow(unused_mut)] let mut a: Vec<&'static str> = vec!["cc", "a", "bé", "a"]; let r = { a.sort_unstable_by_key(|x| x.len() as i64); }; (r, a) }
pub fn vec_pair_a_sort_unstable_by_x_y_let_n_in_1260(h: &mut Holder<Vec<Pair>>) { h.x.sort_unstable_by(|x, y| { let n = x.0 as i64; let x = y; n.cmp(&(x.0 as i64)) }); }
pub fn vec_i32_std_mem_replace_mut_a_0_1_1268(a: &mut Vec<i32>) -> i32 { std::mem::replace(&mut a[0], 1) }
pub fn vec_text_a_chunks_mut_2_for_each_c_c__here_1276(_n: i32) -> ((), Vec<&'static str>) { #[allow(unused_mut)] let mut a: Vec<&'static str> = vec!["cc", "a", "bé", "a"]; let r = { a.chunks_mut(2).for_each(|c| c.reverse()); }; (r, a) }
pub fn vec_tup_a_split_first_mut_map_x_r_x__1284(a: &mut Vec<(i32, String)>) -> Option<usize> { a.split_first_mut().map(|(x, r)| { *x = (2, "b".to_string()); r.len() }) }
pub fn vec_rc_a_sort_in_1292(h: &mut Holder<Vec<Rc<Own>>>) { h.x.sort(); }
pub fn vec_u8_a_sort_unstable_1300(a: &mut Vec<u8>) { a.sort_unstable(); }
pub fn vec_bool_a_sort_by_x_y_y_cmp_x_here_1308(_n: i32) -> ((), Vec<bool>) { #[allow(unused_mut)] let mut a: Vec<bool> = vec![true, false, true, false]; let r = { a.sort_by(|x, y| y.cmp(x)); }; (r, a) }
pub fn vec_text_a_sort_a_binary_search_2_in_1316(h: &mut Holder<Vec<&'static str>>) -> Result<usize, usize> { { h.x.sort(); h.x.binary_search(&"bé") } }
pub fn vec_text_a_fill_2_1324(a: &mut Vec<&'static str>) { a.fill("bé"); }
pub fn vec_kind_a_clone_from_slice_1_1_0_0_here_1332(_n: i32) -> ((), Vec<Kind>) { #[allow(unused_mut)] let mut a: Vec<Kind> = vec![Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]; let r = { a.clone_from_slice(&[Kind::One, Kind::One, Kind::Two(3), Kind::Two(3)]); }; (r, a) }
pub fn vec_u64_a_copy_from_slice_1_1_0_0_1340(a: &mut Vec<u64>) { a.copy_from_slice(&[18446744073709551615, 18446744073709551615, 3, 3]); }
pub fn vec_char_a_copy_within_0_2_2_in_1348(h: &mut Holder<Vec<char>>) { h.x.copy_within(0..2, 2); }
pub fn vec_usize_std_mem_take_mut_a_0_1356(a: &mut Vec<usize>) -> usize { std::mem::take(&mut a[0]) }
pub fn vec_f64_a_0_0_here_1364(_n: i32) -> ((), Vec<f64>) { #[allow(unused_mut)] let mut a: Vec<f64> = vec![3.5, 1.0, 2.25, 1.0]; let r = { a[0] += 3.5; }; (r, a) }
pub fn vec_usize_for_x_in_a_iter_mut_x_2_in_1372(h: &mut Holder<Vec<usize>>) { for x in h.x.iter_mut() { *x *= 2; } }
pub fn vec_text_if_a_0_a_1_a_swap_0_1_1380(a: &mut Vec<&'static str>) { if a[0] != a[1] { a.swap(0, 1); } }
pub fn vec_u64_a_fill_with_default_default_here_1388(_n: i32) -> ((), Vec<u64>) { #[allow(unused_mut)] let mut a: Vec<u64> = vec![3, 18446744073709551615, 2, 1]; let r = { a.fill_with(Default::default); }; (r, a) }
pub fn slice_string_a_swap_0_2_1396(a: &mut [String]) { a.swap(0, 2); }
pub fn slice_boxed_a_0_2_reverse_1404(a: &mut [Box<Own>]) { a[0..2].reverse(); }
pub fn slice_tup_for_x_in_a_iter_mut_x_1_1412(a: &mut [(i32, String)]) { for x in a.iter_mut() { *x = (1, "a".to_string()); } }
pub fn slice_f64_a_sort_by_x_y_k_cmp_let_x_y__1420(a: &mut [f64]) { a.sort_by(|x, y| (*x as i64).cmp(&{ let x = y; *x as i64 })); }
pub fn slice_text_a_sort_unstable_by_key_x_k_1428(a: &mut [&'static str]) { a.sort_unstable_by_key(|x| x.len() as i64); }
pub fn slice_string_a_chunks_mut_2_for_each_c_c__1436(a: &mut [String]) { a.chunks_mut(2).for_each(|c| c.reverse()); }
pub fn slice_tup_a_sort_by_x_y_y_cmp_x_1444(a: &mut [(i32, String)]) { a.sort_by(|x, y| y.cmp(x)); }
pub fn slice_boxed_a_clone_from_slice_1_1_0_0_1452(a: &mut [Box<Own>]) { a.clone_from_slice(&[Box::new(Own::new(1, "a")), Box::new(Own::new(1, "a")), Box::new(Own::new(3, "c")), Box::new(Own::new(3, "c"))]); }
pub fn slice_usize_a_0_0_1460(a: &mut [usize]) { a[0] += 3; }
pub fn slice_text_a_fill_with_default_default_1468(a: &mut [&'static str]) { a.fill_with(Default::default); }
pub fn array_opt_a_rotate_right_1_1476(a: &mut [Option<String>; 4]) { a.rotate_right(1); }
pub fn array_own_for_x_in_a_iter_mut_x_1_1484(a: &mut [Own; 4]) { for x in a.iter_mut() { *x = Own::new(1, "a"); } }
pub fn array_pair_a_sort_by_key_x_reverse_k_1492(a: &mut [Pair; 4]) { a.sort_by_key(|x| Reverse(x.0 as i64)); }
pub fn array_i32_a_chunks_mut_2_for_each_c_c__1500(a: &mut [i32; 4]) { a.chunks_mut(2).for_each(|c| c.reverse()); }
pub fn array_bool_a_sort_by_x_y_x_partial_cmp__1508(a: &mut [bool; 4]) { a.sort_by(|x, y| x.partial_cmp(y).unwrap()); }
pub fn array_u8_a_0_0_1516(a: &mut [u8; 4]) { a[0] += 3; }
pub fn vec_own_a_push_2_1524(a: &mut Vec<Own>) { a.push(Own::new(2, "b")); }
pub fn vec_f64_a_pop_in_1532(h: &mut Holder<Vec<f64>>) -> Option<f64> { h.x.pop() }
pub fn vec_boxed_a_insert_1_2_1540(a: &mut Vec<Box<Own>>) { a.insert(1, Box::new(Own::new(2, "b"))); }
pub fn vec_own_a_remove_1_here_1548(_n: i32) -> (Own, Vec<Own>) { #[allow(unused_mut)] let mut a: Vec<Own> = vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]; let r = { a.remove(1) }; (r, a) }
pub fn vec_pair_a_truncate_2_1556(a: &mut Vec<Pair>) { a.truncate(2); }
pub fn vec_boxed_a_clear_here_1564(_n: i32) -> ((), Vec<Box<Own>>) { #[allow(unused_mut)] let mut a: Vec<Box<Own>> = vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]; let r = { a.clear(); }; (r, a) }
pub fn vec_text_a_retain_x_p_1572(a: &mut Vec<&'static str>) { a.retain(|x| x.len() > 1); }
pub fn vec_pair_a_retain_mut_x_let_x_x_p_in_1580(h: &mut Holder<Vec<Pair>>) { h.x.retain_mut(|x| {let x = &*x; x.0 > 1}); }
pub fn vec_i32_a_drain_count_1588(a: &mut Vec<i32>) -> usize { a.drain(..).count() }
pub fn vec_text_a_drain_1_3_collect_vec_in_1596(h: &mut Holder<Vec<&'static str>>) -> Vec<&'static str> { h.x.drain(1..3).collect::<Vec<_>>() }
pub fn vec_tup_a_extend_vec_1_2_1604(a: &mut Vec<(i32, String)>) { a.extend(vec![(1, "a".to_string()), (2, "b".to_string())]); }
pub fn vec_i32_a_extend_1_here_1612(_n: i32) -> ((), Vec<i32>) { #[allow(unused_mut)] let mut a: Vec<i32> = vec![3, 1, 2, 1]; let r = { a.extend([1]); }; (r, a) }
pub fn vec_kind_a_extend_std_iter_once_0_1620(a: &mut Vec<Kind>) { a.extend(std::iter::once(Kind::Two(3))); }
pub fn vec_tup_a_append_mut_vec_1_in_1628(h: &mut Holder<Vec<(i32, String)>>) { h.x.append(&mut vec![(1, "a".to_string())]); }
pub fn vec_string_a_split_off_2_1636(a: &mut Vec<String>) -> Vec<String> { a.split_off(2) }
pub fn vec_kind_a_dedup_by_key_x_k_here_1644(_n: i32) -> ((), Vec<Kind>) { #[allow(unused_mut)] let mut a: Vec<Kind> = vec![Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]; let r = { a.dedup_by_key(|x| x.size()); }; (r, a) }
pub fn vec_tup_a_resize_with_6_1_in_1652(h: &mut Holder<Vec<(i32, String)>>) { h.x.resize_with(6, || (1, "a".to_string())); }
pub fn vec_string_a_shrink_to_fit_1660(a: &mut Vec<String>) { a.shrink_to_fit(); }
pub fn vec_kind_a_splice_1_2_0_0_collect_vec_here_1668(_n: i32) -> (Vec<Kind>, Vec<Kind>) { #[allow(unused_mut)] let mut a: Vec<Kind> = vec![Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]; let r = { a.splice(1..2, [Kind::Two(3), Kind::Two(3)]).collect::<Vec<_>>() }; (r, a) }
pub fn vec_opt_while_let_some_x_a_pop_let_x_1676(a: &mut Vec<Option<String>>) { while let Some(x) = a.pop() { let x = &x; if x.is_some() { break; } } }
pub fn vec_string_std_mem_take_mut_a_len_in_1684(h: &mut Holder<Vec<String>>) -> usize { std::mem::take(&mut *(&mut h.x)).len() }
pub fn vec_f64_std_mem_replace_mut_a_vec_0_here_1692(_n: i32) -> (Vec<f64>, Vec<f64>) { let mut v: Vec<f64> = vec![3.5, 1.0, 2.25, 1.0]; let r = { let a = &mut v; std::mem::replace(&mut *a, vec![3.5]) }; (r, v) }
pub fn vec_opt_a_vec_1_in_1700(h: &mut Holder<Vec<Option<String>>>) { *(&mut h.x) = vec![None]; }
pub fn vec_own_let_mut_b_vec_0_std_mem_swap_1708(a: &mut Vec<Own>) -> Vec<Own> { { let mut b = vec![Own::new(3, "c")]; std::mem::swap(&mut *a, &mut b); b } }
pub fn vec_arr_a_extend_from_slice_0_1_here_1716(_n: i32) -> ((), Vec<[u8; 2]>) { #[allow(unused_mut)] let mut a: Vec<[u8; 2]> = vec![[3, 1], [1, 0], [2, 9], [1, 0]]; let r = { a.extend_from_slice(&[[3, 1], [1, 0]]); }; (r, a) }
pub fn vec_usize_a_resize_6_2_1724(a: &mut Vec<usize>) { a.resize(6, 2); }
pub fn vec_bool_a_extend_a_clone_into_iter_t_in_1732(h: &mut Holder<Vec<bool>>) { h.x.extend(h.x.clone().into_iter().take(1)); }
pub fn vec_own_a_extend_from_within_2_1740(a: &mut Vec<Own>) { a.extend_from_within(..2); }
pub fn vec_odd_a_push_a_0_clone_here_1748(_n: i32) -> ((), Vec<Odd>) { #[allow(unused_mut)] let mut a: Vec<Odd> = vec![Odd(3), Odd(-1), Odd(2), Odd(1)]; let r = { a.push(a[0].clone()); }; (r, a) }
pub fn vec_rc_a_dedup_in_1756(h: &mut Holder<Vec<Rc<Own>>>) { h.x.dedup(); }
pub fn vec_dur_a_sort_a_dedup_1764(a: &mut Vec<Duration>) { { a.sort(); a.dedup(); } }
pub fn vec_u64_a_extend_0_1_here_1772(_n: i32) -> ((), Vec<u64>) { #[allow(unused_mut)] let mut a: Vec<u64> = vec![3, 18446744073709551615, 2, 1]; let r = { a.extend(&[3, 18446744073709551615]); }; (r, a) }
pub fn vec_pair_if_a_capacity_4_a_push_1_1780(a: &mut Vec<Pair>) { if a.capacity() >= 4 { a.push(Pair(1, 2)); } }
pub fn vec_i32_a_into_iter_map_x_let_x_x_k__1788(a: Vec<i32>) -> i64 { a.into_iter().map(|x| {let x = &x; *x as i64}).sum::<i64>() }
pub fn vec_f64_a_into_iter_next_1796(a: Vec<f64>) -> Option<f64> { a.into_iter().next() }
pub fn vec_i32_a_into_iter_nth_1_1804(a: Vec<i32>) -> Option<i32> { a.into_iter().nth(1) }
pub fn vec_f64_a_into_iter_enumerate_collec_here_1812(_n: i32) -> Vec<(usize, f64)> { #[allow(unused_mut)] let mut a: Vec<f64> = vec![3.5, 1.0, 2.25, 1.0]; a.into_iter().enumerate().collect::<Vec<_>>() }
pub fn vec_i32_a_into_iter_skip_1_take_2_co_1820(a: Vec<i32>) -> Vec<i32> { a.into_iter().skip(1).take(2).collect::<Vec<_>>() }
pub fn vec_f64_a_into_iter_zip_1_collect_ve_1828(a: Vec<f64>) -> Vec<(f64, i32)> { a.into_iter().zip(1..).collect::<Vec<_>>() }
pub fn vec_i32_a_into_iter_map_x_1_x_unzip__1836(a: Vec<i32>) -> (Vec<i32>, Vec<i32>) { a.into_iter().map(|x| (1, x)).unzip::<i32, i32, Vec<_>, Vec<_>>() }
pub fn vec_f64_a_into_iter_find_x_p_1844(a: Vec<f64>) -> Option<f64> { a.into_iter().find(|x| *x > 1.0) }
pub fn vec_i32_a_into_iter_map_x_some_x_col_1852(a: Vec<i32>) -> Option<Vec<i32>> { a.into_iter().map(|x| Some(x)).collect::<Option<Vec<i32>>>() }
pub fn vec_f64_a_into_iter_map_x_if_let_x_x_here_1860(_n: i32) -> Result<Vec<f64>, usize> { #[allow(unused_mut)] let mut a: Vec<f64> = vec![3.5, 1.0, 2.25, 1.0]; a.into_iter().map(|x| if {let x = &x; *x > 1.0} { Ok(x) } else { Err("no") }).collect::<Result<Vec<f64>, &str>>().map_err(|e| e.len()) }
pub fn vec_i32_a_into_iter_reduce_x_y_if_le_1868(a: Vec<i32>) -> Option<i32> { a.into_iter().reduce(|x, y| if { let x = &x; *x > 1 } { x } else { y }) }
pub fn vec_f64_a_into_iter_map_x_rc_new_x_c_1876(a: Vec<f64>) -> Vec<Rc<f64>> { a.into_iter().map(|x| Rc::new(x)).collect::<Vec<Rc<f64>>>() }
pub fn vec_i32_a_into_boxed_slice_1884(a: Vec<i32>) -> Box<[i32]> { a.into_boxed_slice() }
pub fn vec_kind_vecdeque_from_a_here_1892(_n: i32) -> VecDeque<Kind> { #[allow(unused_mut)] let mut a: Vec<Kind> = vec![Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]; VecDeque::from(a) }
pub fn vec_boxed_let_mut_n_0_for_x_in_a_let_x_here_1900(_n: i32) -> i64 { #[allow(unused_mut)] let mut a: Vec<Box<Own>> = vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]; { let mut n = 0; for x in a { let x = &x; n += x.n; } n } }
pub fn vec_f64_let_mut_it_a_into_iter_let_x_1908(a: Vec<f64>) -> (Option<f64>, Option<f64>, usize) { { let mut it = a.into_iter(); let x = it.next(); let y = it.next_back(); (x, y, it.len()) } }
pub fn vec_usize_a_into_iter_max_here_1916(_n: i32) -> Option<usize> { #[allow(unused_mut)] let mut a: Vec<usize> = vec![3, 1, 2, 1]; a.into_iter().max() }
pub fn vec_own_a_into_iter_collect_btreeset_1924(a: Vec<Own>) -> BTreeSet<Own> { a.into_iter().collect::<BTreeSet<_>>() }
pub fn vec_opt_a_into_iter_zip_0_collect_bt_1932(a: Vec<Option<String>>) -> BTreeMap<Option<String>, i32> { a.into_iter().zip(0..).collect::<BTreeMap<_, _>>() }
pub fn vec_arr_let_mut_h_binaryheap_new_for_here_1940(_n: i32) -> Option<[u8; 2]> { #[allow(unused_mut)] let mut a: Vec<[u8; 2]> = vec![[3, 1], [1, 0], [2, 9], [1, 0]]; { let mut h = BinaryHeap::new(); for x in a { h.push(Reverse(x)); } h.pop().map(|x| x.0) } }
pub fn vec_list_a_into_iter_collect_hashset__here_1948(_n: i32) -> usize { #[allow(unused_mut)] let mut a: Vec<Vec<i32>> = vec![vec![3, 1], vec![1], vec![2, 2, 2], vec![1]]; a.into_iter().collect::<HashSet<_>>().len() }
pub fn vec_f64_a_into_iter_sum_t_1956(a: Vec<f64>) -> f64 { a.into_iter().sum::<f64>() }
pub fn vec_string_a_into_iter_map_x_x_to_upper_1964(a: Vec<String>) -> String { a.into_iter().map(|x| x.to_uppercase()).collect::<Vec<_>>().join(", ") }
pub fn vec_bool_a_0_1_2_3_1972(a: Vec<bool>) -> bool { a != [true, false, true, false] }
pub fn vec_boxed_a_1980(a: Vec<Box<Own>>) -> Vec<Box<Own>> { a }
pub fn vec_kind_some_a_1988(a: Vec<Kind>) -> Option<Vec<Kind>> { Some(a) }
pub fn vec_opt_holder_id_1_x_a_name_string__here_1996(_n: i32) -> Holder<Vec<Option<String>>> { #[allow(unused_mut)] let mut a: Vec<Option<String>> = vec![Some("c".to_string()), None, Some("b".to_string()), None]; Holder { id: 1, x: a, name: String::new() } }
pub fn array_text_a_iter_map_x_k_sum_i64_here_2004(_n: i32) -> i64 { #[allow(unused_mut)] let mut a: [&'static str; 4] = ["cc", "a", "bé", "a"]; a.iter().map(|x| x.len() as i64).sum::<i64>() }
pub fn array_opt_a_into_iter_rev_collect_vec_2012(a: [Option<String>; 4]) -> Vec<Option<String>> { a.into_iter().rev().collect::<Vec<_>>() }
pub fn array_own_a_map_x_let_x_x_k_here_2020(_n: i32) -> [i64; 4] { #[allow(unused_mut)] let mut a: [Own; 4] = [Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]; a.map(|x| {let x = &x; x.n}) }
pub fn array_tup_let_mut_n_0_for_x_in_a_let_x_here_2028(_n: i32) -> i64 { #[allow(unused_mut)] let mut a: [(i32, String); 4] = [(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]; { let mut n = 0; for x in a { let x = &x; n = n * 2 + x.0 as i64; } n } }
pub fn array_own_a_len_2036(a: [Own; 4]) -> usize { a.len() }
pub fn array_tup_vec_from_a_2044(a: [(i32, String); 4]) -> Vec<(i32, String)> { Vec::from(a) }
pub fn array_list_a_to_vec_here_2052(_n: i32) -> Vec<Vec<i32>> { #[allow(unused_mut)] let mut a: [Vec<i32>; 4] = [vec![3, 1], vec![1], vec![2, 2, 2], vec![1]]; a.to_vec() }
pub fn array_pair_a_0_1_2_3_2060(a: [Pair; 4]) -> bool { a == [Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)] }
pub fn array_text_a_1_1_1_1_here_2068(_n: i32) -> bool { #[allow(unused_mut)] let mut a: [&'static str; 4] = ["cc", "a", "bé", "a"]; a < ["a", "a", "a", "a"] }
pub fn deque_text_a_len_2076(a: &VecDeque<&'static str>) -> usize { a.len() }
pub fn deque_pair_a_len_here_2084(_n: i32) -> (usize, VecDeque<Pair>) { #[allow(unused_mut)] let mut a: VecDeque<Pair> = VecDeque::from(vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]); let r = { a.len() }; (r, a) }
pub fn deque_i32_a_front_in_2092<'a>(h: &'a Holder<VecDeque<i32>>) -> Option<&'a i32> { h.x.front() }
pub fn deque_f64_a_get_2_2100<'a>(a: &'a VecDeque<f64>) -> Option<&'a f64> { a.get(2) }
pub fn deque_i32_a_1_2108<'a>(a: &'a VecDeque<i32>) -> &'a i32 { &a[1] }
pub fn deque_kind_a_iter_map_x_k_collect_vec_2116(a: &VecDeque<Kind>) -> Vec<i64> { a.iter().map(|x| x.size()).collect::<Vec<_>>() }
pub fn deque_tup_a_iter_rev_next_2124<'a>(a: &'a VecDeque<(i32, String)>) -> Option<&'a (i32, String)> { a.iter().rev().next() }
pub fn deque_string_a_is_empty_here_2132(_n: i32) -> (bool, VecDeque<String>) { #[allow(unused_mut)] let mut a: VecDeque<String> = VecDeque::from(vec!["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()]); let r = { a.is_empty() }; (r, a) }
pub fn deque_kind_a_is_empty_in_2140(h: &Holder<VecDeque<Kind>>) -> bool { h.x.is_empty() }
pub fn deque_opt_a_range_1_3_count_2148(a: &VecDeque<Option<String>>) -> usize { a.range(1..3).count() }
pub fn deque_tup_a_contains_2_here_2156(_n: i32) -> (bool, VecDeque<(i32, String)>) { #[allow(unused_mut)] let mut a: VecDeque<(i32, String)> = VecDeque::from(vec![(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]); let r = { a.contains(&(2, "b".to_string())) }; (r, a) }
pub fn deque_arr_a_clone_in_2164(h: &Holder<VecDeque<[u8; 2]>>) -> VecDeque<[u8; 2]> { h.x.clone() }
pub fn deque_u8_a_iter_cloned_collect_vec_here_2172(_n: i32) -> (Vec<u8>, VecDeque<u8>) { #[allow(unused_mut)] let mut a: VecDeque<u8> = VecDeque::from(vec![3, 1, 2, 1]); let r = { a.iter().cloned().collect::<Vec<_>>() }; (r, a) }
pub fn deque_f64_a_iter_cloned_collect_vec_in_2180(h: &Holder<VecDeque<f64>>) -> Vec<f64> { h.x.iter().cloned().collect::<Vec<_>>() }
pub fn deque_own_let_mut_n_0_for_x_in_a_n_n_2_2188(a: &VecDeque<Own>) -> i64 { { let mut n = 0; for x in a { n = n * 2 + x.n; } n } }
pub fn deque_f64_a_push_back_2_in_2197(h: &mut Holder<VecDeque<f64>>) { h.x.push_back(2.25); }
pub fn deque_boxed_a_pop_front_2205(a: &mut VecDeque<Box<Own>>) -> Option<Box<Own>> { a.pop_front() }
pub fn deque_own_a_pop_back_here_2213(_n: i32) -> (Option<Own>, VecDeque<Own>) { #[allow(unused_mut)] let mut a: VecDeque<Own> = VecDeque::from(vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]); let r = { a.pop_back() }; (r, a) }
pub fn deque_pair_a_insert_1_0_2221(a: &mut VecDeque<Pair>) { a.insert(1, Pair(3, 1)); }
pub fn deque_boxed_a_remove_1_in_2229(h: &mut Holder<VecDeque<Box<Own>>>) -> Option<Box<Own>> { h.x.remove(1) }
pub fn deque_text_a_clear_2237(a: &mut VecDeque<&'static str>) { a.clear(); }
pub fn deque_pair_a_truncate_1_here_2245(_n: i32) -> ((), VecDeque<Pair>) { #[allow(unused_mut)] let mut a: VecDeque<Pair> = VecDeque::from(vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]); let r = { a.truncate(1); }; (r, a) }
pub fn deque_boxed_a_retain_x_p_in_2253(h: &mut Holder<VecDeque<Box<Own>>>) { h.x.retain(|x| x.n > 1); }
pub fn deque_text_a_swap_0_3_2261(a: &mut VecDeque<&'static str>) { a.swap(0, 3); }
pub fn deque_pair_a_0_2_here_2269(_n: i32) -> ((), VecDeque<Pair>) { #[allow(unused_mut)] let mut a: VecDeque<Pair> = VecDeque::from(vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]); let r = { a[0] = Pair(2, 2); }; (r, a) }
pub fn deque_i32_a_extend_0_1_2277(a: &mut VecDeque<i32>) { a.extend([3, 1]); }
pub fn deque_text_a_drain_2_collect_vec_in_2285(h: &mut Holder<VecDeque<&'static str>>) -> Vec<&'static str> { h.x.drain(..2).collect::<Vec<_>>() }
pub fn deque_tup_a_append_mut_vecdeque_from_0_2293(a: &mut VecDeque<(i32, String)>) { a.append(&mut VecDeque::from([(3, "c".to_string())])); }
pub fn deque_i32_a_make_contiguous_reverse_here_2301(_n: i32) -> ((), VecDeque<i32>) { #[allow(unused_mut)] let mut a: VecDeque<i32> = VecDeque::from(vec![3, 1, 2, 1]); let r = { a.make_contiguous().reverse(); }; (r, a) }
pub fn deque_text_if_let_some_x_a_front_mut_x__in_2309(h: &mut Holder<VecDeque<&'static str>>) { if let Some(x) = h.x.front_mut() { *x = "bé"; } }
pub fn deque_tup_for_x_in_a_iter_mut_x_1_2317(a: &mut VecDeque<(i32, String)>) { for x in a.iter_mut() { *x = (1, "a".to_string()); } }
pub fn deque_i32_while_let_some_x_a_pop_front_here_2325(_n: i32) -> ((), VecDeque<i32>) { #[allow(unused_mut)] let mut a: VecDeque<i32> = VecDeque::from(vec![3, 1, 2, 1]); let r = { while let Some(x) = a.pop_front() { let x = &x; if !(*x > 1) { break; } } }; (r, a) }
pub fn deque_kind_std_mem_take_mut_a_in_2333(h: &mut Holder<VecDeque<Kind>>) -> VecDeque<Kind> { std::mem::take(&mut *(&mut h.x)) }
pub fn deque_opt_a_split_off_1_2341(a: &mut VecDeque<Option<String>>) -> VecDeque<Option<String>> { a.split_off(1) }
pub fn deque_own_a_into_iter_collect_vec_2349(a: VecDeque<Own>) -> Vec<Own> { a.into_iter().collect::<Vec<_>>() }
pub fn deque_tup_a_into_iter_next_back_2357(a: VecDeque<(i32, String)>) -> Option<(i32, String)> { a.into_iter().next_back() }
pub fn deque_string_let_mut_l_vec_for_x_in_a_l_p_here_2365(_n: i32) -> Vec<String> { #[allow(unused_mut)] let mut a: VecDeque<String> = VecDeque::from(vec!["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()]); { let mut l = vec![]; for x in a { l.push(x); } l } }
pub fn opt_pair_a_is_some_in_2373(h: &Holder<Option<Pair>>) -> bool { h.x.is_some() }
pub fn opt_i32_a_is_none_2381(a: &Option<i32>) -> bool { a.is_none() }
pub fn opt_text_a_as_ref_map_x_k_here_2389(_n: i32) -> (Option<i64>, Option<&'static str>) { #[allow(unused_mut)] let mut a: Option<&'static str> = Some("cc"); let r = { a.as_ref().map(|x| x.len() as i64) }; (r, a) }
pub fn opt_pair_a_as_ref_map_or_1_x_k_in_2397(h: &Holder<Option<Pair>>) -> i64 { h.x.as_ref().map_or(-1, |x| x.0 as i64) }
pub fn opt_i32_a_as_ref_2405<'a>(a: &'a Option<i32>) -> Option<&'a i32> { a.as_ref() }
pub fn opt_kind_a_iter_map_x_k_sum_i64_in_2413(h: &Holder<Option<Kind>>) -> i64 { h.x.iter().map(|x| x.size()).sum::<i64>() }
pub fn opt_opt_a_as_ref_is_some_and_x_p_2421(a: &Option<Option<String>>) -> bool { a.as_ref().is_some_and(|x| x.is_some()) }
pub fn opt_string_a_as_ref_filter_x_let_x_x_p__here_2429(_n: i32) -> (bool, Option<String>) { #[allow(unused_mut)] let mut a: Option<String> = Some("cc".to_string()); let r = { a.as_ref().filter(|x| {let x = *x; x.len() > 1}).is_some() }; (r, a) }
pub fn opt_kind_a_as_ref_ok_or_none_is_ok_in_2437(h: &Holder<Option<Kind>>) -> bool { h.x.as_ref().ok_or("none").is_ok() }
pub fn opt_opt_match_a_some_x_k_none_1_2445(a: &Option<Option<String>>) -> i64 { match a { Some(x) => x.iter().count() as i64, None => -1 } }
pub fn opt_string_if_let_some_x_a_k_else_1_here_2453(_n: i32) -> (i64, Option<String>) { let mut v: Option<String> = Some("cc".to_string()); let r = { let a = &v; if let Some(x) = a { x.len() as i64 } else { -1 } }; (r, v) }
pub fn opt_f64_a_as_ref_zip_some_1_is_some_2461(a: &Option<f64>) -> bool { a.as_ref().zip(Some(1)).is_some() }
pub fn opt_opt_matches_a_some_x_if_p_in_2469(h: &Holder<Option<Option<String>>>) -> bool { matches!((&h.x), Some(x) if x.is_some()) }
pub fn opt_own_let_some_x_a_else_return_1_k_in_2479(h: &Holder<Option<Own>>) -> i64 { { let Some(x) = (&h.x) else { return -1 }; x.n } }
pub fn opt_char_a_clone_2489(a: &Option<char>) -> Option<char> { a.clone() }
pub fn opt_pair_a_clone_unwrap_or_1_2497(a: &Option<Pair>) -> Pair { a.clone().unwrap_or(Pair(1, 2)) }
pub fn opt_tup_a_as_ref_cloned_unwrap_or_el_here_2505(_n: i32) -> ((i32, String), Option<(i32, String)>) { #[allow(unused_mut)] let mut a: Option<(i32, String)> = Some((3, "c".to_string())); let r = { a.as_ref().cloned().unwrap_or_else(|| (1, "a".to_string())) }; (r, a) }
pub fn opt_usize_a_clone_unwrap_or_default_in_2513(h: &Holder<Option<usize>>) -> usize { h.x.clone().unwrap_or_default() }
pub fn opt_arr_a_map_x_x_2521(a: &Option<[u8; 2]>) -> Option<[u8; 2]> { a.map(|x| x) }
pub fn opt_list_a_some_0_here_2529(_n: i32) -> (bool, Option<Vec<i32>>) { let mut v: Option<Vec<i32>> = Some(vec![3, 1]); let r = { let a = &v; *a == Some(vec![3, 1]) }; (r, v) }
pub fn opt_dur_a_as_ref_some_1_2537(a: &Option<Duration>) -> bool { a.as_ref() == Some(&Duration::from_millis(1)) }
pub fn opt_pair_a_cmp_some_2_in_2545(h: &Holder<Option<Pair>>) -> Ordering { h.x.cmp(&Some(Pair(2, 2))) }
pub fn opt_opt_a_none_here_2554(_n: i32) -> (bool, Option<Option<String>>) { let mut v: Option<Option<String>> = Some(Some("c".to_string())); let r = { let a = &v; *a > None }; (r, v) }
pub fn none_boxed_a_as_ref_map_or_1_x_k_here_2563(_n: i32) -> (i64, Option<Box<Own>>) { #[allow(unused_mut)] let mut a: Option<Box<Own>> = None; let r = { a.as_ref().map_or(-1, |x| x.n) }; (r, a) }
pub fn none_kind_a_as_ref_filter_x_let_x_x_p__here_2572(_n: i32) -> (bool, Option<Kind>) { #[allow(unused_mut)] let mut a: Option<Kind> = None; let r = { a.as_ref().filter(|x| {let x = *x; !matches!(x, Kind::One)}).is_some() }; (r, a) }
pub fn none_boxed_a_as_ref_zip_some_1_is_some_2581(a: &Option<Box<Own>>) -> bool { a.as_ref().zip(Some(1)).is_some() }
pub fn none_list_a_clone_unwrap_or_1_2591(a: &Option<Vec<i32>>) -> Vec<i32> { a.clone().unwrap_or(vec![1]) }
pub fn none_usize_a_map_x_x_2599(a: &Option<usize>) -> Option<usize> { a.map(|x| x) }
pub fn none_boxed_a_none_2607(a: &Option<Box<Own>>) -> bool { *a > None }
pub fn opt_pair_a_replace_1_2615(a: &mut Option<Pair>) -> Option<Pair> { a.replace(Pair(1, 2)) }
pub fn opt_boxed_a_insert_2_here_2623(_n: i32) -> ((), Option<Box<Own>>) { #[allow(unused_mut)] let mut a: Option<Box<Own>> = Some(Box::new(Own::new(3, "c"))); let r = { a.insert(Box::new(Own::new(2, "b"))); }; (r, a) }
pub fn opt_text_a_get_or_insert_1_2631(a: &mut Option<&'static str>) { a.get_or_insert("a"); }
pub fn opt_pair_a_get_or_insert_with_1_in_2639(h: &mut Holder<Option<Pair>>) { h.x.get_or_insert_with(|| Pair(1, 2)); }
pub fn opt_i32_a_none_2647(a: &mut Option<i32>) { *a = None; }
pub fn opt_text_a_some_1_here_2655(_n: i32) -> ((), Option<&'static str>) { let mut v: Option<&'static str> = Some("cc"); let r = { let a = &mut v; *a = Some("a"); }; (r, v) }
pub fn opt_pair_if_let_some_x_a_x_2_in_2663(h: &mut Holder<Option<Pair>>) { if let Some(x) = (&mut h.x) { *x = Pair(2, 2); } }
pub fn opt_i32_if_let_some_x_mut_a_x_2_2671(a: &mut Option<i32>) { if let Some(x) = &mut *a { *x = 2; } }
pub fn opt_kind_a_as_mut_map_x_std_mem_repla_2679(a: &mut Option<Kind>) -> Option<Kind> { a.as_mut().map(|x| std::mem::replace(x, Kind::One)) }
pub fn opt_tup_a_iter_mut_for_each_x_x_1_in_2687(h: &mut Holder<Option<(i32, String)>>) { h.x.iter_mut().for_each(|x| *x = (1, "a".to_string())); }
pub fn opt_string_match_a_some_x_x_1_none_a_so_2695(a: &mut Option<String>) { match a { Some(x) => *x = "a".to_string(), None => *a = Some("bé".to_string()) } }
pub fn opt_kind_a_take_map_x_let_x_x_k_unwra_here_2703(_n: i32) -> (i64, Option<Kind>) { #[allow(unused_mut)] let mut a: Option<Kind> = Some(Kind::Two(3)); let r = { a.take().map(|x| {let x = &x; x.size()}).unwrap_or(0) }; (r, a) }
pub fn opt_tup_a_take_if_x_let_x_x_p_is_som_in_2711(h: &mut Holder<Option<(i32, String)>>) -> bool { h.x.take_if(|x| {let x = &*x; x.0 > 1}).is_some() }
pub fn opt_string_if_a_is_none_a_some_1_2719(a: &mut Option<String>) { if a.is_none() { *a = Some("a".to_string()); } }
pub fn none_f64_a_replace_1_2728(a: &mut Option<f64>) -> Option<f64> { a.replace(1.0) }
pub fn none_boxed_a_none_here_2737(_n: i32) -> ((), Option<Box<Own>>) { let mut v: Option<Box<Own>> = None; let r = { let a = &mut v; *a = None; }; (r, v) }
pub fn none_text_if_let_some_x_mut_a_x_2_here_2745(_n: i32) -> ((), Option<&'static str>) { let mut v: Option<&'static str> = None; let r = { let a = &mut v; if let Some(x) = &mut *a { *x = "bé"; } }; (r, v) }
pub fn none_opt_a_take_if_x_let_x_x_p_is_som_2754(a: &mut Option<Option<String>>) -> bool { a.take_if(|x| {let x = &*x; x.is_some()}).is_some() }
pub fn opt_text_a_unwrap_or_1_2763(a: Option<&'static str>) -> &'static str { a.unwrap_or("a") }
pub fn opt_opt_a_map_x_x_1_2771(a: Option<Option<String>>) -> Option<(Option<String>, i32)> { a.map(|x| (x, 1)) }
pub fn opt_text_a_and_then_x_if_let_x_x_p_so_2779(a: Option<&'static str>) -> Option<&'static str> { a.and_then(|x| if {let x = &x; x.len() > 1} { Some(x) } else { None }) }
pub fn opt_opt_a_filter_x_p_here_2787(_n: i32) -> Option<Option<String>> { #[allow(unused_mut)] let mut a: Option<Option<String>> = Some(Some("c".to_string())); a.filter(|x| x.is_some()) }
pub fn opt_text_a_or_else_some_1_2795(a: Option<&'static str>) -> Option<&'static str> { a.or_else(|| Some("a")) }
pub fn opt_opt_a_xor_none_2803(a: Option<Option<String>>) -> Option<Option<String>> { a.xor(None) }
pub fn opt_text_a_ok_or_none_to_string_2811(a: Option<&'static str>) -> Result<&'static str, String> { a.ok_or("none".to_string()) }
pub fn opt_opt_a_zip_some_1_2819(a: Option<Option<String>>) -> Option<(Option<String>, Option<String>)> { a.zip(Some(None)) }
pub fn opt_text_a_is_some_and_x_let_x_x_p_2827(a: Option<&'static str>) -> bool { a.is_some_and(|x| {let x = &x; x.len() > 1}) }
pub fn opt_opt_a_is_none_or_x_let_x_x_p_2835(a: Option<Option<String>>) -> bool { a.is_none_or(|x| {let x = &x; x.is_some()}) }
pub fn opt_own_some_a_here_2843(_n: i32) -> Option<Own> { #[allow(unused_mut)] let mut a: Option<Own> = Some(Own::new(3, "c")); Some(a?) }
pub fn opt_tup_match_a_some_x_if_let_x_x_p__here_2851(_n: i32) -> Option<(i32, String)> { #[allow(unused_mut)] let mut a: Option<(i32, String)> = Some((3, "c".to_string())); match a { Some(x) if {let x = &x; x.0 > 1} => Some(x), _ => None } }
pub fn opt_own_some_a_flatten_2859(a: Option<Own>) -> Option<Own> { Some(a).flatten() }
pub fn opt_pair_a_unwrap_or_default_here_2867(_n: i32) -> Pair { #[allow(unused_mut)] let mut a: Option<Pair> = Some(Pair(3, 1)); a.unwrap_or_default() }
pub fn opt_bool_a_none_here_2875(_n: i32) -> bool { #[allow(unused_mut)] let mut a: Option<bool> = Some(true); a == None }
pub fn none_string_a_unwrap_or_else_1_2883(a: Option<String>) -> String { a.unwrap_or_else(|| "a".to_string()) }
pub fn none_f64_a_filter_x_p_here_2892(_n: i32) -> Option<f64> { #[allow(unused_mut)] let mut a: Option<f64> = None; a.filter(|x| *x > 1.0) }
pub fn none_i32_a_ok_or_none_to_string_2901(a: Option<i32>) -> Result<i32, String> { a.ok_or("none".to_string()) }
pub fn none_f64_a_is_none_or_x_let_x_x_p_2910(a: Option<f64>) -> bool { a.is_none_or(|x| {let x = &x; *x > 1.0}) }
pub fn none_boxed_if_let_some_x_a_return_some__here_2919(_n: i32) -> Option<Box<Box<Own>>> { #[allow(unused_mut)] let mut a: Option<Box<Own>> = None; { if let Some(x) = a { return Some(Box::new(x)); } None } }
pub fn none_char_a_none_here_2927(_n: i32) -> bool { #[allow(unused_mut)] let mut a: Option<char> = None; a == None }
pub fn opt_pair_a_unwrap_here_2935(_n: i32) -> Pair { #[allow(unused_mut)] let mut a: Option<Pair> = Some(Pair(3, 1)); a.unwrap() }
pub fn opt_string_a_expect_one_2943(a: Option<String>) -> String { a.expect("one") }
pub fn ok_f64_a_is_ok_here_2951(_n: i32) -> (bool, Result<f64, String>) { #[allow(unused_mut)] let mut a: Result<f64, String> = Ok(3.5); let r = { a.is_ok() }; (r, a) }
pub fn ok_boxed_a_as_ref_map_x_k_unwrap_or_1_here_2959(_n: i32) -> (i64, Result<Box<Own>, String>) { #[allow(unused_mut)] let mut a: Result<Box<Own>, String> = Ok(Box::new(Own::new(3, "c"))); let r = { a.as_ref().map(|x| x.n).unwrap_or(-1) }; (r, a) }
pub fn ok_text_a_as_ref_err_map_e_e_len_here_2967(_n: i32) -> (Option<usize>, Result<&'static str, String>) { #[allow(unused_mut)] let mut a: Result<&'static str, String> = Ok("cc"); let r = { a.as_ref().err().map(|e| e.len()) }; (r, a) }
pub fn ok_tup_a_as_ref_is_ok_and_x_p_here_2975(_n: i32) -> (bool, Result<(i32, String), String>) { #[allow(unused_mut)] let mut a: Result<(i32, String), String> = Ok((3, "c".to_string())); let r = { a.as_ref().is_ok_and(|x| x.0 > 1) }; (r, a) }
pub fn ok_string_if_let_err_e_a_e_len_else_0_here_2983(_n: i32) -> (usize, Result<String, String>) { let mut v: Result<String, String> = Ok("cc".to_string()); let r = { let a = &v; if let Err(e) = a { e.len() } else { 0 } }; (r, v) }
pub fn ok_arr_a_clone_2992(a: &Result<[u8; 2], String>) -> Result<[u8; 2], String> { a.clone() }
pub fn ok_pair_a_ok_3000(a: Result<Pair, String>) -> Option<Pair> { a.ok() }
pub fn ok_string_a_map_err_e_e_len_here_3008(_n: i32) -> Result<String, usize> { #[allow(unused_mut)] let mut a: Result<String, String> = Ok("cc".to_string()); a.map_err(|e| e.len()) }
pub fn ok_tup_a_unwrap_or_1_here_3016(_n: i32) -> (i32, String) { #[allow(unused_mut)] let mut a: Result<(i32, String), String> = Ok((3, "c".to_string())); a.unwrap_or((1, "a".to_string())) }
pub fn ok_text_a_map_or_else_e_e_len_as_i64_3024(a: Result<&'static str, String>) -> i64 { a.map_or_else(|e| e.len() as i64, |x| {let x = &x; x.len() as i64}) }
pub fn ok_opt_ok_a_3032(a: Result<Option<String>, String>) -> Result<Option<String>, String> { Ok(a?) }
pub fn ok_kind_let_x_a_map_err_e_e_ok_x_3040(a: Result<Kind, String>) -> Result<Kind, String> { { let x = a.map_err(|e| e + "!")?; Ok(x) } }
pub fn ok_boxed_a_inspect_err_e_let___e_len_here_3048(_n: i32) -> Result<Box<Own>, String> { #[allow(unused_mut)] let mut a: Result<Box<Own>, String> = Ok(Box::new(Own::new(3, "c"))); a.inspect_err(|e| { let _ = e.len(); }) }
pub fn err_text_a_is_ok_3056(a: &Result<&'static str, String>) -> bool { a.is_ok() }
pub fn err_tup_a_as_ref_map_x_k_unwrap_or_1_3064(a: &Result<(i32, String), String>) -> i64 { a.as_ref().map(|x| x.0 as i64).unwrap_or(-1) }
pub fn err_string_a_as_ref_err_map_e_e_len_3072(a: &Result<String, String>) -> Option<usize> { a.as_ref().err().map(|e| e.len()) }
pub fn err_f64_a_as_ref_is_ok_and_x_p_3080(a: &Result<f64, String>) -> bool { a.as_ref().is_ok_and(|x| *x > 1.0) }
pub fn err_boxed_if_let_err_e_a_e_len_else_0_3088(a: &Result<Box<Own>, String>) -> usize { if let Err(e) = a { e.len() } else { 0 } }
pub fn err_dur_a_clone_here_3097(_n: i32) -> (Result<Duration, String>, Result<Duration, String>) { #[allow(unused_mut)] let mut a: Result<Duration, String> = Err("bad".to_string()); let r = { a.clone() }; (r, a) }
pub fn err_kind_a_ok_3105(a: Result<Kind, String>) -> Option<Kind> { a.ok() }
pub fn err_boxed_a_map_err_e_e_len_here_3113(_n: i32) -> Result<Box<Own>, usize> { #[allow(unused_mut)] let mut a: Result<Box<Own>, String> = Err("bad".to_string()); a.map_err(|e| e.len()) }
pub fn err_f64_a_unwrap_or_1_here_3121(_n: i32) -> f64 { #[allow(unused_mut)] let mut a: Result<f64, String> = Err("bad".to_string()); a.unwrap_or(1.0) }
pub fn err_string_a_map_or_else_e_e_len_as_i64_3129(a: Result<String, String>) -> i64 { a.map_or_else(|e| e.len() as i64, |x| {let x = &x; x.len() as i64}) }
pub fn err_tup_ok_a_3137(a: Result<(i32, String), String>) -> Result<(i32, String), Box<dyn std::error::Error>> { Ok(a?) }
pub fn err_own_let_x_a_map_err_e_e_ok_x_3145(a: Result<Own, String>) -> Result<Own, String> { { let x = a.map_err(|e| e + "!")?; Ok(x) } }
pub fn err_opt_a_inspect_err_e_let___e_len_3153(a: Result<Option<String>, String>) -> Result<Option<String>, String> { a.inspect_err(|e| { let _ = e.len(); }) }
pub fn ok_string_a_unwrap_here_3161(_n: i32) -> String { #[allow(unused_mut)] let mut a: Result<String, String> = Ok("cc".to_string()); a.unwrap() }
pub fn ok_tup_a_expect_one_3169(a: Result<(i32, String), String>) -> (i32, String) { a.expect("one") }
pub fn err_string_a_expect_err_one_here_3177(_n: i32) -> String { #[allow(unused_mut)] let mut a: Result<String, String> = Err("bad".to_string()); a.expect_err("one") }
pub fn ok_f64_if_let_ok_x_a_x_1_in_3185(h: &mut Holder<Result<f64, String>>) { if let Ok(x) = (&mut h.x) { *x = 1.0; } }
pub fn ok_boxed_a_err_x_into_3193(a: &mut Result<Box<Own>, String>) { *a = Err("x".into()); }
pub fn ok_own_a_as_mut_map_x_x_2_is_ok_3201(a: &mut Result<Own, String>) -> bool { a.as_mut().map(|x| *x = Own::new(2, "b")).is_ok() }
pub fn ok_f64_if_let_err_e_a_e_push_here_3210(_n: i32) -> ((), Result<f64, String>) { let mut v: Result<f64, String> = Ok(3.5); let r = { let a = &mut v; if let Err(e) = a { e.push('!'); } }; (r, v) }
pub fn run(t: &mut Told) {
    t.one("c0::vec_string_a_len_3", || { let mut p0: Vec<String> = vec!["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()]; let r = format!("{:?}", { vec_string_a_len_3(&p0) }); r });
    t.one("c0::vec_kind_a_is_empty_in_11", || { let mut p0: Holder<Vec<Kind>> = Holder { id: 7, x: vec![Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One], name: "h".to_string() }; let r = format!("{:?}", { vec_kind_a_is_empty_in_11(&p0) }); r });
    t.one("c0::vec_opt_a_first_in_19", || { let mut p0: Holder<Vec<Option<String>>> = Holder { id: 7, x: vec![Some("c".to_string()), None, Some("b".to_string()), None], name: "h".to_string() }; let r = format!("{:?}", { vec_opt_a_first_in_19(&p0) }); r });
    t.one("c0::vec_text_a_get_1_in_27", || { let mut p0: Holder<Vec<&'static str>> = Holder { id: 7, x: vec!["cc", "a", "bé", "a"], name: "h".to_string() }; let r = format!("{:?}", { vec_text_a_get_1_in_27(&p0) }); r });
    t.one("c0::vec_tup_a_get_9_is_none_here_35", || { let r = format!("{:?}", { vec_tup_a_get_9_is_none_here_35(1) }); r });
    t.one("c0::vec_i32_a_get_1_3_map_x_x_len_in_43", || { let mut p0: Holder<Vec<i32>> = Holder { id: 7, x: vec![3, 1, 2, 1], name: "h".to_string() }; let r = format!("{:?}", { vec_i32_a_get_1_3_map_x_x_len_in_43(&p0) }); r });
    t.one("c0::vec_f64_a_1_3_in_51", || { let mut p0: Holder<Vec<f64>> = Holder { id: 7, x: vec![3.5, 1.0, 2.25, 1.0], name: "h".to_string() }; let r = format!("{:?}", { vec_f64_a_1_3_in_51(&p0) }); r });
    t.one("c0::vec_i32_a_1_59", || { let mut p0: Vec<i32> = vec![3, 1, 2, 1]; let r = format!("{:?}", { vec_i32_a_1_59(&p0) }); r });
    t.one("c0::vec_f64_a_1_67", || { let mut p0: Vec<f64> = vec![3.5, 1.0, 2.25, 1.0]; let r = format!("{:?}", { vec_f64_a_1_67(&p0) }); r });
    t.one("c0::vec_i32_a_split_first_map_x_r_x_r_le_75", || { let mut p0: Vec<i32> = vec![3, 1, 2, 1]; let r = format!("{:?}", { vec_i32_a_split_first_map_x_r_x_r_le_75(&p0) }); r });
    t.one("c0::vec_kind_a_split_last_map_x_r_r_len_x_in_83", || { let mut p0: Holder<Vec<Kind>> = Holder { id: 7, x: vec![Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One], name: "h".to_string() }; let r = format!("{:?}", { vec_kind_a_split_last_map_x_r_r_len_x_in_83(&p0) }); r });
    t.one("c0::vec_boxed_a_iter_count_91", || { let mut p0: Vec<Box<Own>> = vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]; let r = format!("{:?}", { vec_boxed_a_iter_count_91(&p0) }); r });
    t.one("c0::vec_own_a_iter_position_x_p_in_99", || { let mut p0: Holder<Vec<Own>> = Holder { id: 7, x: vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")], name: "h".to_string() }; let r = format!("{:?}", { vec_own_a_iter_position_x_p_in_99(&p0) }); r });
    t.one("c0::vec_pair_a_iter_rposition_x_p_107", || { let mut p0: Vec<Pair> = vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]; let r = format!("{:?}", { vec_pair_a_iter_rposition_x_p_107(&p0) }); r });
    t.one("c0::vec_boxed_a_iter_any_x_p_here_115", || { let r = format!("{:?}", { vec_boxed_a_iter_any_x_p_here_115(1) }); r });
    t.one("c0::vec_own_a_iter_all_x_p_in_123", || { let mut p0: Holder<Vec<Own>> = Holder { id: 7, x: vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")], name: "h".to_string() }; let r = format!("{:?}", { vec_own_a_iter_all_x_p_in_123(&p0) }); r });
    t.one("c0::vec_tup_a_iter_filter_x_let_x_x_p_co_131", || { let mut p0: Vec<(i32, String)> = vec![(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]; let r = format!("{:?}", { vec_tup_a_iter_filter_x_let_x_x_p_co_131(&p0) }); r });
    t.one("c0::vec_i32_a_iter_map_x_k_collect_vec_in_139", || { let mut p0: Holder<Vec<i32>> = Holder { id: 7, x: vec![3, 1, 2, 1], name: "h".to_string() }; let r = format!("{:?}", { vec_i32_a_iter_map_x_k_collect_vec_in_139(&p0) }); r });
    t.one("c0::vec_kind_a_iter_map_x_k_sum_i64_147", || { let mut p0: Vec<Kind> = vec![Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]; let r = format!("{:?}", { vec_kind_a_iter_map_x_k_sum_i64_147(&p0) }); r });
    t.one("c0::vec_tup_a_iter_map_x_k_max_here_155", || { let r = format!("{:?}", { vec_tup_a_iter_map_x_k_max_here_155(1) }); r });
    t.one("c0::vec_i32_a_iter_map_x_k_min_in_163", || { let mut p0: Holder<Vec<i32>> = Holder { id: 7, x: vec![3, 1, 2, 1], name: "h".to_string() }; let r = format!("{:?}", { vec_i32_a_iter_map_x_k_min_in_163(&p0) }); r });
    t.one("c0::vec_kind_a_iter_rev_map_x_k_collect_v_171", || { let mut p0: Vec<Kind> = vec![Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]; let r = format!("{:?}", { vec_kind_a_iter_rev_map_x_k_collect_v_171(&p0) }); r });
    t.one("c0::vec_tup_a_iter_enumerate_map_i_x_i_a_here_179", || { let r = format!("{:?}", { vec_tup_a_iter_enumerate_map_i_x_i_a_here_179(1) }); r });
    t.one("c0::vec_string_a_iter_skip_1_step_by_2_map__187", || { let mut p0: Vec<String> = vec!["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()]; let r = format!("{:?}", { vec_string_a_iter_skip_1_step_by_2_map__187(&p0) }); r });
    t.one("c0::vec_f64_a_iter_take_2_collect_vec_195", || { let mut p0: Vec<f64> = vec![3.5, 1.0, 2.25, 1.0]; let r = format!("{:?}", { vec_f64_a_iter_take_2_collect_vec_195(&p0) }); r });
    t.one("c0::vec_opt_a_iter_take_while_x_let_x_x__in_203", || { let mut p0: Holder<Vec<Option<String>>> = Holder { id: 7, x: vec![Some("c".to_string()), None, Some("b".to_string()), None], name: "h".to_string() }; let r = format!("{:?}", { vec_opt_a_iter_take_while_x_let_x_x__in_203(&p0) }); r });
    t.one("c0::vec_own_a_iter_map_while_x_if_p_some_211", || { let mut p0: Vec<Own> = vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]; let r = format!("{:?}", { vec_own_a_iter_map_while_x_if_p_some_211(&p0) }); r });
    t.one("c0::vec_f64_a_iter_filter_map_x_if_p_som_here_219", || { let r = format!("{:?}", { vec_f64_a_iter_filter_map_x_if_p_som_here_219(1) }); r });
    t.one("c0::vec_boxed_a_iter_flat_map_x_vec_k_2_co_227", || { let mut p0: Vec<Box<Own>> = vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]; let r = format!("{:?}", { vec_boxed_a_iter_flat_map_x_vec_k_2_co_227(&p0) }); r });
    t.one("c0::vec_own_a_iter_zip_a_iter_skip_1_map_in_235", || { let mut p0: Holder<Vec<Own>> = Holder { id: 7, x: vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")], name: "h".to_string() }; let r = format!("{:?}", { vec_own_a_iter_zip_a_iter_skip_1_map_in_235(&p0) }); r });
    t.one("c0::vec_pair_a_iter_chain_a_iter_count_243", || { let mut p0: Vec<Pair> = vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]; let r = format!("{:?}", { vec_pair_a_iter_chain_a_iter_count_243(&p0) }); r });
    t.one("c0::vec_boxed_a_iter_fold_0i64_n_x_n_3_k_here_251", || { let r = format!("{:?}", { vec_boxed_a_iter_fold_0i64_n_x_n_3_k_here_251(1) }); r });
    t.one("c0::vec_own_a_iter_try_fold_0i64_n_x_if__in_259", || { let mut p0: Holder<Vec<Own>> = Holder { id: 7, x: vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")], name: "h".to_string() }; let r = format!("{:?}", { vec_own_a_iter_try_fold_0i64_n_x_if__in_259(&p0) }); r });
    t.one("c0::vec_pair_a_iter_partition_vec_t___x_l_267", || { let mut p0: Vec<Pair> = vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]; let r = format!("{:?}", { vec_pair_a_iter_partition_vec_t___x_l_267(&p0) }); r });
    t.one("c0::vec_string_a_iter_min_by_key_x_let_x_x__275", || { let mut p0: Vec<String> = vec!["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()]; let r = format!("{:?}", { vec_string_a_iter_min_by_key_x_let_x_x__275(&p0) }); r });
    t.one("c0::vec_pair_a_iter_last_283", || { let mut p0: Vec<Pair> = vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]; let r = format!("{:?}", { vec_pair_a_iter_last_283(&p0) }); r });
    t.one("c0::vec_i32_a_iter_nth_2_in_291", || { let mut p0: Holder<Vec<i32>> = Holder { id: 7, x: vec![3, 1, 2, 1], name: "h".to_string() }; let r = format!("{:?}", { vec_i32_a_iter_nth_2_in_291(&p0) }); r });
    t.one("c0::vec_f64_a_iter_next_back_in_299", || { let mut p0: Holder<Vec<f64>> = Holder { id: 7, x: vec![3.5, 1.0, 2.25, 1.0], name: "h".to_string() }; let r = format!("{:?}", { vec_f64_a_iter_next_back_in_299(&p0) }); r });
    t.one("c0::vec_boxed_a_iter_inspect___count_here_307", || { let r = format!("{:?}", { vec_boxed_a_iter_inspect___count_here_307(1) }); r });
    t.one("c0::vec_own_a_iter_peekable_peek_map_x_l_in_315", || { let mut p0: Holder<Vec<Own>> = Holder { id: 7, x: vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")], name: "h".to_string() }; let r = format!("{:?}", { vec_own_a_iter_peekable_peek_map_x_l_in_315(&p0) }); r });
    t.one("c0::vec_pair_a_windows_2_map_w_let_x_w_1__323", || { let mut p0: Vec<Pair> = vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]; let r = format!("{:?}", { vec_pair_a_windows_2_map_w_let_x_w_1__323(&p0) }); r });
    t.one("c0::vec_boxed_a_chunks_3_map_c_c_len_colle_here_331", || { let r = format!("{:?}", { vec_boxed_a_chunks_3_map_c_c_len_colle_here_331(1) }); r });
    t.one("c0::vec_text_a_chunks_exact_2_map_c_let_x_339", || { let mut p0: Vec<&'static str> = vec!["cc", "a", "bé", "a"]; let r = format!("{:?}", { vec_text_a_chunks_exact_2_map_c_let_x_339(&p0) }); r });
    t.one("c0::vec_pair_a_rchunks_3_map_c_c_len_coll_in_347", || { let mut p0: Holder<Vec<Pair>> = Holder { id: 7, x: vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)], name: "h".to_string() }; let r = format!("{:?}", { vec_pair_a_rchunks_3_map_c_c_len_coll_in_347(&p0) }); r });
    t.one("c0::vec_i32_a_split_x_p_map_c_c_len_coll_355", || { let mut p0: Vec<i32> = vec![3, 1, 2, 1]; let r = format!("{:?}", { vec_i32_a_split_x_p_map_c_c_len_coll_355(&p0) }); r });
    t.one("c0::vec_text_a_binary_search_by_x_k_cmp_2_here_363", || { let r = format!("{:?}", { vec_text_a_binary_search_by_x_k_cmp_2_here_363(1) }); r });
    t.one("c0::vec_pair_a_binary_search_by_key_2_x_k_in_371", || { let mut p0: Holder<Vec<Pair>> = Holder { id: 7, x: vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)], name: "h".to_string() }; let r = format!("{:?}", { vec_pair_a_binary_search_by_key_2_x_k_in_371(&p0) }); r });
    t.one("c0::vec_i32_a_is_sorted_by_key_x_k_379", || { let mut p0: Vec<i32> = vec![3, 1, 2, 1]; let r = format!("{:?}", { vec_i32_a_is_sorted_by_key_x_k_379(&p0) }); r });
    t.one("c0::vec_i32_a_to_vec_here_387", || { let r = format!("{:?}", { vec_i32_a_to_vec_here_387(1) }); r });
    t.one("c0::vec_f64_a_first_cloned_395", || { let mut p0: Vec<f64> = vec![3.5, 1.0, 2.25, 1.0]; let r = format!("{:?}", { vec_f64_a_first_cloned_395(&p0) }); r });
    t.one("c0::vec_string_a_last_cloned_unwrap_in_403", || { let mut p0: Holder<Vec<String>> = Holder { id: 7, x: vec!["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()], name: "h".to_string() }; let r = format!("{:?}", { vec_string_a_last_cloned_unwrap_in_403(&p0) }); r });
    t.one("c0::vec_kind_a_2_clone_here_411", || { let r = format!("{:?}", { vec_kind_a_2_clone_here_411(1) }); r });
    t.one("c0::vec_opt_a_iter_cloned_collect_vec_in_419", || { let mut p0: Holder<Vec<Option<String>>> = Holder { id: 7, x: vec![Some("c".to_string()), None, Some("b".to_string()), None], name: "h".to_string() }; let r = format!("{:?}", { vec_opt_a_iter_cloned_collect_vec_in_419(&p0) }); r });
    t.one("c0::vec_arr_a_1_to_vec_427", || { let mut p0: Vec<[u8; 2]> = vec![[3, 1], [1, 0], [2, 9], [1, 0]]; let r = format!("{:?}", { vec_arr_a_1_to_vec_427(&p0) }); r });
    t.one("c0::vec_u8_a_iter_max_by_key_x_let_x_x__here_435", || { let r = format!("{:?}", { vec_u8_a_iter_max_by_key_x_let_x_x__here_435(1) }); r });
    t.one("c0::vec_u8_a_0_443", || { let mut p0: Vec<u8> = vec![3, 1, 2, 1]; let r = format!("{:?}", { vec_u8_a_0_443(&p0) }); r });
    t.one("c0::vec_f64_a_iter_copied_collect_vec_in_451", || { let mut p0: Holder<Vec<f64>> = Holder { id: 7, x: vec![3.5, 1.0, 2.25, 1.0], name: "h".to_string() }; let r = format!("{:?}", { vec_f64_a_iter_copied_collect_vec_in_451(&p0) }); r });
    t.one("c0::vec_pair_a_first_copied_459", || { let mut p0: Vec<Pair> = vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]; let r = format!("{:?}", { vec_pair_a_first_copied_459(&p0) }); r });
    t.one("c0::vec_i32_a_iter_copied_last_unwrap_here_467", || { let r = format!("{:?}", { vec_i32_a_iter_copied_last_unwrap_here_467(1) }); r });
    t.one("c0::vec_usize_a_contains_2_in_475", || { let mut p0: Holder<Vec<usize>> = Holder { id: 7, x: vec![3, 1, 2, 1], name: "h".to_string() }; let r = format!("{:?}", { vec_usize_a_contains_2_in_475(&p0) }); r });
    t.one("c0::vec_char_a_ends_with_0_1_483", || { let mut p0: Vec<char> = vec!['c', 'a', 'ß', 'a']; let r = format!("{:?}", { vec_char_a_ends_with_0_1_483(&p0) }); r });
    t.one("c0::vec_own_a_iter_position_x_x_2_here_491", || { let r = format!("{:?}", { vec_own_a_iter_position_x_x_2_here_491(1) }); r });
    t.one("c0::vec_tup_a_iter_filter_x_x_1_count_in_500", || { let mut p0: Holder<Vec<(i32, String)>> = Holder { id: 7, x: vec![(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())], name: "h".to_string() }; let r = format!("{:?}", { vec_tup_a_iter_filter_x_x_1_count_in_500(&p0) }); r });
    t.one("c0::vec_rc_a_1_a_3_508", || { let mut p0: Vec<Rc<Own>> = vec![Rc::new(Own::new(3, "c")), Rc::new(Own::new(1, "a")), Rc::new(Own::new(2, "b")), Rc::new(Own::new(1, "a"))]; let r = format!("{:?}", { vec_rc_a_1_a_3_508(&p0) }); r });
    t.one("c0::vec_i32_a_2_a_2_here_516", || { let r = format!("{:?}", { vec_i32_a_2_a_2_here_516(1) }); r });
    t.one("c0::vec_u64_a_iter_eq_a_iter_in_524", || { let mut p0: Holder<Vec<u64>> = Holder { id: 7, x: vec![3, 18446744073709551615, 2, 1], name: "h".to_string() }; let r = format!("{:?}", { vec_u64_a_iter_eq_a_iter_in_524(&p0) }); r });
    t.one("c0::vec_bool_a_iter_min_in_532", || { let mut p0: Holder<Vec<bool>> = Holder { id: 7, x: vec![true, false, true, false], name: "h".to_string() }; let r = format!("{:?}", { vec_bool_a_iter_min_in_532(&p0) }); r });
    t.one("c0::vec_own_a_iter_is_sorted_here_540", || { let r = format!("{:?}", { vec_own_a_iter_is_sorted_here_540(1) }); r });
    t.one("c0::vec_odd_a_0_a_1_in_548", || { let mut p0: Holder<Vec<Odd>> = Holder { id: 7, x: vec![Odd(3), Odd(-1), Odd(2), Odd(1)], name: "h".to_string() }; let r = format!("{:?}", { vec_odd_a_0_a_1_in_548(&p0) }); r });
    t.one("c0::vec_boxed_a_iter_max_by_x_y_x_cmp_y_556", || { let mut p0: Vec<Box<Own>> = vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]; let r = format!("{:?}", { vec_boxed_a_iter_max_by_x_y_x_cmp_y_556(&p0) }); r });
    t.one("c0::vec_i32_a_iter_cmp_a_iter_rev_in_564", || { let mut p0: Holder<Vec<i32>> = Holder { id: 7, x: vec![3, 1, 2, 1], name: "h".to_string() }; let r = format!("{:?}", { vec_i32_a_iter_cmp_a_iter_rev_in_564(&p0) }); r });
    t.one("c0::vec_bool_a_iter_map_x_reverse_x_max_m_in_572", || { let mut p0: Holder<Vec<bool>> = Holder { id: 7, x: vec![true, false, true, false], name: "h".to_string() }; let r = format!("{:?}", { vec_bool_a_iter_map_x_reverse_x_max_m_in_572(&p0) }); r });
    t.one("c0::vec_i32_a_iter_max_by_x_y_x_partial__580", || { let mut p0: Vec<i32> = vec![3, 1, 2, 1]; let r = format!("{:?}", { vec_i32_a_iter_max_by_x_y_x_partial__580(&p0) }); r });
    t.one("c0::vec_f64_a_0_partial_cmp_a_1_in_588", || { let mut p0: Holder<Vec<f64>> = Holder { id: 7, x: vec![3.5, 1.0, 2.25, 1.0], name: "h".to_string() }; let r = format!("{:?}", { vec_f64_a_0_partial_cmp_a_1_in_588(&p0) }); r });
    t.one("c0::vec_text_a_0_a_2_596", || { let mut p0: Vec<&'static str> = vec!["cc", "a", "bé", "a"]; let r = format!("{:?}", { vec_text_a_0_a_2_596(&p0) }); r });
    t.one("c0::vec_usize_a_iter_collect_hashset___len_here_604", || { let r = format!("{:?}", { vec_usize_a_iter_collect_hashset___len_here_604(1) }); r });
    t.one("c0::vec_char_a_iter_fold_hashmap_new_mut__in_612", || { let mut p0: Holder<Vec<char>> = Holder { id: 7, x: vec!['c', 'a', 'ß', 'a'], name: "h".to_string() }; let r = format!("{:?}", { vec_char_a_iter_fold_hashmap_new_mut__in_612(&p0) }); r });
    t.one("c0::vec_f64_a_iter_copied_sum_t_620", || { let mut p0: Vec<f64> = vec![3.5, 1.0, 2.25, 1.0]; let r = format!("{:?}", { vec_f64_a_iter_copied_sum_t_620(&p0) }); r });
    t.one("c0::vec_usize_a_iter_product_t_here_628", || { let r = format!("{:?}", { vec_usize_a_iter_product_t_here_628(1) }); r });
    t.one("c0::vec_u8_a_iter_map_x_x_to_string_col_636", || { let mut p0: Vec<u8> = vec![3, 1, 2, 1]; let r = format!("{:?}", { vec_u8_a_iter_map_x_x_to_string_col_636(&p0) }); r });
    t.one("c0::vec_f64_a_iter_map_x_format_x_4_coll_in_644", || { let mut p0: Holder<Vec<f64>> = Holder { id: 7, x: vec![3.5, 1.0, 2.25, 1.0], name: "h".to_string() }; let r = format!("{:?}", { vec_f64_a_iter_map_x_format_x_4_coll_in_644(&p0) }); r });
    t.one("c0::vec_text_a_concat_652", || { let mut p0: Vec<&'static str> = vec!["cc", "a", "bé", "a"]; let r = format!("{:?}", { vec_text_a_concat_652(&p0) }); r });
    t.one("c0::vec_f64_format_a_660", || { let mut p0: Vec<f64> = vec![3.5, 1.0, 2.25, 1.0]; let r = format!("{:?}", { vec_f64_format_a_660(&p0) }); r });
    t.one("c0::vec_opt_format_a_iter_map_x_k_collec_here_668", || { let r = format!("{:?}", { vec_opt_format_a_iter_map_x_k_collec_here_668(1) }); r });
    t.one("c0::vec_string_let_mut_n_0_for_x_in_a_iter__in_676", || { let mut p0: Holder<Vec<String>> = Holder { id: 7, x: vec!["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()], name: "h".to_string() }; let r = format!("{:?}", { vec_string_let_mut_n_0_for_x_in_a_iter__in_676(&p0) }); r });
    t.one("c0::vec_f64_let_mut_i_0_let_mut_n_0_whil_684", || { let mut p0: Vec<f64> = vec![3.5, 1.0, 2.25, 1.0]; let r = format!("{:?}", { vec_f64_let_mut_i_0_let_mut_n_0_whil_684(&p0) }); r });
    t.one("c0::vec_opt_match_a_x___k_1___2_here_692", || { let r = format!("{:?}", { vec_opt_match_a_x___k_1___2_here_692(1) }); r });
    t.one("c0::vec_own_if_let_x_y_rest_a_k_rest_len_700", || { let mut p0: Vec<Own> = vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]; let r = format!("{:?}", { vec_own_if_let_x_y_rest_a_k_rest_len_700(&p0) }); r });
    t.one("c0::array_f64_a_len_in_708", || { let mut p0: Holder<[f64; 4]> = Holder { id: 7, x: [3.5, 1.0, 2.25, 1.0], name: "h".to_string() }; let r = format!("{:?}", { array_f64_a_len_in_708(&p0) }); r });
    t.one("c0::array_i32_a_get_1_3_map_x_x_len_here_716", || { let r = format!("{:?}", { array_i32_a_get_1_3_map_x_x_len_here_716(1) }); r });
    t.one("c0::array_f64_a_1_in_724", || { let mut p0: Holder<[f64; 4]> = Holder { id: 7, x: [3.5, 1.0, 2.25, 1.0], name: "h".to_string() }; let r = format!("{:?}", { array_f64_a_1_in_724(&p0) }); r });
    t.one("c0::array_i32_a_iter_count_here_732", || { let r = format!("{:?}", { array_i32_a_iter_count_here_732(1) }); r });
    t.one("c0::array_kind_a_iter_all_x_p_here_740", || { let r = format!("{:?}", { array_kind_a_iter_all_x_p_here_740(1) }); r });
    t.one("c0::array_opt_a_iter_map_x_k_sum_i64_here_748", || { let r = format!("{:?}", { array_opt_a_iter_map_x_k_sum_i64_here_748(1) }); r });
    t.one("c0::array_own_a_iter_rev_map_x_k_collect_v_here_756", || { let r = format!("{:?}", { array_own_a_iter_rev_map_x_k_collect_v_here_756(1) }); r });
    t.one("c0::array_pair_a_iter_take_while_x_let_x_x__here_764", || { let r = format!("{:?}", { array_pair_a_iter_take_while_x_let_x_x__here_764(1) }); r });
    t.one("c0::array_i32_a_iter_flat_map_x_vec_k_2_co_here_772", || { let r = format!("{:?}", { array_i32_a_iter_flat_map_x_vec_k_2_co_here_772(1) }); r });
    t.one("c0::array_kind_a_iter_try_fold_0i64_n_x_if__here_780", || { let r = format!("{:?}", { array_kind_a_iter_try_fold_0i64_n_x_if__here_780(1) }); r });
    t.one("c0::array_boxed_a_iter_max_by_key_x_let_x_x__in_788", || { let mut p0: Holder<[Box<Own>; 4]> = Holder { id: 7, x: [Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))], name: "h".to_string() }; let r = format!("{:?}", { array_boxed_a_iter_max_by_key_x_let_x_x__in_788(&p0) }); r });
    t.one("c0::array_kind_a_iter_peekable_peek_map_x_l_here_796", || { let r = format!("{:?}", { array_kind_a_iter_peekable_peek_map_x_l_here_796(1) }); r });
    t.one("c0::array_opt_a_chunks_exact_2_map_c_let_x_here_804", || { let r = format!("{:?}", { array_opt_a_chunks_exact_2_map_c_let_x_here_804(1) }); r });
    t.one("c0::array_own_a_binary_search_by_key_2_x_k_here_812", || { let r = format!("{:?}", { array_own_a_binary_search_by_key_2_x_k_here_812(1) }); r });
    t.one("c0::array_f64_a_first_cloned_here_820", || { let r = format!("{:?}", { array_f64_a_first_cloned_here_820(1) }); r });
    t.one("c0::array_own_a_iter_cloned_rev_collect_ve_828", || { let mut p0: [Own; 4] = [Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]; let r = format!("{:?}", { array_own_a_iter_cloned_rev_collect_ve_828(&p0) }); r });
    t.one("c0::array_usize_a_iter_copied_collect_vec_836", || { let mut p0: [usize; 4] = [3, 1, 2, 1]; let r = format!("{:?}", { array_usize_a_iter_copied_collect_vec_836(&p0) }); r });
    t.one("c0::array_bool_a_starts_with_0_844", || { let mut p0: [bool; 4] = [true, false, true, false]; let r = format!("{:?}", { array_bool_a_starts_with_0_844(&p0) }); r });
    t.one("c0::array_own_a_1_a_3_852", || { let mut p0: [Own; 4] = [Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]; let r = format!("{:?}", { array_own_a_1_a_3_852(&p0) }); r });
    t.one("c0::array_pair_a_iter_min_in_860", || { let mut p0: Holder<[Pair; 4]> = Holder { id: 7, x: [Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)], name: "h".to_string() }; let r = format!("{:?}", { array_pair_a_iter_min_in_860(&p0) }); r });
    t.one("c0::array_list_a_iter_map_x_reverse_x_max_m_868", || { let mut p0: [Vec<i32>; 4] = [vec![3, 1], vec![1], vec![2, 2, 2], vec![1]]; let r = format!("{:?}", { array_list_a_iter_map_x_reverse_x_max_m_868(&p0) }); r });
    t.one("c0::array_odd_a_0_a_2_876", || { let mut p0: [Odd; 4] = [Odd(3), Odd(-1), Odd(2), Odd(1)]; let r = format!("{:?}", { array_odd_a_0_a_2_876(&p0) }); r });
    t.one("c0::array_usize_a_iter_copied_sum_t_884", || { let mut p0: [usize; 4] = [3, 1, 2, 1]; let r = format!("{:?}", { array_usize_a_iter_copied_sum_t_884(&p0) }); r });
    t.one("c0::array_text_a_join_892", || { let mut p0: [&'static str; 4] = ["cc", "a", "bé", "a"]; let r = format!("{:?}", { array_text_a_join_892(&p0) }); r });
    t.one("c0::array_boxed_let_mut_n_0_for_x_in_a_iter__900", || { let mut p0: [Box<Own>; 4] = [Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]; let r = format!("{:?}", { array_boxed_let_mut_n_0_for_x_in_a_iter__900(&p0) }); r });
    t.one("c0::array_text_if_let_x_y_rest_a_k_rest_len_908", || { let mut p0: [&'static str; 4] = ["cc", "a", "bé", "a"]; let r = format!("{:?}", { array_text_if_let_x_y_rest_a_k_rest_len_908(&p0) }); r });
    t.one("c0::slice_i32_a_last_916", || { let r = format!("{:?}", { slice_i32_a_last_916(&[3, 1, 2, 1]) }); r });
    t.one("c0::slice_opt_a_1_924", || { let r = format!("{:?}", { slice_opt_a_1_924(&[Some("c".to_string()), None, Some("b".to_string()), None]) }); r });
    t.one("c0::slice_pair_a_1_932", || { let r = format!("{:?}", { slice_pair_a_1_932(&[Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]) }); r });
    t.one("c0::slice_kind_a_split_at_1_1_940", || { let r = format!("{:?}", { slice_kind_a_split_at_1_1_940(&[Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]) }); r });
    t.one("c0::slice_own_a_iter_any_x_p_948", || { let r = format!("{:?}", { slice_own_a_iter_any_x_p_948(&[Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]) }); r });
    t.one("c0::slice_i32_a_iter_map_x_k_collect_vec_956", || { let r = format!("{:?}", { slice_i32_a_iter_map_x_k_collect_vec_956(&[3, 1, 2, 1]) }); r });
    t.one("c0::slice_opt_a_iter_map_x_k_product_i64_964", || { let r = format!("{:?}", { slice_opt_a_iter_map_x_k_product_i64_964(&[Some("c".to_string()), None, Some("b".to_string()), None]) }); r });
    t.one("c0::slice_pair_a_iter_take_2_collect_vec_972", || { let r = format!("{:?}", { slice_pair_a_iter_take_2_collect_vec_972(&[Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]) }); r });
    t.one("c0::slice_kind_a_iter_filter_map_x_if_p_som_980", || { let r = format!("{:?}", { slice_kind_a_iter_filter_map_x_if_p_som_980(&[Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]) }); r });
    t.one("c0::slice_own_a_iter_fold_0i64_n_x_n_3_k_988", || { let r = format!("{:?}", { slice_own_a_iter_fold_0i64_n_x_n_3_k_988(&[Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]) }); r });
    t.one("c0::slice_i32_a_iter_min_by_key_x_let_x_x__996", || { let r = format!("{:?}", { slice_i32_a_iter_min_by_key_x_let_x_x__996(&[3, 1, 2, 1]) }); r });
    t.one("c0::slice_opt_a_iter_next_1004", || { let r = format!("{:?}", { slice_opt_a_iter_next_1004(&[Some("c".to_string()), None, Some("b".to_string()), None]) }); r });
    t.one("c0::slice_pair_a_iter_cycle_take_6_map_x_k__1012", || { let r = format!("{:?}", { slice_pair_a_iter_cycle_take_6_map_x_k__1012(&[Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]) }); r });
    t.one("c0::slice_kind_a_rchunks_3_map_c_c_len_coll_1020", || { let r = format!("{:?}", { slice_kind_a_rchunks_3_map_c_c_len_coll_1020(&[Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]) }); r });
    t.one("c0::slice_own_a_partition_point_x_p_1028", || { let r = format!("{:?}", { slice_own_a_partition_point_x_p_1028(&[Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]) }); r });
    t.one("c0::slice_boxed_a_last_cloned_unwrap_1036", || { let r = format!("{:?}", { slice_boxed_a_last_cloned_unwrap_1036(&[Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]) }); r });
    t.one("c0::slice_f64_a_1_to_vec_1044", || { let r = format!("{:?}", { slice_f64_a_1_to_vec_1044(&[3.5, 1.0, 2.25, 1.0]) }); r });
    t.one("c0::slice_arr_a_first_copied_1052", || { let r = format!("{:?}", { slice_arr_a_first_copied_1052(&[[3, 1], [1, 0], [2, 9], [1, 0]]) }); r });
    t.one("c0::slice_boxed_a_ends_with_0_1_1060", || { let r = format!("{:?}", { slice_boxed_a_ends_with_0_1_1060(&[Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]) }); r });
    t.one("c0::slice_f64_a_2_a_2_1068", || { let r = format!("{:?}", { slice_f64_a_2_a_2_1068(&[3.5, 1.0, 2.25, 1.0]) }); r });
    t.one("c0::slice_u8_a_iter_is_sorted_1076", || { let r = format!("{:?}", { slice_u8_a_iter_is_sorted_1076(&[3, 1, 2, 1]) }); r });
    t.one("c0::slice_pair_a_iter_cmp_a_iter_rev_1084", || { let r = format!("{:?}", { slice_pair_a_iter_cmp_a_iter_rev_1084(&[Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]) }); r });
    t.one("c0::slice_list_a_0_partial_cmp_a_1_1092", || { let r = format!("{:?}", { slice_list_a_0_partial_cmp_a_1_1092(&[vec![3, 1], vec![1], vec![2, 2, 2], vec![1]]) }); r });
    t.one("c0::slice_f64_a_iter_sum_t_1100", || { let r = format!("{:?}", { slice_f64_a_iter_sum_t_1100(&[3.5, 1.0, 2.25, 1.0]) }); r });
    t.one("c0::slice_boxed_a_iter_map_x_format_x_4_coll_1108", || { let r = format!("{:?}", { slice_boxed_a_iter_map_x_format_x_4_coll_1108(&[Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]) }); r });
    t.one("c0::slice_opt_format_a_iter_map_x_k_collec_1116", || { let r = format!("{:?}", { slice_opt_format_a_iter_map_x_k_collec_1116(&[Some("c".to_string()), None, Some("b".to_string()), None]) }); r });
    t.one("c0::slice_pair_match_a_x___k_1___2_1124", || { let r = format!("{:?}", { slice_pair_match_a_x___k_1___2_1124(&[Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]) }); r });
    t.one("c0::vec_own_a_reverse_1132", || { let mut p0: Vec<Own> = vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]; let r = format!("{:?}", { vec_own_a_reverse_1132(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_f64_a_swap_0_2_here_1140", || { let r = format!("{:?}", { vec_f64_a_swap_0_2_here_1140(1) }); r });
    t.one("c0::vec_opt_a_rotate_left_1_in_1148", || { let mut p0: Holder<Vec<Option<String>>> = Holder { id: 7, x: vec![Some("c".to_string()), None, Some("b".to_string()), None], name: "h".to_string() }; let r = format!("{:?}", { vec_opt_a_rotate_left_1_in_1148(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_own_a_1_0_1156", || { let mut p0: Vec<Own> = vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]; let r = format!("{:?}", { vec_own_a_1_0_1156(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_f64_a_0_2_reverse_here_1164", || { let r = format!("{:?}", { vec_f64_a_0_2_reverse_here_1164(1) }); r });
    t.one("c0::vec_boxed_a_first_mut_map_x_x_2_is_som_1172", || { let mut p0: Vec<Box<Own>> = vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]; let r = format!("{:?}", { vec_boxed_a_first_mut_map_x_x_2_is_som_1172(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_own_if_let_some_x_a_last_mut_x_0_in_1180", || { let mut p0: Holder<Vec<Own>> = Holder { id: 7, x: vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")], name: "h".to_string() }; let r = format!("{:?}", { vec_own_if_let_some_x_a_last_mut_x_0_in_1180(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_pair_if_let_some_x_a_get_mut_1_x__1188", || { let mut p0: Vec<Pair> = vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]; let r = format!("{:?}", { vec_pair_if_let_some_x_a_get_mut_1_x__1188(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_boxed_for_x_in_a_iter_mut_x_1_here_1196", || { let r = format!("{:?}", { vec_boxed_for_x_in_a_iter_mut_x_1_here_1196(1) }); r });
    t.one("c0::vec_own_for_i_x_in_a_iter_mut_enumer_in_1204", || { let mut p0: Holder<Vec<Own>> = Holder { id: 7, x: vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")], name: "h".to_string() }; let r = format!("{:?}", { vec_own_for_i_x_in_a_iter_mut_enumer_in_1204(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_pair_a_iter_mut_filter_x_let_x_x__1212", || { let mut p0: Vec<Pair> = vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]; let r = format!("{:?}", { vec_pair_a_iter_mut_filter_x_let_x_x__1212(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_boxed_a_sort_by_x_y_k_cmp_let_x_y__here_1220", || { let r = format!("{:?}", { vec_boxed_a_sort_by_x_y_k_cmp_let_x_y__here_1220(1) }); r });
    t.one("c0::vec_text_a_sort_by_key_x_k_1228", || { let mut p0: Vec<&'static str> = vec!["cc", "a", "bé", "a"]; let r = format!("{:?}", { vec_text_a_sort_by_key_x_k_1228(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_pair_a_sort_by_key_x_reverse_k_in_1236", || { let mut p0: Holder<Vec<Pair>> = Holder { id: 7, x: vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)], name: "h".to_string() }; let r = format!("{:?}", { vec_pair_a_sort_by_key_x_reverse_k_in_1236(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_i32_a_sort_by_cached_key_x_k_1244", || { let mut p0: Vec<i32> = vec![3, 1, 2, 1]; let r = format!("{:?}", { vec_i32_a_sort_by_cached_key_x_k_1244(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_text_a_sort_unstable_by_key_x_k_here_1252", || { let r = format!("{:?}", { vec_text_a_sort_unstable_by_key_x_k_here_1252(1) }); r });
    t.one("c0::vec_pair_a_sort_unstable_by_x_y_let_n_in_1260", || { let mut p0: Holder<Vec<Pair>> = Holder { id: 7, x: vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)], name: "h".to_string() }; let r = format!("{:?}", { vec_pair_a_sort_unstable_by_x_y_let_n_in_1260(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_i32_std_mem_replace_mut_a_0_1_1268", || { let mut p0: Vec<i32> = vec![3, 1, 2, 1]; let r = format!("{:?}", { vec_i32_std_mem_replace_mut_a_0_1_1268(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_text_a_chunks_mut_2_for_each_c_c__here_1276", || { let r = format!("{:?}", { vec_text_a_chunks_mut_2_for_each_c_c__here_1276(1) }); r });
    t.one("c0::vec_tup_a_split_first_mut_map_x_r_x__1284", || { let mut p0: Vec<(i32, String)> = vec![(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]; let r = format!("{:?}", { vec_tup_a_split_first_mut_map_x_r_x__1284(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_rc_a_sort_in_1292", || { let mut p0: Holder<Vec<Rc<Own>>> = Holder { id: 7, x: vec![Rc::new(Own::new(3, "c")), Rc::new(Own::new(1, "a")), Rc::new(Own::new(2, "b")), Rc::new(Own::new(1, "a"))], name: "h".to_string() }; let r = format!("{:?}", { vec_rc_a_sort_in_1292(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_u8_a_sort_unstable_1300", || { let mut p0: Vec<u8> = vec![3, 1, 2, 1]; let r = format!("{:?}", { vec_u8_a_sort_unstable_1300(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_bool_a_sort_by_x_y_y_cmp_x_here_1308", || { let r = format!("{:?}", { vec_bool_a_sort_by_x_y_y_cmp_x_here_1308(1) }); r });
    t.one("c0::vec_text_a_sort_a_binary_search_2_in_1316", || { let mut p0: Holder<Vec<&'static str>> = Holder { id: 7, x: vec!["cc", "a", "bé", "a"], name: "h".to_string() }; let r = format!("{:?}", { vec_text_a_sort_a_binary_search_2_in_1316(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_text_a_fill_2_1324", || { let mut p0: Vec<&'static str> = vec!["cc", "a", "bé", "a"]; let r = format!("{:?}", { vec_text_a_fill_2_1324(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_kind_a_clone_from_slice_1_1_0_0_here_1332", || { let r = format!("{:?}", { vec_kind_a_clone_from_slice_1_1_0_0_here_1332(1) }); r });
    t.one("c0::vec_u64_a_copy_from_slice_1_1_0_0_1340", || { let mut p0: Vec<u64> = vec![3, 18446744073709551615, 2, 1]; let r = format!("{:?}", { vec_u64_a_copy_from_slice_1_1_0_0_1340(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_char_a_copy_within_0_2_2_in_1348", || { let mut p0: Holder<Vec<char>> = Holder { id: 7, x: vec!['c', 'a', 'ß', 'a'], name: "h".to_string() }; let r = format!("{:?}", { vec_char_a_copy_within_0_2_2_in_1348(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_usize_std_mem_take_mut_a_0_1356", || { let mut p0: Vec<usize> = vec![3, 1, 2, 1]; let r = format!("{:?}", { vec_usize_std_mem_take_mut_a_0_1356(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_f64_a_0_0_here_1364", || { let r = format!("{:?}", { vec_f64_a_0_0_here_1364(1) }); r });
    t.one("c0::vec_usize_for_x_in_a_iter_mut_x_2_in_1372", || { let mut p0: Holder<Vec<usize>> = Holder { id: 7, x: vec![3, 1, 2, 1], name: "h".to_string() }; let r = format!("{:?}", { vec_usize_for_x_in_a_iter_mut_x_2_in_1372(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_text_if_a_0_a_1_a_swap_0_1_1380", || { let mut p0: Vec<&'static str> = vec!["cc", "a", "bé", "a"]; let r = format!("{:?}", { vec_text_if_a_0_a_1_a_swap_0_1_1380(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_u64_a_fill_with_default_default_here_1388", || { let r = format!("{:?}", { vec_u64_a_fill_with_default_default_here_1388(1) }); r });
    t.one("c0::slice_string_a_swap_0_2_1396", || { let r = format!("{:?}", { slice_string_a_swap_0_2_1396(&mut ["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()]) }); r });
    t.one("c0::slice_boxed_a_0_2_reverse_1404", || { let r = format!("{:?}", { slice_boxed_a_0_2_reverse_1404(&mut [Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]) }); r });
    t.one("c0::slice_tup_for_x_in_a_iter_mut_x_1_1412", || { let r = format!("{:?}", { slice_tup_for_x_in_a_iter_mut_x_1_1412(&mut [(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]) }); r });
    t.one("c0::slice_f64_a_sort_by_x_y_k_cmp_let_x_y__1420", || { let r = format!("{:?}", { slice_f64_a_sort_by_x_y_k_cmp_let_x_y__1420(&mut [3.5, 1.0, 2.25, 1.0]) }); r });
    t.one("c0::slice_text_a_sort_unstable_by_key_x_k_1428", || { let r = format!("{:?}", { slice_text_a_sort_unstable_by_key_x_k_1428(&mut ["cc", "a", "bé", "a"]) }); r });
    t.one("c0::slice_string_a_chunks_mut_2_for_each_c_c__1436", || { let r = format!("{:?}", { slice_string_a_chunks_mut_2_for_each_c_c__1436(&mut ["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()]) }); r });
    t.one("c0::slice_tup_a_sort_by_x_y_y_cmp_x_1444", || { let r = format!("{:?}", { slice_tup_a_sort_by_x_y_y_cmp_x_1444(&mut [(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]) }); r });
    t.one("c0::slice_boxed_a_clone_from_slice_1_1_0_0_1452", || { let r = format!("{:?}", { slice_boxed_a_clone_from_slice_1_1_0_0_1452(&mut [Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]) }); r });
    t.one("c0::slice_usize_a_0_0_1460", || { let r = format!("{:?}", { slice_usize_a_0_0_1460(&mut [3, 1, 2, 1]) }); r });
    t.one("c0::slice_text_a_fill_with_default_default_1468", || { let r = format!("{:?}", { slice_text_a_fill_with_default_default_1468(&mut ["cc", "a", "bé", "a"]) }); r });
    t.one("c0::array_opt_a_rotate_right_1_1476", || { let mut p0: [Option<String>; 4] = [Some("c".to_string()), None, Some("b".to_string()), None]; let r = format!("{:?}", { array_opt_a_rotate_right_1_1476(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::array_own_for_x_in_a_iter_mut_x_1_1484", || { let mut p0: [Own; 4] = [Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]; let r = format!("{:?}", { array_own_for_x_in_a_iter_mut_x_1_1484(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::array_pair_a_sort_by_key_x_reverse_k_1492", || { let mut p0: [Pair; 4] = [Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]; let r = format!("{:?}", { array_pair_a_sort_by_key_x_reverse_k_1492(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::array_i32_a_chunks_mut_2_for_each_c_c__1500", || { let mut p0: [i32; 4] = [3, 1, 2, 1]; let r = format!("{:?}", { array_i32_a_chunks_mut_2_for_each_c_c__1500(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::array_bool_a_sort_by_x_y_x_partial_cmp__1508", || { let mut p0: [bool; 4] = [true, false, true, false]; let r = format!("{:?}", { array_bool_a_sort_by_x_y_x_partial_cmp__1508(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::array_u8_a_0_0_1516", || { let mut p0: [u8; 4] = [3, 1, 2, 1]; let r = format!("{:?}", { array_u8_a_0_0_1516(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_own_a_push_2_1524", || { let mut p0: Vec<Own> = vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]; let r = format!("{:?}", { vec_own_a_push_2_1524(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_f64_a_pop_in_1532", || { let mut p0: Holder<Vec<f64>> = Holder { id: 7, x: vec![3.5, 1.0, 2.25, 1.0], name: "h".to_string() }; let r = format!("{:?}", { vec_f64_a_pop_in_1532(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_boxed_a_insert_1_2_1540", || { let mut p0: Vec<Box<Own>> = vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]; let r = format!("{:?}", { vec_boxed_a_insert_1_2_1540(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_own_a_remove_1_here_1548", || { let r = format!("{:?}", { vec_own_a_remove_1_here_1548(1) }); r });
    t.one("c0::vec_pair_a_truncate_2_1556", || { let mut p0: Vec<Pair> = vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]; let r = format!("{:?}", { vec_pair_a_truncate_2_1556(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_boxed_a_clear_here_1564", || { let r = format!("{:?}", { vec_boxed_a_clear_here_1564(1) }); r });
    t.one("c0::vec_text_a_retain_x_p_1572", || { let mut p0: Vec<&'static str> = vec!["cc", "a", "bé", "a"]; let r = format!("{:?}", { vec_text_a_retain_x_p_1572(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_pair_a_retain_mut_x_let_x_x_p_in_1580", || { let mut p0: Holder<Vec<Pair>> = Holder { id: 7, x: vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)], name: "h".to_string() }; let r = format!("{:?}", { vec_pair_a_retain_mut_x_let_x_x_p_in_1580(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_i32_a_drain_count_1588", || { let mut p0: Vec<i32> = vec![3, 1, 2, 1]; let r = format!("{:?}", { vec_i32_a_drain_count_1588(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_text_a_drain_1_3_collect_vec_in_1596", || { let mut p0: Holder<Vec<&'static str>> = Holder { id: 7, x: vec!["cc", "a", "bé", "a"], name: "h".to_string() }; let r = format!("{:?}", { vec_text_a_drain_1_3_collect_vec_in_1596(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_tup_a_extend_vec_1_2_1604", || { let mut p0: Vec<(i32, String)> = vec![(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]; let r = format!("{:?}", { vec_tup_a_extend_vec_1_2_1604(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_i32_a_extend_1_here_1612", || { let r = format!("{:?}", { vec_i32_a_extend_1_here_1612(1) }); r });
    t.one("c0::vec_kind_a_extend_std_iter_once_0_1620", || { let mut p0: Vec<Kind> = vec![Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]; let r = format!("{:?}", { vec_kind_a_extend_std_iter_once_0_1620(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_tup_a_append_mut_vec_1_in_1628", || { let mut p0: Holder<Vec<(i32, String)>> = Holder { id: 7, x: vec![(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())], name: "h".to_string() }; let r = format!("{:?}", { vec_tup_a_append_mut_vec_1_in_1628(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_string_a_split_off_2_1636", || { let mut p0: Vec<String> = vec!["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()]; let r = format!("{:?}", { vec_string_a_split_off_2_1636(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_kind_a_dedup_by_key_x_k_here_1644", || { let r = format!("{:?}", { vec_kind_a_dedup_by_key_x_k_here_1644(1) }); r });
    t.one("c0::vec_tup_a_resize_with_6_1_in_1652", || { let mut p0: Holder<Vec<(i32, String)>> = Holder { id: 7, x: vec![(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())], name: "h".to_string() }; let r = format!("{:?}", { vec_tup_a_resize_with_6_1_in_1652(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_string_a_shrink_to_fit_1660", || { let mut p0: Vec<String> = vec!["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()]; let r = format!("{:?}", { vec_string_a_shrink_to_fit_1660(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_kind_a_splice_1_2_0_0_collect_vec_here_1668", || { let r = format!("{:?}", { vec_kind_a_splice_1_2_0_0_collect_vec_here_1668(1) }); r });
    t.one("c0::vec_opt_while_let_some_x_a_pop_let_x_1676", || { let mut p0: Vec<Option<String>> = vec![Some("c".to_string()), None, Some("b".to_string()), None]; let r = format!("{:?}", { vec_opt_while_let_some_x_a_pop_let_x_1676(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_string_std_mem_take_mut_a_len_in_1684", || { let mut p0: Holder<Vec<String>> = Holder { id: 7, x: vec!["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()], name: "h".to_string() }; let r = format!("{:?}", { vec_string_std_mem_take_mut_a_len_in_1684(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_f64_std_mem_replace_mut_a_vec_0_here_1692", || { let r = format!("{:?}", { vec_f64_std_mem_replace_mut_a_vec_0_here_1692(1) }); r });
    t.one("c0::vec_opt_a_vec_1_in_1700", || { let mut p0: Holder<Vec<Option<String>>> = Holder { id: 7, x: vec![Some("c".to_string()), None, Some("b".to_string()), None], name: "h".to_string() }; let r = format!("{:?}", { vec_opt_a_vec_1_in_1700(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_own_let_mut_b_vec_0_std_mem_swap_1708", || { let mut p0: Vec<Own> = vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]; let r = format!("{:?}", { vec_own_let_mut_b_vec_0_std_mem_swap_1708(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_arr_a_extend_from_slice_0_1_here_1716", || { let r = format!("{:?}", { vec_arr_a_extend_from_slice_0_1_here_1716(1) }); r });
    t.one("c0::vec_usize_a_resize_6_2_1724", || { let mut p0: Vec<usize> = vec![3, 1, 2, 1]; let r = format!("{:?}", { vec_usize_a_resize_6_2_1724(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_bool_a_extend_a_clone_into_iter_t_in_1732", || { let mut p0: Holder<Vec<bool>> = Holder { id: 7, x: vec![true, false, true, false], name: "h".to_string() }; let r = format!("{:?}", { vec_bool_a_extend_a_clone_into_iter_t_in_1732(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_own_a_extend_from_within_2_1740", || { let mut p0: Vec<Own> = vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]; let r = format!("{:?}", { vec_own_a_extend_from_within_2_1740(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_odd_a_push_a_0_clone_here_1748", || { let r = format!("{:?}", { vec_odd_a_push_a_0_clone_here_1748(1) }); r });
    t.one("c0::vec_rc_a_dedup_in_1756", || { let mut p0: Holder<Vec<Rc<Own>>> = Holder { id: 7, x: vec![Rc::new(Own::new(3, "c")), Rc::new(Own::new(1, "a")), Rc::new(Own::new(2, "b")), Rc::new(Own::new(1, "a"))], name: "h".to_string() }; let r = format!("{:?}", { vec_rc_a_dedup_in_1756(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_dur_a_sort_a_dedup_1764", || { let mut p0: Vec<Duration> = vec![Duration::from_millis(3), Duration::from_millis(1), Duration::from_millis(2), Duration::from_millis(1)]; let r = format!("{:?}", { vec_dur_a_sort_a_dedup_1764(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_u64_a_extend_0_1_here_1772", || { let r = format!("{:?}", { vec_u64_a_extend_0_1_here_1772(1) }); r });
    t.one("c0::vec_pair_if_a_capacity_4_a_push_1_1780", || { let mut p0: Vec<Pair> = vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]; let r = format!("{:?}", { vec_pair_if_a_capacity_4_a_push_1_1780(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_i32_a_into_iter_map_x_let_x_x_k__1788", || { let r = format!("{:?}", { vec_i32_a_into_iter_map_x_let_x_x_k__1788(vec![3, 1, 2, 1]) }); r });
    t.one("c0::vec_f64_a_into_iter_next_1796", || { let r = format!("{:?}", { vec_f64_a_into_iter_next_1796(vec![3.5, 1.0, 2.25, 1.0]) }); r });
    t.one("c0::vec_i32_a_into_iter_nth_1_1804", || { let r = format!("{:?}", { vec_i32_a_into_iter_nth_1_1804(vec![3, 1, 2, 1]) }); r });
    t.one("c0::vec_f64_a_into_iter_enumerate_collec_here_1812", || { let r = format!("{:?}", { vec_f64_a_into_iter_enumerate_collec_here_1812(1) }); r });
    t.one("c0::vec_i32_a_into_iter_skip_1_take_2_co_1820", || { let r = format!("{:?}", { vec_i32_a_into_iter_skip_1_take_2_co_1820(vec![3, 1, 2, 1]) }); r });
    t.one("c0::vec_f64_a_into_iter_zip_1_collect_ve_1828", || { let r = format!("{:?}", { vec_f64_a_into_iter_zip_1_collect_ve_1828(vec![3.5, 1.0, 2.25, 1.0]) }); r });
    t.one("c0::vec_i32_a_into_iter_map_x_1_x_unzip__1836", || { let r = format!("{:?}", { vec_i32_a_into_iter_map_x_1_x_unzip__1836(vec![3, 1, 2, 1]) }); r });
    t.one("c0::vec_f64_a_into_iter_find_x_p_1844", || { let r = format!("{:?}", { vec_f64_a_into_iter_find_x_p_1844(vec![3.5, 1.0, 2.25, 1.0]) }); r });
    t.one("c0::vec_i32_a_into_iter_map_x_some_x_col_1852", || { let r = format!("{:?}", { vec_i32_a_into_iter_map_x_some_x_col_1852(vec![3, 1, 2, 1]) }); r });
    t.one("c0::vec_f64_a_into_iter_map_x_if_let_x_x_here_1860", || { let r = format!("{:?}", { vec_f64_a_into_iter_map_x_if_let_x_x_here_1860(1) }); r });
    t.one("c0::vec_i32_a_into_iter_reduce_x_y_if_le_1868", || { let r = format!("{:?}", { vec_i32_a_into_iter_reduce_x_y_if_le_1868(vec![3, 1, 2, 1]) }); r });
    t.one("c0::vec_f64_a_into_iter_map_x_rc_new_x_c_1876", || { let r = format!("{:?}", { vec_f64_a_into_iter_map_x_rc_new_x_c_1876(vec![3.5, 1.0, 2.25, 1.0]) }); r });
    t.one("c0::vec_i32_a_into_boxed_slice_1884", || { let r = format!("{:?}", { vec_i32_a_into_boxed_slice_1884(vec![3, 1, 2, 1]) }); r });
    t.one("c0::vec_kind_vecdeque_from_a_here_1892", || { let r = format!("{:?}", { vec_kind_vecdeque_from_a_here_1892(1) }); r });
    t.one("c0::vec_boxed_let_mut_n_0_for_x_in_a_let_x_here_1900", || { let r = format!("{:?}", { vec_boxed_let_mut_n_0_for_x_in_a_let_x_here_1900(1) }); r });
    t.one("c0::vec_f64_let_mut_it_a_into_iter_let_x_1908", || { let r = format!("{:?}", { vec_f64_let_mut_it_a_into_iter_let_x_1908(vec![3.5, 1.0, 2.25, 1.0]) }); r });
    t.one("c0::vec_usize_a_into_iter_max_here_1916", || { let r = format!("{:?}", { vec_usize_a_into_iter_max_here_1916(1) }); r });
    t.one("c0::vec_own_a_into_iter_collect_btreeset_1924", || { let r = format!("{:?}", { vec_own_a_into_iter_collect_btreeset_1924(vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]) }); r });
    t.one("c0::vec_opt_a_into_iter_zip_0_collect_bt_1932", || { let r = format!("{:?}", { vec_opt_a_into_iter_zip_0_collect_bt_1932(vec![Some("c".to_string()), None, Some("b".to_string()), None]) }); r });
    t.one("c0::vec_arr_let_mut_h_binaryheap_new_for_here_1940", || { let r = format!("{:?}", { vec_arr_let_mut_h_binaryheap_new_for_here_1940(1) }); r });
    t.one("c0::vec_list_a_into_iter_collect_hashset__here_1948", || { let r = format!("{:?}", { vec_list_a_into_iter_collect_hashset__here_1948(1) }); r });
    t.one("c0::vec_f64_a_into_iter_sum_t_1956", || { let r = format!("{:?}", { vec_f64_a_into_iter_sum_t_1956(vec![3.5, 1.0, 2.25, 1.0]) }); r });
    t.one("c0::vec_string_a_into_iter_map_x_x_to_upper_1964", || { let r = format!("{:?}", { vec_string_a_into_iter_map_x_x_to_upper_1964(vec!["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()]) }); r });
    t.one("c0::vec_bool_a_0_1_2_3_1972", || { let r = format!("{:?}", { vec_bool_a_0_1_2_3_1972(vec![true, false, true, false]) }); r });
    t.one("c0::vec_boxed_a_1980", || { let r = format!("{:?}", { vec_boxed_a_1980(vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]) }); r });
    t.one("c0::vec_kind_some_a_1988", || { let r = format!("{:?}", { vec_kind_some_a_1988(vec![Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]) }); r });
    t.one("c0::vec_opt_holder_id_1_x_a_name_string__here_1996", || { let r = format!("{:?}", { vec_opt_holder_id_1_x_a_name_string__here_1996(1) }); r });
    t.one("c0::array_text_a_iter_map_x_k_sum_i64_here_2004", || { let r = format!("{:?}", { array_text_a_iter_map_x_k_sum_i64_here_2004(1) }); r });
    t.one("c0::array_opt_a_into_iter_rev_collect_vec_2012", || { let r = format!("{:?}", { array_opt_a_into_iter_rev_collect_vec_2012([Some("c".to_string()), None, Some("b".to_string()), None]) }); r });
    t.one("c0::array_own_a_map_x_let_x_x_k_here_2020", || { let r = format!("{:?}", { array_own_a_map_x_let_x_x_k_here_2020(1) }); r });
    t.one("c0::array_tup_let_mut_n_0_for_x_in_a_let_x_here_2028", || { let r = format!("{:?}", { array_tup_let_mut_n_0_for_x_in_a_let_x_here_2028(1) }); r });
    t.one("c0::array_own_a_len_2036", || { let r = format!("{:?}", { array_own_a_len_2036([Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]) }); r });
    t.one("c0::array_tup_vec_from_a_2044", || { let r = format!("{:?}", { array_tup_vec_from_a_2044([(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]) }); r });
    t.one("c0::array_list_a_to_vec_here_2052", || { let r = format!("{:?}", { array_list_a_to_vec_here_2052(1) }); r });
    t.one("c0::array_pair_a_0_1_2_3_2060", || { let r = format!("{:?}", { array_pair_a_0_1_2_3_2060([Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]) }); r });
    t.one("c0::array_text_a_1_1_1_1_here_2068", || { let r = format!("{:?}", { array_text_a_1_1_1_1_here_2068(1) }); r });
    t.one("c0::deque_text_a_len_2076", || { let mut p0: VecDeque<&'static str> = VecDeque::from(vec!["cc", "a", "bé", "a"]); let r = format!("{:?}", { deque_text_a_len_2076(&p0) }); r });
    t.one("c0::deque_pair_a_len_here_2084", || { let r = format!("{:?}", { deque_pair_a_len_here_2084(1) }); r });
    t.one("c0::deque_i32_a_front_in_2092", || { let mut p0: Holder<VecDeque<i32>> = Holder { id: 7, x: VecDeque::from(vec![3, 1, 2, 1]), name: "h".to_string() }; let r = format!("{:?}", { deque_i32_a_front_in_2092(&p0) }); r });
    t.one("c0::deque_f64_a_get_2_2100", || { let mut p0: VecDeque<f64> = VecDeque::from(vec![3.5, 1.0, 2.25, 1.0]); let r = format!("{:?}", { deque_f64_a_get_2_2100(&p0) }); r });
    t.one("c0::deque_i32_a_1_2108", || { let mut p0: VecDeque<i32> = VecDeque::from(vec![3, 1, 2, 1]); let r = format!("{:?}", { deque_i32_a_1_2108(&p0) }); r });
    t.one("c0::deque_kind_a_iter_map_x_k_collect_vec_2116", || { let mut p0: VecDeque<Kind> = VecDeque::from(vec![Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]); let r = format!("{:?}", { deque_kind_a_iter_map_x_k_collect_vec_2116(&p0) }); r });
    t.one("c0::deque_tup_a_iter_rev_next_2124", || { let mut p0: VecDeque<(i32, String)> = VecDeque::from(vec![(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]); let r = format!("{:?}", { deque_tup_a_iter_rev_next_2124(&p0) }); r });
    t.one("c0::deque_string_a_is_empty_here_2132", || { let r = format!("{:?}", { deque_string_a_is_empty_here_2132(1) }); r });
    t.one("c0::deque_kind_a_is_empty_in_2140", || { let mut p0: Holder<VecDeque<Kind>> = Holder { id: 7, x: VecDeque::from(vec![Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]), name: "h".to_string() }; let r = format!("{:?}", { deque_kind_a_is_empty_in_2140(&p0) }); r });
    t.one("c0::deque_opt_a_range_1_3_count_2148", || { let mut p0: VecDeque<Option<String>> = VecDeque::from(vec![Some("c".to_string()), None, Some("b".to_string()), None]); let r = format!("{:?}", { deque_opt_a_range_1_3_count_2148(&p0) }); r });
    t.one("c0::deque_tup_a_contains_2_here_2156", || { let r = format!("{:?}", { deque_tup_a_contains_2_here_2156(1) }); r });
    t.one("c0::deque_arr_a_clone_in_2164", || { let mut p0: Holder<VecDeque<[u8; 2]>> = Holder { id: 7, x: VecDeque::from(vec![[3, 1], [1, 0], [2, 9], [1, 0]]), name: "h".to_string() }; let r = format!("{:?}", { deque_arr_a_clone_in_2164(&p0) }); r });
    t.one("c0::deque_u8_a_iter_cloned_collect_vec_here_2172", || { let r = format!("{:?}", { deque_u8_a_iter_cloned_collect_vec_here_2172(1) }); r });
    t.one("c0::deque_f64_a_iter_cloned_collect_vec_in_2180", || { let mut p0: Holder<VecDeque<f64>> = Holder { id: 7, x: VecDeque::from(vec![3.5, 1.0, 2.25, 1.0]), name: "h".to_string() }; let r = format!("{:?}", { deque_f64_a_iter_cloned_collect_vec_in_2180(&p0) }); r });
    t.one("c0::deque_own_let_mut_n_0_for_x_in_a_n_n_2_2188", || { let mut p0: VecDeque<Own> = VecDeque::from(vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]); let r = format!("{:?}", { deque_own_let_mut_n_0_for_x_in_a_n_n_2_2188(&p0) }); r });
    t.one("c0::deque_f64_a_push_back_2_in_2197", || { let mut p0: Holder<VecDeque<f64>> = Holder { id: 7, x: VecDeque::from(vec![3.5, 1.0, 2.25, 1.0]), name: "h".to_string() }; let r = format!("{:?}", { deque_f64_a_push_back_2_in_2197(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::deque_boxed_a_pop_front_2205", || { let mut p0: VecDeque<Box<Own>> = VecDeque::from(vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]); let r = format!("{:?}", { deque_boxed_a_pop_front_2205(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::deque_own_a_pop_back_here_2213", || { let r = format!("{:?}", { deque_own_a_pop_back_here_2213(1) }); r });
    t.one("c0::deque_pair_a_insert_1_0_2221", || { let mut p0: VecDeque<Pair> = VecDeque::from(vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]); let r = format!("{:?}", { deque_pair_a_insert_1_0_2221(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::deque_boxed_a_remove_1_in_2229", || { let mut p0: Holder<VecDeque<Box<Own>>> = Holder { id: 7, x: VecDeque::from(vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]), name: "h".to_string() }; let r = format!("{:?}", { deque_boxed_a_remove_1_in_2229(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::deque_text_a_clear_2237", || { let mut p0: VecDeque<&'static str> = VecDeque::from(vec!["cc", "a", "bé", "a"]); let r = format!("{:?}", { deque_text_a_clear_2237(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::deque_pair_a_truncate_1_here_2245", || { let r = format!("{:?}", { deque_pair_a_truncate_1_here_2245(1) }); r });
    t.one("c0::deque_boxed_a_retain_x_p_in_2253", || { let mut p0: Holder<VecDeque<Box<Own>>> = Holder { id: 7, x: VecDeque::from(vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]), name: "h".to_string() }; let r = format!("{:?}", { deque_boxed_a_retain_x_p_in_2253(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::deque_text_a_swap_0_3_2261", || { let mut p0: VecDeque<&'static str> = VecDeque::from(vec!["cc", "a", "bé", "a"]); let r = format!("{:?}", { deque_text_a_swap_0_3_2261(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::deque_pair_a_0_2_here_2269", || { let r = format!("{:?}", { deque_pair_a_0_2_here_2269(1) }); r });
    t.one("c0::deque_i32_a_extend_0_1_2277", || { let mut p0: VecDeque<i32> = VecDeque::from(vec![3, 1, 2, 1]); let r = format!("{:?}", { deque_i32_a_extend_0_1_2277(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::deque_text_a_drain_2_collect_vec_in_2285", || { let mut p0: Holder<VecDeque<&'static str>> = Holder { id: 7, x: VecDeque::from(vec!["cc", "a", "bé", "a"]), name: "h".to_string() }; let r = format!("{:?}", { deque_text_a_drain_2_collect_vec_in_2285(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::deque_tup_a_append_mut_vecdeque_from_0_2293", || { let mut p0: VecDeque<(i32, String)> = VecDeque::from(vec![(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]); let r = format!("{:?}", { deque_tup_a_append_mut_vecdeque_from_0_2293(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::deque_i32_a_make_contiguous_reverse_here_2301", || { let r = format!("{:?}", { deque_i32_a_make_contiguous_reverse_here_2301(1) }); r });
    t.one("c0::deque_text_if_let_some_x_a_front_mut_x__in_2309", || { let mut p0: Holder<VecDeque<&'static str>> = Holder { id: 7, x: VecDeque::from(vec!["cc", "a", "bé", "a"]), name: "h".to_string() }; let r = format!("{:?}", { deque_text_if_let_some_x_a_front_mut_x__in_2309(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::deque_tup_for_x_in_a_iter_mut_x_1_2317", || { let mut p0: VecDeque<(i32, String)> = VecDeque::from(vec![(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]); let r = format!("{:?}", { deque_tup_for_x_in_a_iter_mut_x_1_2317(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::deque_i32_while_let_some_x_a_pop_front_here_2325", || { let r = format!("{:?}", { deque_i32_while_let_some_x_a_pop_front_here_2325(1) }); r });
    t.one("c0::deque_kind_std_mem_take_mut_a_in_2333", || { let mut p0: Holder<VecDeque<Kind>> = Holder { id: 7, x: VecDeque::from(vec![Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]), name: "h".to_string() }; let r = format!("{:?}", { deque_kind_std_mem_take_mut_a_in_2333(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::deque_opt_a_split_off_1_2341", || { let mut p0: VecDeque<Option<String>> = VecDeque::from(vec![Some("c".to_string()), None, Some("b".to_string()), None]); let r = format!("{:?}", { deque_opt_a_split_off_1_2341(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::deque_own_a_into_iter_collect_vec_2349", || { let r = format!("{:?}", { deque_own_a_into_iter_collect_vec_2349(VecDeque::from(vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")])) }); r });
    t.one("c0::deque_tup_a_into_iter_next_back_2357", || { let r = format!("{:?}", { deque_tup_a_into_iter_next_back_2357(VecDeque::from(vec![(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())])) }); r });
    t.one("c0::deque_string_let_mut_l_vec_for_x_in_a_l_p_here_2365", || { let r = format!("{:?}", { deque_string_let_mut_l_vec_for_x_in_a_l_p_here_2365(1) }); r });
    t.one("c0::opt_pair_a_is_some_in_2373", || { let mut p0: Holder<Option<Pair>> = Holder { id: 7, x: Some(Pair(3, 1)), name: "h".to_string() }; let r = format!("{:?}", { opt_pair_a_is_some_in_2373(&p0) }); r });
    t.one("c0::opt_i32_a_is_none_2381", || { let mut p0: Option<i32> = Some(3); let r = format!("{:?}", { opt_i32_a_is_none_2381(&p0) }); r });
    t.one("c0::opt_text_a_as_ref_map_x_k_here_2389", || { let r = format!("{:?}", { opt_text_a_as_ref_map_x_k_here_2389(1) }); r });
    t.one("c0::opt_pair_a_as_ref_map_or_1_x_k_in_2397", || { let mut p0: Holder<Option<Pair>> = Holder { id: 7, x: Some(Pair(3, 1)), name: "h".to_string() }; let r = format!("{:?}", { opt_pair_a_as_ref_map_or_1_x_k_in_2397(&p0) }); r });
    t.one("c0::opt_i32_a_as_ref_2405", || { let mut p0: Option<i32> = Some(3); let r = format!("{:?}", { opt_i32_a_as_ref_2405(&p0) }); r });
    t.one("c0::opt_kind_a_iter_map_x_k_sum_i64_in_2413", || { let mut p0: Holder<Option<Kind>> = Holder { id: 7, x: Some(Kind::Two(3)), name: "h".to_string() }; let r = format!("{:?}", { opt_kind_a_iter_map_x_k_sum_i64_in_2413(&p0) }); r });
    t.one("c0::opt_opt_a_as_ref_is_some_and_x_p_2421", || { let mut p0: Option<Option<String>> = Some(Some("c".to_string())); let r = format!("{:?}", { opt_opt_a_as_ref_is_some_and_x_p_2421(&p0) }); r });
    t.one("c0::opt_string_a_as_ref_filter_x_let_x_x_p__here_2429", || { let r = format!("{:?}", { opt_string_a_as_ref_filter_x_let_x_x_p__here_2429(1) }); r });
    t.one("c0::opt_kind_a_as_ref_ok_or_none_is_ok_in_2437", || { let mut p0: Holder<Option<Kind>> = Holder { id: 7, x: Some(Kind::Two(3)), name: "h".to_string() }; let r = format!("{:?}", { opt_kind_a_as_ref_ok_or_none_is_ok_in_2437(&p0) }); r });
    t.one("c0::opt_opt_match_a_some_x_k_none_1_2445", || { let mut p0: Option<Option<String>> = Some(Some("c".to_string())); let r = format!("{:?}", { opt_opt_match_a_some_x_k_none_1_2445(&p0) }); r });
    t.one("c0::opt_string_if_let_some_x_a_k_else_1_here_2453", || { let r = format!("{:?}", { opt_string_if_let_some_x_a_k_else_1_here_2453(1) }); r });
    t.one("c0::opt_f64_a_as_ref_zip_some_1_is_some_2461", || { let mut p0: Option<f64> = Some(3.5); let r = format!("{:?}", { opt_f64_a_as_ref_zip_some_1_is_some_2461(&p0) }); r });
    t.one("c0::opt_opt_matches_a_some_x_if_p_in_2469", || { let mut p0: Holder<Option<Option<String>>> = Holder { id: 7, x: Some(Some("c".to_string())), name: "h".to_string() }; let r = format!("{:?}", { opt_opt_matches_a_some_x_if_p_in_2469(&p0) }); r });
    t.one("c0::opt_own_let_some_x_a_else_return_1_k_in_2479", || { let mut p0: Holder<Option<Own>> = Holder { id: 7, x: Some(Own::new(3, "c")), name: "h".to_string() }; let r = format!("{:?}", { opt_own_let_some_x_a_else_return_1_k_in_2479(&p0) }); r });
    t.one("c0::opt_char_a_clone_2489", || { let mut p0: Option<char> = Some('c'); let r = format!("{:?}", { opt_char_a_clone_2489(&p0) }); r });
    t.one("c0::opt_pair_a_clone_unwrap_or_1_2497", || { let mut p0: Option<Pair> = Some(Pair(3, 1)); let r = format!("{:?}", { opt_pair_a_clone_unwrap_or_1_2497(&p0) }); r });
    t.one("c0::opt_tup_a_as_ref_cloned_unwrap_or_el_here_2505", || { let r = format!("{:?}", { opt_tup_a_as_ref_cloned_unwrap_or_el_here_2505(1) }); r });
    t.one("c0::opt_usize_a_clone_unwrap_or_default_in_2513", || { let mut p0: Holder<Option<usize>> = Holder { id: 7, x: Some(3), name: "h".to_string() }; let r = format!("{:?}", { opt_usize_a_clone_unwrap_or_default_in_2513(&p0) }); r });
    t.one("c0::opt_arr_a_map_x_x_2521", || { let mut p0: Option<[u8; 2]> = Some([3, 1]); let r = format!("{:?}", { opt_arr_a_map_x_x_2521(&p0) }); r });
    t.one("c0::opt_list_a_some_0_here_2529", || { let r = format!("{:?}", { opt_list_a_some_0_here_2529(1) }); r });
    t.one("c0::opt_dur_a_as_ref_some_1_2537", || { let mut p0: Option<Duration> = Some(Duration::from_millis(3)); let r = format!("{:?}", { opt_dur_a_as_ref_some_1_2537(&p0) }); r });
    t.one("c0::opt_pair_a_cmp_some_2_in_2545", || { let mut p0: Holder<Option<Pair>> = Holder { id: 7, x: Some(Pair(3, 1)), name: "h".to_string() }; let r = format!("{:?}", { opt_pair_a_cmp_some_2_in_2545(&p0) }); r });
    t.one("c0::opt_opt_a_none_here_2554", || { let r = format!("{:?}", { opt_opt_a_none_here_2554(1) }); r });
    t.one("c0::none_boxed_a_as_ref_map_or_1_x_k_here_2563", || { let r = format!("{:?}", { none_boxed_a_as_ref_map_or_1_x_k_here_2563(1) }); r });
    t.one("c0::none_kind_a_as_ref_filter_x_let_x_x_p__here_2572", || { let r = format!("{:?}", { none_kind_a_as_ref_filter_x_let_x_x_p__here_2572(1) }); r });
    t.one("c0::none_boxed_a_as_ref_zip_some_1_is_some_2581", || { let mut p0: Option<Box<Own>> = None; let r = format!("{:?}", { none_boxed_a_as_ref_zip_some_1_is_some_2581(&p0) }); r });
    t.one("c0::none_list_a_clone_unwrap_or_1_2591", || { let mut p0: Option<Vec<i32>> = None; let r = format!("{:?}", { none_list_a_clone_unwrap_or_1_2591(&p0) }); r });
    t.one("c0::none_usize_a_map_x_x_2599", || { let mut p0: Option<usize> = None; let r = format!("{:?}", { none_usize_a_map_x_x_2599(&p0) }); r });
    t.one("c0::none_boxed_a_none_2607", || { let mut p0: Option<Box<Own>> = None; let r = format!("{:?}", { none_boxed_a_none_2607(&p0) }); r });
    t.one("c0::opt_pair_a_replace_1_2615", || { let mut p0: Option<Pair> = Some(Pair(3, 1)); let r = format!("{:?}", { opt_pair_a_replace_1_2615(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::opt_boxed_a_insert_2_here_2623", || { let r = format!("{:?}", { opt_boxed_a_insert_2_here_2623(1) }); r });
    t.one("c0::opt_text_a_get_or_insert_1_2631", || { let mut p0: Option<&'static str> = Some("cc"); let r = format!("{:?}", { opt_text_a_get_or_insert_1_2631(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::opt_pair_a_get_or_insert_with_1_in_2639", || { let mut p0: Holder<Option<Pair>> = Holder { id: 7, x: Some(Pair(3, 1)), name: "h".to_string() }; let r = format!("{:?}", { opt_pair_a_get_or_insert_with_1_in_2639(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::opt_i32_a_none_2647", || { let mut p0: Option<i32> = Some(3); let r = format!("{:?}", { opt_i32_a_none_2647(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::opt_text_a_some_1_here_2655", || { let r = format!("{:?}", { opt_text_a_some_1_here_2655(1) }); r });
    t.one("c0::opt_pair_if_let_some_x_a_x_2_in_2663", || { let mut p0: Holder<Option<Pair>> = Holder { id: 7, x: Some(Pair(3, 1)), name: "h".to_string() }; let r = format!("{:?}", { opt_pair_if_let_some_x_a_x_2_in_2663(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::opt_i32_if_let_some_x_mut_a_x_2_2671", || { let mut p0: Option<i32> = Some(3); let r = format!("{:?}", { opt_i32_if_let_some_x_mut_a_x_2_2671(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::opt_kind_a_as_mut_map_x_std_mem_repla_2679", || { let mut p0: Option<Kind> = Some(Kind::Two(3)); let r = format!("{:?}", { opt_kind_a_as_mut_map_x_std_mem_repla_2679(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::opt_tup_a_iter_mut_for_each_x_x_1_in_2687", || { let mut p0: Holder<Option<(i32, String)>> = Holder { id: 7, x: Some((3, "c".to_string())), name: "h".to_string() }; let r = format!("{:?}", { opt_tup_a_iter_mut_for_each_x_x_1_in_2687(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::opt_string_match_a_some_x_x_1_none_a_so_2695", || { let mut p0: Option<String> = Some("cc".to_string()); let r = format!("{:?}", { opt_string_match_a_some_x_x_1_none_a_so_2695(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::opt_kind_a_take_map_x_let_x_x_k_unwra_here_2703", || { let r = format!("{:?}", { opt_kind_a_take_map_x_let_x_x_k_unwra_here_2703(1) }); r });
    t.one("c0::opt_tup_a_take_if_x_let_x_x_p_is_som_in_2711", || { let mut p0: Holder<Option<(i32, String)>> = Holder { id: 7, x: Some((3, "c".to_string())), name: "h".to_string() }; let r = format!("{:?}", { opt_tup_a_take_if_x_let_x_x_p_is_som_in_2711(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::opt_string_if_a_is_none_a_some_1_2719", || { let mut p0: Option<String> = Some("cc".to_string()); let r = format!("{:?}", { opt_string_if_a_is_none_a_some_1_2719(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::none_f64_a_replace_1_2728", || { let mut p0: Option<f64> = None; let r = format!("{:?}", { none_f64_a_replace_1_2728(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::none_boxed_a_none_here_2737", || { let r = format!("{:?}", { none_boxed_a_none_here_2737(1) }); r });
    t.one("c0::none_text_if_let_some_x_mut_a_x_2_here_2745", || { let r = format!("{:?}", { none_text_if_let_some_x_mut_a_x_2_here_2745(1) }); r });
    t.one("c0::none_opt_a_take_if_x_let_x_x_p_is_som_2754", || { let mut p0: Option<Option<String>> = None; let r = format!("{:?}", { none_opt_a_take_if_x_let_x_x_p_is_som_2754(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::opt_text_a_unwrap_or_1_2763", || { let r = format!("{:?}", { opt_text_a_unwrap_or_1_2763(Some("cc")) }); r });
    t.one("c0::opt_opt_a_map_x_x_1_2771", || { let r = format!("{:?}", { opt_opt_a_map_x_x_1_2771(Some(Some("c".to_string()))) }); r });
    t.one("c0::opt_text_a_and_then_x_if_let_x_x_p_so_2779", || { let r = format!("{:?}", { opt_text_a_and_then_x_if_let_x_x_p_so_2779(Some("cc")) }); r });
    t.one("c0::opt_opt_a_filter_x_p_here_2787", || { let r = format!("{:?}", { opt_opt_a_filter_x_p_here_2787(1) }); r });
    t.one("c0::opt_text_a_or_else_some_1_2795", || { let r = format!("{:?}", { opt_text_a_or_else_some_1_2795(Some("cc")) }); r });
    t.one("c0::opt_opt_a_xor_none_2803", || { let r = format!("{:?}", { opt_opt_a_xor_none_2803(Some(Some("c".to_string()))) }); r });
    t.one("c0::opt_text_a_ok_or_none_to_string_2811", || { let r = format!("{:?}", { opt_text_a_ok_or_none_to_string_2811(Some("cc")) }); r });
    t.one("c0::opt_opt_a_zip_some_1_2819", || { let r = format!("{:?}", { opt_opt_a_zip_some_1_2819(Some(Some("c".to_string()))) }); r });
    t.one("c0::opt_text_a_is_some_and_x_let_x_x_p_2827", || { let r = format!("{:?}", { opt_text_a_is_some_and_x_let_x_x_p_2827(Some("cc")) }); r });
    t.one("c0::opt_opt_a_is_none_or_x_let_x_x_p_2835", || { let r = format!("{:?}", { opt_opt_a_is_none_or_x_let_x_x_p_2835(Some(Some("c".to_string()))) }); r });
    t.one("c0::opt_own_some_a_here_2843", || { let r = format!("{:?}", { opt_own_some_a_here_2843(1) }); r });
    t.one("c0::opt_tup_match_a_some_x_if_let_x_x_p__here_2851", || { let r = format!("{:?}", { opt_tup_match_a_some_x_if_let_x_x_p__here_2851(1) }); r });
    t.one("c0::opt_own_some_a_flatten_2859", || { let r = format!("{:?}", { opt_own_some_a_flatten_2859(Some(Own::new(3, "c"))) }); r });
    t.one("c0::opt_pair_a_unwrap_or_default_here_2867", || { let r = format!("{:?}", { opt_pair_a_unwrap_or_default_here_2867(1) }); r });
    t.one("c0::opt_bool_a_none_here_2875", || { let r = format!("{:?}", { opt_bool_a_none_here_2875(1) }); r });
    t.one("c0::none_string_a_unwrap_or_else_1_2883", || { let r = format!("{:?}", { none_string_a_unwrap_or_else_1_2883(None) }); r });
    t.one("c0::none_f64_a_filter_x_p_here_2892", || { let r = format!("{:?}", { none_f64_a_filter_x_p_here_2892(1) }); r });
    t.one("c0::none_i32_a_ok_or_none_to_string_2901", || { let r = format!("{:?}", { none_i32_a_ok_or_none_to_string_2901(None) }); r });
    t.one("c0::none_f64_a_is_none_or_x_let_x_x_p_2910", || { let r = format!("{:?}", { none_f64_a_is_none_or_x_let_x_x_p_2910(None) }); r });
    t.one("c0::none_boxed_if_let_some_x_a_return_some__here_2919", || { let r = format!("{:?}", { none_boxed_if_let_some_x_a_return_some__here_2919(1) }); r });
    t.one("c0::none_char_a_none_here_2927", || { let r = format!("{:?}", { none_char_a_none_here_2927(1) }); r });
    t.one("c0::opt_pair_a_unwrap_here_2935", || { let r = format!("{:?}", { opt_pair_a_unwrap_here_2935(1) }); r });
    t.one("c0::opt_string_a_expect_one_2943", || { let r = format!("{:?}", { opt_string_a_expect_one_2943(Some("cc".to_string())) }); r });
    t.one("c0::ok_f64_a_is_ok_here_2951", || { let r = format!("{:?}", { ok_f64_a_is_ok_here_2951(1) }); r });
    t.one("c0::ok_boxed_a_as_ref_map_x_k_unwrap_or_1_here_2959", || { let r = format!("{:?}", { ok_boxed_a_as_ref_map_x_k_unwrap_or_1_here_2959(1) }); r });
    t.one("c0::ok_text_a_as_ref_err_map_e_e_len_here_2967", || { let r = format!("{:?}", { ok_text_a_as_ref_err_map_e_e_len_here_2967(1) }); r });
    t.one("c0::ok_tup_a_as_ref_is_ok_and_x_p_here_2975", || { let r = format!("{:?}", { ok_tup_a_as_ref_is_ok_and_x_p_here_2975(1) }); r });
    t.one("c0::ok_string_if_let_err_e_a_e_len_else_0_here_2983", || { let r = format!("{:?}", { ok_string_if_let_err_e_a_e_len_else_0_here_2983(1) }); r });
    t.one("c0::ok_arr_a_clone_2992", || { let mut p0: Result<[u8; 2], String> = Ok([3, 1]); let r = format!("{:?}", { ok_arr_a_clone_2992(&p0) }); r });
    t.one("c0::ok_pair_a_ok_3000", || { let r = format!("{:?}", { ok_pair_a_ok_3000(Ok(Pair(3, 1))) }); r });
    t.one("c0::ok_string_a_map_err_e_e_len_here_3008", || { let r = format!("{:?}", { ok_string_a_map_err_e_e_len_here_3008(1) }); r });
    t.one("c0::ok_tup_a_unwrap_or_1_here_3016", || { let r = format!("{:?}", { ok_tup_a_unwrap_or_1_here_3016(1) }); r });
    t.one("c0::ok_text_a_map_or_else_e_e_len_as_i64_3024", || { let r = format!("{:?}", { ok_text_a_map_or_else_e_e_len_as_i64_3024(Ok("cc")) }); r });
    t.one("c0::ok_opt_ok_a_3032", || { let r = format!("{:?}", { ok_opt_ok_a_3032(Ok(Some("c".to_string()))) }); r });
    t.one("c0::ok_kind_let_x_a_map_err_e_e_ok_x_3040", || { let r = format!("{:?}", { ok_kind_let_x_a_map_err_e_e_ok_x_3040(Ok(Kind::Two(3))) }); r });
    t.one("c0::ok_boxed_a_inspect_err_e_let___e_len_here_3048", || { let r = format!("{:?}", { ok_boxed_a_inspect_err_e_let___e_len_here_3048(1) }); r });
    t.one("c0::err_text_a_is_ok_3056", || { let mut p0: Result<&'static str, String> = Err("bad".to_string()); let r = format!("{:?}", { err_text_a_is_ok_3056(&p0) }); r });
    t.one("c0::err_tup_a_as_ref_map_x_k_unwrap_or_1_3064", || { let mut p0: Result<(i32, String), String> = Err("bad".to_string()); let r = format!("{:?}", { err_tup_a_as_ref_map_x_k_unwrap_or_1_3064(&p0) }); r });
    t.one("c0::err_string_a_as_ref_err_map_e_e_len_3072", || { let mut p0: Result<String, String> = Err("bad".to_string()); let r = format!("{:?}", { err_string_a_as_ref_err_map_e_e_len_3072(&p0) }); r });
    t.one("c0::err_f64_a_as_ref_is_ok_and_x_p_3080", || { let mut p0: Result<f64, String> = Err("bad".to_string()); let r = format!("{:?}", { err_f64_a_as_ref_is_ok_and_x_p_3080(&p0) }); r });
    t.one("c0::err_boxed_if_let_err_e_a_e_len_else_0_3088", || { let mut p0: Result<Box<Own>, String> = Err("bad".to_string()); let r = format!("{:?}", { err_boxed_if_let_err_e_a_e_len_else_0_3088(&p0) }); r });
    t.one("c0::err_dur_a_clone_here_3097", || { let r = format!("{:?}", { err_dur_a_clone_here_3097(1) }); r });
    t.one("c0::err_kind_a_ok_3105", || { let r = format!("{:?}", { err_kind_a_ok_3105(Err("bad".to_string())) }); r });
    t.one("c0::err_boxed_a_map_err_e_e_len_here_3113", || { let r = format!("{:?}", { err_boxed_a_map_err_e_e_len_here_3113(1) }); r });
    t.one("c0::err_f64_a_unwrap_or_1_here_3121", || { let r = format!("{:?}", { err_f64_a_unwrap_or_1_here_3121(1) }); r });
    t.one("c0::err_string_a_map_or_else_e_e_len_as_i64_3129", || { let r = format!("{:?}", { err_string_a_map_or_else_e_e_len_as_i64_3129(Err("bad".to_string())) }); r });
    t.one("c0::err_tup_ok_a_3137", || { let r = format!("{:?}", { err_tup_ok_a_3137(Err("bad".to_string())) }); r });
    t.one("c0::err_own_let_x_a_map_err_e_e_ok_x_3145", || { let r = format!("{:?}", { err_own_let_x_a_map_err_e_e_ok_x_3145(Err("bad".to_string())) }); r });
    t.one("c0::err_opt_a_inspect_err_e_let___e_len_3153", || { let r = format!("{:?}", { err_opt_a_inspect_err_e_let___e_len_3153(Err("bad".to_string())) }); r });
    t.one("c0::ok_string_a_unwrap_here_3161", || { let r = format!("{:?}", { ok_string_a_unwrap_here_3161(1) }); r });
    t.one("c0::ok_tup_a_expect_one_3169", || { let r = format!("{:?}", { ok_tup_a_expect_one_3169(Ok((3, "c".to_string()))) }); r });
    t.one("c0::err_string_a_expect_err_one_here_3177", || { let r = format!("{:?}", { err_string_a_expect_err_one_here_3177(1) }); r });
    t.one("c0::ok_f64_if_let_ok_x_a_x_1_in_3185", || { let mut p0: Holder<Result<f64, String>> = Holder { id: 7, x: Ok(3.5), name: "h".to_string() }; let r = format!("{:?}", { ok_f64_if_let_ok_x_a_x_1_in_3185(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::ok_boxed_a_err_x_into_3193", || { let mut p0: Result<Box<Own>, String> = Ok(Box::new(Own::new(3, "c"))); let r = format!("{:?}", { ok_boxed_a_err_x_into_3193(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::ok_own_a_as_mut_map_x_x_2_is_ok_3201", || { let mut p0: Result<Own, String> = Ok(Own::new(3, "c")); let r = format!("{:?}", { ok_own_a_as_mut_map_x_x_2_is_ok_3201(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::ok_f64_if_let_err_e_a_e_push_here_3210", || { let r = format!("{:?}", { ok_f64_if_let_err_e_a_e_push_here_3210(1) }); r });
}
