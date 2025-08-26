// This defines the structure for a Wallet.
pub struct Wallet {
    pub balance: f64,
}

impl Wallet {
    // Creates a new Wallet with a balance of 0.0.
    pub fn new() -> Self {
        Wallet { balance: 0.0 }
    }

    // ... (the deposit and withdraw methods go here) ...
    pub fn deposit(&mut self, amount: f64) {
        if amount > 0.0 {
            self.balance += amount;
        }
    }

    pub fn withdraw(&mut self, amount: f64) -> Result<(), &'static str> {
        if amount <= 0.0 {
            return Err("Withdrawal amount must be positive.");
        }
        if self.balance >= amount {
            self.balance -= amount;
            Ok(())
        } else {
            Err("Insufficient funds.")
        }
    }
}
