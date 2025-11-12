mod brute_force;

use std::{env::args, fs::File, process::exit};
use crate::brute_force::{MAX_PASSWORD_LENGTH, get_password_for_archive};

fn main() {

    let mut args = args();
    let executeable = args.next().unwrap();

    if args.len() < 1 {
        println!("\nNot enough arguments, try: '{} --help'.\n", executeable);
        exit(6);
    }

    let mut max_length: usize = MAX_PASSWORD_LENGTH;
    let mut filename: String = String::new();

    while let Some(arg) = args.next() {

        match arg[..].to_lowercase().as_str() {

            "-h" | "--help" => {
                print_usage(&executeable);
            },

            "-l" | "--length" => {
                let next_arg = args.next().unwrap();
                max_length = next_arg.parse::<usize>().unwrap_or(MAX_PASSWORD_LENGTH);
            },

            "-V" | "--version" => {
                let version = env!("CARGO_PKG_VERSION");
                println!("\n{} v{}\nUsage:\n", executeable, version);
                exit(0);
            },

            _ => {
                if arg.starts_with('-') {
                    eprintln!("\nUnkown argument: {}, try '{} --help'.\n", arg, executeable);
                    exit(10);
                } else {
                    filename = arg.to_string();
                }
            }

        }

    }


    if !file_exist(filename.as_str()) {
        eprintln!("\nThe file '{}' didn't exist.\n", filename);
        exit(8);
    }

    println!(
        "\nStart password search for {} (max. password length = {}).",
        filename,
        max_length
    );
    get_password_for_archive(filename, max_length);

    exit(0);
}

fn print_usage(executeable: &str) {
    let version = env!("CARGO_PKG_VERSION");
    println!("\n{} v{}\nUsage:\n", executeable, version);
    println!("{} <OPTIONS> [ARCHIVE_NAME]\n", executeable);
    println!("Options:\n--------");
    println!("-h    \t--help      \tshow this help");
    println!("-l [#]\t--length <#>\t# = maximal password length");
    println!("-V    \t--version   \tshow program version");
    println!();
    exit(0);
}

fn file_exist(filename: &str) -> bool {
    File::open(filename).is_ok()
}
