#![allow(warnings)]
use crate::kinds::*;
pub fn float_f32_a_trunc_9703(a: f32, b: f32) -> f32 { a.trunc() }
pub fn float_f32_a_recip_9711(a: f32, b: f32) -> f32 { a.recip() }
pub fn float_f32_a_min_b_9719(a: f32, b: f32) -> f32 { a.min(b) }
pub fn float_f32_a_rem_euclid_b_9727(a: f32, b: f32) -> f32 { a.rem_euclid(b) }
pub fn float_f32_a_is_sign_negative_9735(a: f32, b: f32) -> bool { a.is_sign_negative() }
pub fn float_f32_a_to_string_9743(a: f32, b: f32) -> String { a.to_string() }
pub fn float_f32_a_as_i64_as_n_9751(a: f32, b: f32) -> f32 { a as i64 as f32 }
pub fn float_f32_a_b_9759(a: f32, b: f32) -> bool { a == b }
pub fn float_f32_n_epsilon_9767(a: f32, b: f32) -> f32 { f32::EPSILON }
pub fn float_f32_a_100_0_round_100_0_9775(a: f32, b: f32) -> f32 { (a * 100.0).round() / 100.0 }
pub fn float_f32_a_b_1_0_iter_sum_n_3_0_9783(a: f32, b: f32) -> f32 { [a, b, 1.0].iter().sum::<f32>() / 3.0 }
pub fn float_f32_let_mut_v_vec_a_b_1_0_v_sort_9791(a: f32, b: f32) -> Vec<f32> { { let mut v = vec![a, b, 1.0]; v.sort_by(|x, y| y.total_cmp(x)); v } }
pub fn float_f32_0_3_map_i_i_as_n_a_collect_v_9799(a: f32, b: f32) -> Vec<f32> { (0..3).map(|i| i as f32 * a).collect::<Vec<f32>>() }
pub fn dur_a_subsec_millis_9807(a: Duration) -> u32 { a.subsec_millis() }
pub fn dur_a_a_iter_sum_duration_9815(a: Duration) -> Duration { [a, a].iter().sum::<Duration>() }
pub fn pathb_a_file_name_map_n_n_to_strin_9823(a: &PathBuf) -> Option<String> { a.file_name().map(|n| n.to_string_lossy().into_owned()) }
pub fn pathb_a_extension_and_then_e_e_to__9831<'a>(a: &'a PathBuf) -> Option<&'a str> { a.extension().and_then(|e| e.to_str()) }
pub fn pathb_a_display_to_string_9839(a: &PathBuf) -> String { a.display().to_string() }
pub fn pathb_a_ends_with_c_rs_9847(a: &PathBuf) -> bool { a.ends_with("c.rs") }
pub fn pathb_a_exists_9855(a: &PathBuf) -> bool { a.exists() }
pub fn pathb_a_iter_count_9863(a: &PathBuf) -> usize { a.iter().count() }
pub fn pathm_a_a_join_q_9872(a: &mut PathBuf) { *a = a.join("q"); }
pub fn own_s_s_as_str_9880<'a>(s: &'a Own) -> &'a str { s.s.as_str() }
pub fn own_s_own_new_4_9888(s: &Own) -> bool { s < &Own::new(4, "") }
pub fn own_s_clone_iter_map_own_twice_s_9896(s: &Own) -> i64 { [s.clone()].iter().map(Own::twice).sum::<i64>() }
pub fn own_let_own_n_s_s_n_s_len_as_i64_9904(s: &mut Own) { { let Own { n, s } = s; *n = s.len() as i64; s.push('!'); } }
pub fn own_let_t_mut_s_t_n_5_t_s_push_s_9912(s: &mut Own) -> usize { { let t = &mut *s; t.n = 5; t.s.push_str("t"); t.len() } }
pub fn own_rc_new_s_9920(s: Own) -> Rc<Own> { Rc::new(s) }
pub fn own_if_let_kind_two_n_k_some_n_e_9928(k: &Kind) -> Option<i32> { if let Kind::Two(n) = k { Some(*n) } else { None } }
pub fn own_use_kind_match_k_one_1_two_2_9936(k: &Kind) -> i32 { { use Kind::*; match k { One => 1, Two(..) => 2, Named { .. } => 3 } } }
pub fn own_match_std_mem_take_mut_k_kin_9944(k: &mut Kind) -> i32 { match std::mem::take(&mut *k) { Kind::Two(n) => { *k = Kind::Two(n + 1); n } _ => 0 } }
pub fn hold_h_x_s_len_9952(h: &Holder<Own>) -> usize { h.x.s.len() }
pub fn holdm_h_x_s_push_str_h_name_9961(h: &mut Holder<Own>) { h.x.s.push_str(&h.name); }
pub fn fun_l_iter_map_f_collect_9969(l: &[Own], f: impl Fn(&Own) -> i64) -> Vec<i64> { l.iter().map(f).collect() }
pub fn fun_s_into_len_9977(s: impl Into<String>) -> usize { s.into().len() }
pub fn fun_box_new_0_n_filter_x_x_2_0_9985(n: i32) -> Box<dyn Iterator<Item = i32>> { Box::new((0..n).filter(|x| x % 2 == 0)) }
pub fn run(t: &mut Told) {
    t.one("c3::float_f32_a_trunc_9703", || { let r = format!("{:?}", { float_f32_a_trunc_9703(2.75, 0.5) }); r });
    t.one("c3::float_f32_a_recip_9711", || { let r = format!("{:?}", { float_f32_a_recip_9711(2.75, 0.5) }); r });
    t.one("c3::float_f32_a_min_b_9719", || { let r = format!("{:?}", { float_f32_a_min_b_9719(2.75, 0.5) }); r });
    t.one("c3::float_f32_a_rem_euclid_b_9727", || { let r = format!("{:?}", { float_f32_a_rem_euclid_b_9727(2.75, 0.5) }); r });
    t.one("c3::float_f32_a_is_sign_negative_9735", || { let r = format!("{:?}", { float_f32_a_is_sign_negative_9735(2.75, 0.5) }); r });
    t.one("c3::float_f32_a_to_string_9743", || { let r = format!("{:?}", { float_f32_a_to_string_9743(2.75, 0.5) }); r });
    t.one("c3::float_f32_a_as_i64_as_n_9751", || { let r = format!("{:?}", { float_f32_a_as_i64_as_n_9751(2.75, 0.5) }); r });
    t.one("c3::float_f32_a_b_9759", || { let r = format!("{:?}", { float_f32_a_b_9759(2.75, 0.5) }); r });
    t.one("c3::float_f32_n_epsilon_9767", || { let r = format!("{:?}", { float_f32_n_epsilon_9767(2.75, 0.5) }); r });
    t.one("c3::float_f32_a_100_0_round_100_0_9775", || { let r = format!("{:?}", { float_f32_a_100_0_round_100_0_9775(2.75, 0.5) }); r });
    t.one("c3::float_f32_a_b_1_0_iter_sum_n_3_0_9783", || { let r = format!("{:?}", { float_f32_a_b_1_0_iter_sum_n_3_0_9783(2.75, 0.5) }); r });
    t.one("c3::float_f32_let_mut_v_vec_a_b_1_0_v_sort_9791", || { let r = format!("{:?}", { float_f32_let_mut_v_vec_a_b_1_0_v_sort_9791(2.75, 0.5) }); r });
    t.one("c3::float_f32_0_3_map_i_i_as_n_a_collect_v_9799", || { let r = format!("{:?}", { float_f32_0_3_map_i_i_as_n_a_collect_v_9799(2.75, 0.5) }); r });
    t.one("c3::dur_a_subsec_millis_9807", || { let r = format!("{:?}", { dur_a_subsec_millis_9807(Duration::from_millis(1500)) }); r });
    t.one("c3::dur_a_a_iter_sum_duration_9815", || { let r = format!("{:?}", { dur_a_a_iter_sum_duration_9815(Duration::from_millis(1500)) }); r });
    t.one("c3::pathb_a_file_name_map_n_n_to_strin_9823", || { let mut p0: PathBuf = PathBuf::from("/a/b/c.rs"); let r = format!("{:?}", { pathb_a_file_name_map_n_n_to_strin_9823(&p0) }); r });
    t.one("c3::pathb_a_extension_and_then_e_e_to__9831", || { let mut p0: PathBuf = PathBuf::from("/a/b/c.rs"); let r = format!("{:?}", { pathb_a_extension_and_then_e_e_to__9831(&p0) }); r });
    t.one("c3::pathb_a_display_to_string_9839", || { let mut p0: PathBuf = PathBuf::from("/a/b/c.rs"); let r = format!("{:?}", { pathb_a_display_to_string_9839(&p0) }); r });
    t.one("c3::pathb_a_ends_with_c_rs_9847", || { let mut p0: PathBuf = PathBuf::from("/a/b/c.rs"); let r = format!("{:?}", { pathb_a_ends_with_c_rs_9847(&p0) }); r });
    t.one("c3::pathb_a_exists_9855", || { let mut p0: PathBuf = PathBuf::from("/a/b/c.rs"); let r = format!("{:?}", { pathb_a_exists_9855(&p0) }); r });
    t.one("c3::pathb_a_iter_count_9863", || { let mut p0: PathBuf = PathBuf::from("/a/b/c.rs"); let r = format!("{:?}", { pathb_a_iter_count_9863(&p0) }); r });
    t.one("c3::pathm_a_a_join_q_9872", || { let mut p0: PathBuf = PathBuf::from("/a/b/c.rs"); let r = format!("{:?}", { pathm_a_a_join_q_9872(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c3::own_s_s_as_str_9880", || { let mut p0: Own = Own::new(3, "abc"); let r = format!("{:?}", { own_s_s_as_str_9880(&p0) }); r });
    t.one("c3::own_s_own_new_4_9888", || { let mut p0: Own = Own::new(3, "abc"); let r = format!("{:?}", { own_s_own_new_4_9888(&p0) }); r });
    t.one("c3::own_s_clone_iter_map_own_twice_s_9896", || { let mut p0: Own = Own::new(3, "abc"); let r = format!("{:?}", { own_s_clone_iter_map_own_twice_s_9896(&p0) }); r });
    t.one("c3::own_let_own_n_s_s_n_s_len_as_i64_9904", || { let mut p0: Own = Own::new(3, "abc"); let r = format!("{:?}", { own_let_own_n_s_s_n_s_len_as_i64_9904(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c3::own_let_t_mut_s_t_n_5_t_s_push_s_9912", || { let mut p0: Own = Own::new(3, "abc"); let r = format!("{:?}", { own_let_t_mut_s_t_n_5_t_s_push_s_9912(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c3::own_rc_new_s_9920", || { let r = format!("{:?}", { own_rc_new_s_9920(Own::new(3, "abc")) }); r });
    t.one("c3::own_if_let_kind_two_n_k_some_n_e_9928", || { let mut p0: Kind = Kind::Named { a: 2, b: "bb".to_string() }; let r = format!("{:?}", { own_if_let_kind_two_n_k_some_n_e_9928(&p0) }); r });
    t.one("c3::own_use_kind_match_k_one_1_two_2_9936", || { let mut p0: Kind = Kind::Named { a: 2, b: "bb".to_string() }; let r = format!("{:?}", { own_use_kind_match_k_one_1_two_2_9936(&p0) }); r });
    t.one("c3::own_match_std_mem_take_mut_k_kin_9944", || { let mut p0: Kind = Kind::Two(4); let r = format!("{:?}", { own_match_std_mem_take_mut_k_kin_9944(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c3::hold_h_x_s_len_9952", || { let mut p0: Holder<Own> = Holder { id: 1, x: Own::new(3, "abc"), name: "nm".to_string() }; let r = format!("{:?}", { hold_h_x_s_len_9952(&p0) }); r });
    t.one("c3::holdm_h_x_s_push_str_h_name_9961", || { let mut p0: Holder<Own> = Holder { id: 1, x: Own::new(3, "abc"), name: "nm".to_string() }; let r = format!("{:?}", { holdm_h_x_s_push_str_h_name_9961(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c3::fun_l_iter_map_f_collect_9969", || { let r = format!("{:?}", { fun_l_iter_map_f_collect_9969(&[Own::new(1, "a"), Own::new(2, "b")], |x| x.n * 2) }); r });
    t.one("c3::fun_s_into_len_9977", || { let r = format!("{:?}", { fun_s_into_len_9977("abc") }); r });
    t.one("c3::fun_box_new_0_n_filter_x_x_2_0_9985", || { let r = format!("{:?}", { fun_box_new_0_n_filter_x_x_2_0_9985(5).collect::<Vec<_>>() }); r });
}
