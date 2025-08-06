//use clap::Arg;
use clap::Parser;
use std::collections::HashMap;

#[derive(Debug, Parser)]
struct Args {
    #[arg(long, default_value_t = 0)]
    rock: i16,
}

fn main() {
    let mut rock_types = HashMap::new();
    rock_types.insert(1700, "C-Type");
    rock_types.insert(1900, "E-Type");
    rock_types.insert(1660, "I-Type");
    rock_types.insert(1850, "M-Type");
    rock_types.insert(1750, "P-Type");
    rock_types.insert(1870, "Q-Type");
    rock_types.insert(1720, "S-Type");
    let args = Args::parse();
    let value: i16 = args.rock;
    let mut found = false;
    for (&number, &name) in &rock_types {
        if value % number == 0 {
            println!("Possible match: {}", name);
            found = true;
        }
    }
    if !found {
        println!("Cannot find a match, possibly wreckage");
    }
}
