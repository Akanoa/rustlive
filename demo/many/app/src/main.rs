fn main() {
    // Like a server: one answer that fails does not end it.
    loop { if let Ok(t) = std::panic::catch_unwind(|| app::text(7)) { println!("{t}"); } std::thread::sleep(std::time::Duration::from_millis(5)); }
}
