mod eip55;
mod keccak;

use std::env;
use std::process;

fn usage() -> &'static str {
    "usage: checksum <0x-address>"
}

fn main() {
    let mut args = env::args().skip(1);
    let first = args.next();
    let input = match first.as_deref() {
        Some("checksum") => args.next(),
        Some("-h") | Some("--help") => {
            println!("{}", usage());
            return;
        }
        Some(value) => Some(value.to_string()),
        None => None,
    };

    let Some(address) = input else {
        eprintln!("{}", usage());
        process::exit(2);
    };

    match eip55::checksum(&address) {
        Ok(result) => println!("{result}"),
        Err(error) => {
            eprintln!("error: {error}");
            process::exit(1);
        }
    }
}
