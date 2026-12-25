fn main() {
    loop { println!("{}", app::text(7)); std::thread::sleep(std::time::Duration::from_millis(5)); }
}
