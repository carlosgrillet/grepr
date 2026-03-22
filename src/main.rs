use std::env;
use std::error::Error;
use std::fs;
use std::io;
use std::process;

use grepr::{Config, run, search};

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        eprintln!("{err}");
        process::exit(1)
    });

    if let Err(e) = run(config) {
        eprintln!("{e}");
        process::exit(1)
    }
}
