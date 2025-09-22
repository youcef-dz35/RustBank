use std::collections::HashMap;

// This defines the structure for a Wallet.
#[derive(Debug, Clone)]
pub struct Wallet {
    pub balance: f64,
}

impl Wallet {
    // Creates a new Wallet with a balance of 0.0.
    pub fn new() -> Self {
        Wallet { balance: 0.0 }
    }

    // Deposits money into the wallet
    pub fn deposit(&mut self, amount: f64) {
        if amount > 0.0 {
            self.balance += amount;
        }
    }

    // Withdraws money from the wallet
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

    // Gets the current balance
    pub fn get_balance(&self) -> f64 {
        self.balance
    }
}

// This defines the structure for an Account with a name and wallet
#[derive(Debug, Clone)]
pub struct Account {
    pub name: String,
    pub wallet: Wallet,
}

impl Account {
    // Creates a new Account with a given name and empty wallet
    pub fn new(name: String) -> Self {
        Account {
            name,
            wallet: Wallet::new(),
        }
    }

    // Deposits money into the account
    pub fn deposit(&mut self, amount: f64) {
        self.wallet.deposit(amount);
    }

    // Withdraws money from the account
    pub fn withdraw(&mut self, amount: f64) -> Result<(), &'static str> {
        self.wallet.withdraw(amount)
    }

    // Gets the current balance
    pub fn get_balance(&self) -> f64 {
        self.wallet.get_balance()
    }
}

// This defines the Bank structure that manages multiple accounts
#[derive(Debug)]
pub struct Bank {
    accounts: HashMap<String, Account>,
}

impl Bank {
    // Creates a new Bank
    pub fn new() -> Self {
        Bank {
            accounts: HashMap::new(),
        }
    }

    // Creates a new account with the given name
    pub fn create_account(&mut self, name: String) -> Result<(), &'static str> {
        if name.trim().is_empty() {
            return Err("Account name cannot be empty.");
        }

        if self.accounts.contains_key(&name) {
            return Err("Account with this name already exists.");
        }

        let account = Account::new(name.clone());
        self.accounts.insert(name, account);
        Ok(())
    }

    // Gets a reference to an account
    pub fn get_account(&self, name: &str) -> Option<&Account> {
        self.accounts.get(name)
    }

    // Gets a mutable reference to an account
    pub fn get_account_mut(&mut self, name: &str) -> Option<&mut Account> {
        self.accounts.get_mut(name)
    }

    // Lists all account names
    pub fn list_accounts(&self) -> Vec<&String> {
        self.accounts.keys().collect()
    }

    // Deposits money into an account
    pub fn deposit(&mut self, account_name: &str, amount: f64) -> Result<(), &'static str> {
        if amount <= 0.0 {
            return Err("Deposit amount must be positive.");
        }

        match self.get_account_mut(account_name) {
            Some(account) => {
                account.deposit(amount);
                Ok(())
            }
            None => Err("Account not found."),
        }
    }

    // Withdraws money from an account
    pub fn withdraw(&mut self, account_name: &str, amount: f64) -> Result<(), &'static str> {
        if amount <= 0.0 {
            return Err("Withdrawal amount must be positive.");
        }

        match self.get_account_mut(account_name) {
            Some(account) => account.withdraw(amount),
            None => Err("Account not found."),
        }
    }

    // Transfers money between accounts
    pub fn transfer(
        &mut self,
        from_account: &str,
        to_account: &str,
        amount: f64,
    ) -> Result<(), &'static str> {
        if amount <= 0.0 {
            return Err("Transfer amount must be positive.");
        }

        if from_account == to_account {
            return Err("Cannot transfer to the same account.");
        }

        // Check if both accounts exist
        if !self.accounts.contains_key(from_account) {
            return Err("Source account not found.");
        }
        if !self.accounts.contains_key(to_account) {
            return Err("Destination account not found.");
        }

        // Check if source account has sufficient funds
        let from_balance = self.accounts[from_account].get_balance();
        if from_balance < amount {
            return Err("Insufficient funds in source account.");
        }

        // Perform the transfer
        self.accounts
            .get_mut(from_account)
            .unwrap()
            .withdraw(amount)?;
        self.accounts.get_mut(to_account).unwrap().deposit(amount);

        Ok(())
    }

    // Gets the balance of an account
    pub fn get_balance(&self, account_name: &str) -> Result<f64, &'static str> {
        match self.get_account(account_name) {
            Some(account) => Ok(account.get_balance()),
            None => Err("Account not found."),
        }
    }

    // Gets the total number of accounts
    pub fn account_count(&self) -> usize {
        self.accounts.len()
    }
}

impl Default for Bank {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for Wallet {
    fn default() -> Self {
        Self::new()
    }
}

// Tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wallet_operations() {
        let mut wallet = Wallet::new();
        assert_eq!(wallet.get_balance(), 0.0);

        wallet.deposit(100.0);
        assert_eq!(wallet.get_balance(), 100.0);

        assert!(wallet.withdraw(50.0).is_ok());
        assert_eq!(wallet.get_balance(), 50.0);

        assert!(wallet.withdraw(100.0).is_err());
        assert_eq!(wallet.get_balance(), 50.0);
    }

    #[test]
    fn test_account_operations() {
        let mut account = Account::new("Alice".to_string());
        assert_eq!(account.get_balance(), 0.0);

        account.deposit(200.0);
        assert_eq!(account.get_balance(), 200.0);

        assert!(account.withdraw(100.0).is_ok());
        assert_eq!(account.get_balance(), 100.0);
    }

    #[test]
    fn test_bank_operations() {
        let mut bank = Bank::new();

        // Create accounts
        assert!(bank.create_account("Alice".to_string()).is_ok());
        assert!(bank.create_account("Bob".to_string()).is_ok());

        // Duplicate account should fail
        assert!(bank.create_account("Alice".to_string()).is_err());

        // Deposit and withdraw
        assert!(bank.deposit("Alice", 100.0).is_ok());
        assert_eq!(bank.get_balance("Alice").unwrap(), 100.0);

        assert!(bank.withdraw("Alice", 30.0).is_ok());
        assert_eq!(bank.get_balance("Alice").unwrap(), 70.0);

        // Transfer
        assert!(bank.deposit("Bob", 50.0).is_ok());
        assert!(bank.transfer("Alice", "Bob", 20.0).is_ok());
        assert_eq!(bank.get_balance("Alice").unwrap(), 50.0);
        assert_eq!(bank.get_balance("Bob").unwrap(), 70.0);

        // Insufficient funds transfer should fail
        assert!(bank.transfer("Alice", "Bob", 100.0).is_err());
    }
}
