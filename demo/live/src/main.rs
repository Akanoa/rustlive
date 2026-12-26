fn main() {
    // Like a server: a call that fails is not the end of it.
    loop { println!("{}", std::panic::catch_unwind(|| live::text(7)).unwrap_or("failed".into())); std::thread::sleep(std::time::Duration::from_millis(5)); }
}
