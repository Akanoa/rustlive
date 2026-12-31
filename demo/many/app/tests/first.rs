//! A program of its own: nothing of `goods` has run when the first function here is called with a value of it.
#[test]
fn nobody_was_there_yet() {
    let c = goods::Config { currency: "$".into(), digits: 1 };
    assert_eq!(app::changed(c), goods::Config { currency: "$x".into(), digits: 2 });
}
/// A test may call cargo itself, for an example of the project, say. That is no business of ours.
#[test]
fn cargo_is_as_always() {
    assert_eq!(std::env::var_os("RUSTC_WORKSPACE_WRAPPER"), None);
    assert!(!std::env::var("CARGO_TARGET_DIR").unwrap_or_default().contains("rustlive"));
}
