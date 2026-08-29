mod portfolio;

use portfolio::Portfolio;
use std::io;

fn main() {

    let mut portfolio = Portfolio::new();
    portfolio.save_to_file();

    loop {

        let mut input = String::new();

        println!("Enter command: ");

        io::stdin()
            .read_line(&mut input)
            .expect("failed to read input");

        let parts: Vec<&str> =
            input.trim()
                .split_whitespace()
                .collect();
        
        if parts.is_empty() {
            continue;
        }
        let command = parts[0].to_lowercase();
        match command.as_str() {
            "find" => {

                if parts.len() != 2 {
                    println!("Usage: find <coin>");
                    continue;
                }

                let coin_name = parts[1].to_uppercase();

                portfolio.find_coin(&coin_name);
            }
            "add" => {
                if parts.len() != 3 {
                    println!("usage: add <coin> <amount>");
                    continue;
                }
                let name = parts[1].to_uppercase();

                let amount: f64 = match parts[2].parse() {
                    Ok(value) => value,
                    Err(_) => {
                        println!("invalid amount");
                        continue;
                    }
                };

                portfolio.add_coin(name, amount);
                portfolio.save_to_file();
                println!("coin Added");
            }
            "list" => {
                if parts.len() != 1 {
                    println!("Usage: list");
                    continue;
                }

                portfolio.list_coins();
            }
            "remove" => {
                if parts.len() != 3 {
                    println!("usage: remove <coin> <amount>");
                    continue;
                }

                let amount: f64 = match parts[2].parse() {
                    Ok(value) => value,
                    Err(_) => {
                        println!("invalid amount");
                        continue;
                    }
                };
                let coin_name = parts[1].to_uppercase();

                portfolio.remove_coin(&coin_name, amount);
                portfolio.save_to_file();
            }
            "exit" => {
                if parts.len() != 1 {
                    println!("Usage: exit");
                    continue;
                }

                println!("Goodbye!");
                break;
            }
            "total" => {
                if parts.len() != 1 {
                    println!("Usage: total");
                    continue;
                }

                println!("Total Holdings: {}", portfolio.total_amount());
            }
            "help" => {
                println!("Available Commands:");
                println!(" ");
                println!("add <coin> <amount>");
                println!("remove <coin> <amount>");
                println!("update <coin> <amount>");
                println!("find <coin>");
                println!("list");
                println!("total");
                println!("save");
                println!("load");
                println!("help");
                println!("exit");
            }
            "save" => {
                portfolio.save_to_file();
            }
            "load" => {
                portfolio.load_from_file();
            }
            "update" => {

                if parts.len() != 3 {
                    println!("Usage: update <coin> <amount>");
                    continue;
                }

                let amount: f64 = match parts[2].parse() {

                    Ok(value) => value,

                    Err(_) => {
                        println!("Invalid amount");
                        continue;
                    }
                };
                let coin_name = parts[1].to_uppercase();

                portfolio.update_coin(
                    &coin_name,
                    amount,
                );
                portfolio.save_to_file();
            }
            _ => {
                println!("unknown Command ");
            }
        }
    }
}

