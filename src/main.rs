mod validation;

use colored::Colorize;
use validation::{read_input, validate};

fn main() {
    let mut text = String::new();
    loop {
        println!("Введите IP:PORT (или exit):");
        if let Err(err) = read_input(&mut text) {
            println!("{}", format!("{}", err).red());
            text.clear();
            continue;
        };
        if text.trim() != "exit" && text.trim() != "quit" {
            match validate(&text) {
                Ok(addr) => println!("{} (порт: {})", format!("{}", addr).green(), addr.port()),
                Err(err) => println!("{}", format!("{}", err).red()),
            }
            text.clear();
        } else {
            break println!("Программа завершена");
        }
    }
}
