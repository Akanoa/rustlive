use std::borrow::Cow;
use std::sync::Arc;
// Parts of what a `Box` holds.
pub struct R1 { pub d: Option<Cow<'static, str>>, pub n: usize }
pub struct R2 { pub d: Option<String>, pub s: Option<Arc<dyn std::error::Error + Send + Sync>> }
pub struct R3 { pub d: Option<String>, pub n: usize }
pub struct A { pub r: R1 }
pub struct B { pub r: Box<R1> }
pub struct C { pub r: R2 }
pub struct D { pub r: Box<R3> }
pub fn a(x: &mut A) { x.r.d = Some(Cow::Borrowed("a")); }
pub fn b(x: &mut B) { x.r.d = Some(Cow::Borrowed("a")); }
pub fn c(x: &mut C) { x.r.d = Some("a".to_string()); }
pub fn d(x: &mut D) { x.r.d = Some("a".to_string()); }
pub fn e(x: &mut D) { x.r.n = 2; x.r.d = Some("a".to_string()); }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn ta() { let mut x = A { r: R1 { d: None, n: 0 } }; a(&mut x); assert_eq!(x.r.d.as_deref(), Some("a")); }
    #[test] fn tb() { let mut x = B { r: Box::new(R1 { d: None, n: 0 }) }; b(&mut x); assert_eq!(x.r.d.as_deref(), Some("a")); }
    #[test] fn tc() { let mut x = C { r: R2 { d: None, s: None } }; c(&mut x); assert_eq!(x.r.d.as_deref(), Some("a")); }
    #[test] fn td() { let mut x = D { r: Box::new(R3 { d: None, n: 0 }) }; d(&mut x); assert_eq!(x.r.d.as_deref(), Some("a")); }
    #[test] fn te() { let mut x = D { r: Box::new(R3 { d: None, n: 0 }) }; e(&mut x); assert_eq!(x.r.d.as_deref(), Some("a")); assert_eq!(x.r.n, 2); }
}
