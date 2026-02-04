use core::f32;
use std::io::{self, Write};

#[derive(Debug)]
struct BankAccount {
    owner: String,
    balance: f32,
}

impl BankAccount {
    fn open(name: &str) -> Self {
        println!("[SYSTEM] Initializing account for: {}", name);
        Self {
            owner: name.to_string(),
            balance: 0.0,
        }
    }

    fn deposit(&mut self, amount: f32) {
        if amount > 0.0 {
            self.balance += amount;
            println!("[TRANSACTION] +${:.2} deposited.", amount);
            println!("[INFO] Current Balance: ${:.2}", self.balance);
        } else {
            println!("[ERROR] Invalid amount. Transaction aborted.");
        }
    }

    fn get_euro_value(&self) -> f32 {
        self.balance * 0.92
    }
}

fn main() {
    println!("-------------------------------------------");
    println!("        TERMINAL BANKING INTERFACE         ");
    println!("-------------------------------------------");

    print!("IDENTIFY USER: ");
    io::stdout().flush().unwrap();
    let mut name_input = String::new();
    io::stdin().read_line(&mut name_input).unwrap();

    let mut account = BankAccount::open(name_input.trim());

    loop {
        println!("\n[MENU] Enter deposit amount or 'exit' to terminate:");
        print!("INPUT > ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        let command = input.trim();
        if command == "exit" {
            break;
        }
        match command.parse::<f32>() {
            Ok(val) => account.deposit(val),
            Err(_) => println!("[ERROR] Numerical input required."),
        }
    }
    let euros = account.get_euro_value();
    println!("\n-------------------------------------------");
    println!("             FINAL ACCOUNT SUMMARY         ");
    println!("-------------------------------------------");
    println!("  ACCOUNT HOLDER : {}", account.owner);
    println!("  TOTAL BALANCE  : ${:.2}", account.balance);
    println!("  EURO EQUIVALENT: €{:.2}", euros);
    println!("-------------------------------------------");
    println!("SESSION TERMINATED.");
}
