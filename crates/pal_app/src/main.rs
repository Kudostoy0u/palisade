//! The program itself: everything is in the library, so that tests and examples can use it too.
fn main() { std::process::exit(pal_app::run(std::env::args().skip(1).collect())) }
