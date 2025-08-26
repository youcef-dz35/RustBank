// Bring the Wallet struct into scope from the rustbank_core crate
use rustbank_core::Wallet;

fn main() {
    let mut my_wallet = Wallet::new();
    println!("New wallet created with balance: ${}", my_wallet.balance);

    my_wallet.deposit(100.50);
    println!("Deposited $100.50. New balance: ${}", my_wallet.balance);

    // ... (the rest of your test code from the main function) ...
}
