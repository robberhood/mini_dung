fn main() {
    if let Err(error) = test_mod_mini_dungeon::cli::run() {
        eprintln!("I/O error: {error}");
        std::process::exit(1);
    }
}
