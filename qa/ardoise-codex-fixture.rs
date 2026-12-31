// Local synthetic CLI: no tools, accounts, API, or network.
use std::io::{self, Read};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--fixture-fail") {
        std::process::exit(17);
    }
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).expect("fixture stdin");
    println!("FAKE_ARGS={}", args.join("|"));
    println!("FAKE_STDIN={}", input.trim_end());
}
