use rustbank_core::Bank;
use std::io::{self, Write};

fn main() {
    println!("🏦 Welcome to RustBank - Interactive Banking System Demo!");
    println!("=========================================================");
    println!();

    // Ask if user wants interactive mode or demo mode
    println!("Choose mode:");
    println!("1. 🎮 Interactive Mode (you control everything)");
    println!("2. 🎬 Demo Mode (automated demonstration)");
    print!("Enter your choice (1 or 2): ");
    io::stdout().flush().unwrap();

    let mut choice = String::new();
    io::stdin()
        .read_line(&mut choice)
        .expect("Failed to read input");

    match choice.trim() {
        "1" => run_interactive_mode(),
        "2" => run_demo_mode(),
        _ => {
            println!("Invalid choice, running demo mode...");
            run_demo_mode();
        }
    }
}

fn run_interactive_mode() {
    let mut bank = Bank::new();

    println!("\n🎮 Interactive Mode - You're in control!");
    println!("==========================================");

    loop {
        display_menu();

        print!("Enter your choice: ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");

        match input.trim() {
            "1" => create_account_interactive(&mut bank),
            "2" => list_accounts(&bank),
            "3" => deposit_interactive(&mut bank),
            "4" => withdraw_interactive(&mut bank),
            "5" => transfer_interactive(&mut bank),
            "6" => check_balance_interactive(&bank),
            "7" => {
                println!("\nThank you for using RustBank! Goodbye! 👋");
                break;
            }
            _ => {
                println!("❌ Invalid choice. Please try again.\n");
            }
        }
    }
}

fn run_demo_mode() {
    let mut bank = Bank::new();

    println!("\n🎬 Demo Mode - Automated Banking System Demonstration");
    println!("====================================================");

    demo_pause("Let's start by creating some accounts...");

    // Create accounts
    println!("📝 Creating accounts...");
    bank.create_account("Alice".to_string()).unwrap();
    println!("✅ Created account for Alice");

    bank.create_account("Bob".to_string()).unwrap();
    println!("✅ Created account for Bob");

    bank.create_account("Charlie".to_string()).unwrap();
    println!("✅ Created account for Charlie");

    demo_pause("Now let's see all accounts...");

    // List accounts
    list_accounts(&bank);

    demo_pause("Let's add some money to Alice's account...");

    // Deposit money
    bank.deposit("Alice", 1000.0).unwrap();
    println!("✅ Deposited $1000.00 to Alice's account");
    println!(
        "💰 Alice's balance: ${:.2}",
        bank.get_balance("Alice").unwrap()
    );

    demo_pause("Let's add money to Bob's account too...");

    bank.deposit("Bob", 750.50).unwrap();
    println!("✅ Deposited $750.50 to Bob's account");
    println!("💰 Bob's balance: ${:.2}", bank.get_balance("Bob").unwrap());

    demo_pause("Now let's try a withdrawal from Alice's account...");

    // Withdraw money
    bank.withdraw("Alice", 250.0).unwrap();
    println!("✅ Withdrew $250.00 from Alice's account");
    println!(
        "💰 Alice's new balance: ${:.2}",
        bank.get_balance("Alice").unwrap()
    );

    demo_pause("Let's see updated balances for all accounts...");

    list_accounts(&bank);

    demo_pause("Now for the exciting part - let's transfer money between accounts!");

    // Transfer money
    println!("🔄 Transferring $200.00 from Alice to Charlie...");
    bank.transfer("Alice", "Charlie", 200.0).unwrap();
    println!("✅ Transfer completed!");
    println!(
        "💰 Alice's balance: ${:.2}",
        bank.get_balance("Alice").unwrap()
    );
    println!(
        "💰 Charlie's balance: ${:.2}",
        bank.get_balance("Charlie").unwrap()
    );

    demo_pause("Let's try another transfer from Bob to Alice...");

    println!("🔄 Transferring $100.50 from Bob to Alice...");
    bank.transfer("Bob", "Alice", 100.50).unwrap();
    println!("✅ Transfer completed!");

    demo_pause("Let's see the final balances...");

    list_accounts(&bank);

    demo_pause("Let's test error handling - trying to withdraw too much...");

    // Test error handling
    println!("💸 Trying to withdraw $2000.00 from Charlie (insufficient funds)...");
    match bank.withdraw("Charlie", 2000.0) {
        Ok(()) => println!("✅ Withdrawal successful"),
        Err(e) => println!("❌ Withdrawal failed: {}", e),
    }

    demo_pause("Let's try to transfer to a non-existent account...");

    println!("🔄 Trying to transfer $50.00 from Alice to 'Dave' (non-existent)...");
    match bank.transfer("Alice", "Dave", 50.0) {
        Ok(()) => println!("✅ Transfer successful"),
        Err(e) => println!("❌ Transfer failed: {}", e),
    }

    println!("\n🎉 Demo completed! Here's what we accomplished:");
    println!("   ✅ Created multiple accounts");
    println!("   ✅ Deposited money");
    println!("   ✅ Withdrew money");
    println!("   ✅ Transferred money between accounts");
    println!("   ✅ Handled errors gracefully");
    println!("\n🏦 RustBank - Your digital wallet solution!");
}

fn display_menu() {
    println!("\n📋 Main Menu:");
    println!("1. 🆕 Create Account");
    println!("2. 📋 List All Accounts");
    println!("3. 💰 Deposit Money");
    println!("4. 💸 Withdraw Money");
    println!("5. 🔄 Transfer Between Accounts");
    println!("6. 📊 Check Account Balance");
    println!("7. 🚪 Exit");
    println!("─────────────────────────────");
}

fn create_account_interactive(bank: &mut Bank) {
    println!("\n🆕 Creating New Account");
    println!("─────────────────────");

    print!("Enter account holder name: ");
    io::stdout().flush().unwrap();

    let mut name = String::new();
    io::stdin()
        .read_line(&mut name)
        .expect("Failed to read input");
    let name = name.trim().to_string();

    if name.is_empty() {
        println!("❌ Account name cannot be empty!");
        return;
    }

    match bank.create_account(name.clone()) {
        Ok(()) => {
            println!("✅ Account '{}' created successfully!", name);
            println!("💰 Initial balance: $0.00");
        }
        Err(e) => {
            println!("❌ Failed to create account: {}", e);
        }
    }
}

fn list_accounts(bank: &Bank) {
    println!("\n📋 All Accounts");
    println!("──────────────");

    let accounts = bank.list_accounts();

    if accounts.is_empty() {
        println!("📭 No accounts found. Create an account first!");
        return;
    }

    println!("Total accounts: {}", accounts.len());
    println!();

    for (index, account_name) in accounts.iter().enumerate() {
        match bank.get_balance(account_name) {
            Ok(balance) => {
                println!("{}. 👤 {} - 💰 ${:.2}", index + 1, account_name, balance);
            }
            Err(e) => {
                println!("{}. 👤 {} - ❌ Error: {}", index + 1, account_name, e);
            }
        }
    }
}

fn deposit_interactive(bank: &mut Bank) {
    if bank.account_count() == 0 {
        println!("❌ No accounts available. Create an account first!");
        return;
    }

    println!("\n💰 Deposit Money");
    println!("───────────────");

    print!("Enter account name: ");
    io::stdout().flush().unwrap();
    let mut account_name = String::new();
    io::stdin()
        .read_line(&mut account_name)
        .expect("Failed to read input");
    let account_name = account_name.trim();

    print!("Enter amount to deposit: $");
    io::stdout().flush().unwrap();
    let mut amount_str = String::new();
    io::stdin()
        .read_line(&mut amount_str)
        .expect("Failed to read input");

    let amount: f64 = match amount_str.trim().parse() {
        Ok(amt) if amt > 0.0 => amt,
        _ => {
            println!("❌ Invalid amount. Please enter a positive number.");
            return;
        }
    };

    match bank.deposit(account_name, amount) {
        Ok(()) => {
            let new_balance = bank.get_balance(account_name).unwrap_or(0.0);
            println!(
                "✅ Successfully deposited ${:.2} to {}",
                amount, account_name
            );
            println!("💰 New balance: ${:.2}", new_balance);
        }
        Err(e) => {
            println!("❌ Deposit failed: {}", e);
        }
    }
}

fn withdraw_interactive(bank: &mut Bank) {
    if bank.account_count() == 0 {
        println!("❌ No accounts available. Create an account first!");
        return;
    }

    println!("\n💸 Withdraw Money");
    println!("────────────────");

    print!("Enter account name: ");
    io::stdout().flush().unwrap();
    let mut account_name = String::new();
    io::stdin()
        .read_line(&mut account_name)
        .expect("Failed to read input");
    let account_name = account_name.trim();

    // Show current balance first
    match bank.get_balance(account_name) {
        Ok(balance) => {
            println!("💰 Current balance: ${:.2}", balance);
        }
        Err(e) => {
            println!("❌ {}", e);
            return;
        }
    }

    print!("Enter amount to withdraw: $");
    io::stdout().flush().unwrap();
    let mut amount_str = String::new();
    io::stdin()
        .read_line(&mut amount_str)
        .expect("Failed to read input");

    let amount: f64 = match amount_str.trim().parse() {
        Ok(amt) if amt > 0.0 => amt,
        _ => {
            println!("❌ Invalid amount. Please enter a positive number.");
            return;
        }
    };

    match bank.withdraw(account_name, amount) {
        Ok(()) => {
            let new_balance = bank.get_balance(account_name).unwrap_or(0.0);
            println!(
                "✅ Successfully withdrew ${:.2} from {}",
                amount, account_name
            );
            println!("💰 New balance: ${:.2}", new_balance);
        }
        Err(e) => {
            println!("❌ Withdrawal failed: {}", e);
        }
    }
}

fn transfer_interactive(bank: &mut Bank) {
    if bank.account_count() < 2 {
        println!(
            "❌ Need at least 2 accounts for transfers. Current accounts: {}",
            bank.account_count()
        );
        return;
    }

    println!("\n🔄 Transfer Money");
    println!("────────────────");

    println!("Available accounts:");
    list_accounts(bank);
    println!();

    print!("Enter source account name: ");
    io::stdout().flush().unwrap();
    let mut from_account = String::new();
    io::stdin()
        .read_line(&mut from_account)
        .expect("Failed to read input");
    let from_account = from_account.trim();

    print!("Enter destination account name: ");
    io::stdout().flush().unwrap();
    let mut to_account = String::new();
    io::stdin()
        .read_line(&mut to_account)
        .expect("Failed to read input");
    let to_account = to_account.trim();

    print!("Enter amount to transfer: $");
    io::stdout().flush().unwrap();
    let mut amount_str = String::new();
    io::stdin()
        .read_line(&mut amount_str)
        .expect("Failed to read input");

    let amount: f64 = match amount_str.trim().parse() {
        Ok(amt) if amt > 0.0 => amt,
        _ => {
            println!("❌ Invalid amount. Please enter a positive number.");
            return;
        }
    };

    match bank.transfer(from_account, to_account, amount) {
        Ok(()) => {
            println!(
                "✅ Successfully transferred ${:.2} from {} to {}",
                amount, from_account, to_account
            );
            println!(
                "💰 {} new balance: ${:.2}",
                from_account,
                bank.get_balance(from_account).unwrap_or(0.0)
            );
            println!(
                "💰 {} new balance: ${:.2}",
                to_account,
                bank.get_balance(to_account).unwrap_or(0.0)
            );
        }
        Err(e) => {
            println!("❌ Transfer failed: {}", e);
        }
    }
}

fn check_balance_interactive(bank: &Bank) {
    if bank.account_count() == 0 {
        println!("❌ No accounts available. Create an account first!");
        return;
    }

    println!("\n📊 Check Account Balance");
    println!("──────────────────────");

    print!("Enter account name: ");
    io::stdout().flush().unwrap();
    let mut account_name = String::new();
    io::stdin()
        .read_line(&mut account_name)
        .expect("Failed to read input");
    let account_name = account_name.trim();

    match bank.get_balance(account_name) {
        Ok(balance) => {
            println!("💰 Account: {}", account_name);
            println!("💰 Balance: ${:.2}", balance);
        }
        Err(e) => {
            println!("❌ {}", e);
        }
    }
}

fn demo_pause(message: &str) {
    println!("\n{}", message);
    print!("Press Enter to continue...");
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");
    println!();
}
