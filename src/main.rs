use std::env;

fn main() {
    println!("fileuniquer");
    fileuniquer::main::start(env::args().collect());
}
