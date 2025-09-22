# RustBank Usage Guide

Welcome to **RustBank** - a digital wallet and payments system built with Rust! 🦀

## 🚀 Quick Start

### Prerequisites
- Rust installed on your system (https://rustup.rs/)
- Terminal/Command prompt access

### Running the Application

1. **Navigate to the project directory:**
   ```bash
   cd rustbank
   ```

2. **Run the application:**
   ```bash
   cargo run -p rustbank-cli
   ```

3. **Choose your mode:**
   - **Option 1**: Interactive Mode - Full control over all operations
   - **Option 2**: Demo Mode - Automated demonstration of features

## 🎮 Interactive Mode Features

When you select Interactive Mode, you'll have access to a full menu system:

### 1. 🆕 Create Account
- Create new accounts with unique names
- Each account starts with $0.00 balance
- Account names must be non-empty and unique

**Example:**
```
Enter account holder name: Alice
✅ Account 'Alice' created successfully!
```

### 2. 📋 List All Accounts
- View all existing accounts
- Shows account names and current balances
- Displays total number of accounts

**Example:**
```
📋 All Accounts
──────────────
Total accounts: 2

1. 👤 Alice - 💰 $1,250.50
2. 👤 Bob - 💰 $750.00
```

### 3. 💰 Deposit Money
- Add money to any existing account
- Only positive amounts allowed
- Updates account balance immediately

**Example:**
```
Enter account name: Alice
Enter amount to deposit: $500.00
✅ Successfully deposited $500.00 to Alice
💰 New balance: $500.00
```

### 4. 💸 Withdraw Money
- Remove money from any existing account
- Shows current balance before withdrawal
- Prevents overdrafts (insufficient funds protection)

**Example:**
```
Enter account name: Alice
💰 Current balance: $500.00
Enter amount to withdraw: $200.00
✅ Successfully withdrew $200.00 from Alice
💰 New balance: $300.00
```

### 5. 🔄 Transfer Between Accounts
- Move money directly between any two accounts
- Requires at least 2 accounts to be available
- Shows all account balances before transfer
- Atomic operation (both accounts updated together)

**Example:**
```
Enter source account name: Alice
Enter destination account name: Bob
Enter amount to transfer: $150.00
✅ Successfully transferred $150.00 from Alice to Bob
💰 Alice new balance: $150.00
💰 Bob new balance: $150.00
```

### 6. 📊 Check Account Balance
- View current balance for any account
- Quick balance lookup

**Example:**
```
Enter account name: Alice
💰 Account: Alice
💰 Balance: $150.00
```

### 7. 🚪 Exit
- Safely exit the application
- All data is stored in memory (lost on exit)

## 🎬 Demo Mode

Demo Mode provides an automated showcase of all RustBank features:

1. **Account Creation**: Creates sample accounts (Alice, Bob, Charlie)
2. **Deposits**: Adds initial funds to accounts
3. **Withdrawals**: Demonstrates money withdrawal
4. **Transfers**: Shows inter-account money transfers
5. **Error Handling**: Tests insufficient funds and invalid accounts
6. **Final Summary**: Shows all completed operations

## 🔧 Error Handling

RustBank includes comprehensive error handling:

### Account Management Errors
- ❌ Empty account names
- ❌ Duplicate account names
- ❌ Account not found

### Transaction Errors
- ❌ Negative or zero amounts
- ❌ Insufficient funds for withdrawals
- ❌ Insufficient funds for transfers
- ❌ Invalid number formats
- ❌ Self-transfers (same source and destination)

### Example Error Messages
```
❌ Account with this name already exists.
❌ Insufficient funds in source account.
❌ Withdrawal amount must be positive.
❌ Invalid amount format.
```

## 🏗️ Project Structure

```
rustbank/
├── rustbank-core/          # Core banking logic
│   ├── src/
│   │   └── lib.rs          # Wallet, Account, Bank structs
│   └── Cargo.toml
├── rustbank-cli/           # Command-line interface
│   ├── src/
│   │   └── main.rs         # Interactive CLI application
│   └── Cargo.toml
├── Cargo.toml              # Workspace configuration
├── README.md               # Project overview
└── USAGE.md               # This file
```

## 🧪 Testing

Run the test suite to verify functionality:

```bash
cargo test
```

This will run all unit tests for:
- Wallet operations
- Account management
- Bank transactions
- Error handling

## 📈 Development Phases

RustBank follows a 7-phase development roadmap:

1. ✅ **Phase 1**: Basic wallet (deposit/withdraw, in-memory) - **COMPLETED**
2. 🔄 **Phase 2**: Persistent DB with transactions - **IN PROGRESS**
3. 🔲 **Phase 3**: User accounts + JWT auth
4. 🔲 **Phase 4**: Money transfers between users
5. 🔲 **Phase 5**: Async background jobs (fraud detection)
6. 🔲 **Phase 6**: Integration with Stripe sandbox
7. 🔲 **Phase 7**: Logging & monitoring

## 💡 Tips for Usage

1. **Start with Demo Mode** if you're new to the system
2. **Create multiple accounts** to test transfer functionality
3. **Try error scenarios** to see robust error handling
4. **Check balances frequently** to track your transactions
5. **Use meaningful account names** for better organization

## 🚨 Important Notes

- **Data Persistence**: Currently, all data is stored in memory and will be lost when the application exits
- **Decimal Precision**: All amounts are handled as floating-point numbers with 2 decimal places
- **Currency**: All amounts are displayed in USD format
- **Account Names**: Case-sensitive and must be unique

## 🤝 Contributing

This is a learning project demonstrating Rust's capabilities for financial applications. Feel free to explore the code and suggest improvements!

## 📞 Support

For questions or issues:
1. Check the error messages - they're designed to be helpful
2. Review this usage guide
3. Examine the source code in `rustbank-core/src/lib.rs`

---

**Happy Banking with RustBank! 🏦✨**