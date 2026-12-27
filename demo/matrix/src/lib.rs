pub mod kinds;
pub mod c0;
pub mod c1;
pub mod c2;
pub mod c3;
pub mod g0;
pub fn all(t: &mut kinds::Told) { c0::run(t); c1::run(t); c2::run(t); c3::run(t); g0::run(t); }
