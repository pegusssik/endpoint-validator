mod server;
mod validation;

use colored::Colorize;
use server::run_server;
use std::env::args;
use validation::{read_input, validate};

fn main() {
    let args = args().collect::<Vec<String>>();

    if args.len() == 1 {
        let mut text = String::new();
        loop {
            println!("Input IP:PORT (or exit):");
            if let Err(err) = read_input(&mut text) {
                println!("{}", format!("{}", err).red());
                text.clear();
                continue;
            };
            if text.trim() != "exit" && text.trim() != "quit" {
                match validate(&text) {
                    Ok(addr) => println!("{} (port: {})", format!("{}", addr).green(), addr.port()),
                    Err(err) => println!("{}", format!("{}", err).red()),
                }
                text.clear();
            } else {
                break println!("Program is finished...");
            }
        }
    } else if args.len() == 3 && args[1] == "--server" {
        match validate(&args[2]) {
            Ok(socket) => {
                if let Err(err) = run_server(socket) {
                    eprintln!("Err: {}", err)
                }
            }
            Err(err) => eprintln!("Err: {}", err),
        }
    } else {
        println!(
            "{}",
            "Usage: epvalid [--server <IP:PORT>]".to_string().yellow()
        );
    }
}
