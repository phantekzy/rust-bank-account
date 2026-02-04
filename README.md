# --- START OF README.md ---

# Rust Terminal Banking System

A command-line interface (CLI) application demonstrating core Rust principles including memory safety, encapsulated logic, and robust error handling.

## Project Architecture

The application is built using a structured approach that separates data modeling from functional logic:

1. **Data Definition (Struct)**:
   The `BankAccount` struct manages state using:
   - `owner`: A heap-allocated `String` for identity storage.
   - `balance`: A 32-bit floating-point (`f32`) for precise numerical tracking.

2. **Logic Implementation (impl)**:
   - **Static Constructors**: The `open` function acts as a factory method, returning a new instance of `Self`.
   - **Mutable Methods**: The `deposit` function utilizes `&mut self` to safely modify the account balance in memory.
   - **Immutable Methods**: The `get_euro_value` function utilizes `&self` to perform read-only calculations based on current state.

## Core Rust Features

- **The Match Operator**: Implements pattern matching to handle the `Result` type during string-to-float parsing. This prevents runtime panics when invalid numerical data is entered.
- **Ownership and Borrowing**: Demonstrates the use of mutable and immutable references to manage data access without unnecessary cloning.
- **Standard I/O Management**: Uses `std::io` for terminal communication, including explicit buffer flushing to ensure a responsive user experience.

## Installation

1. Ensure the Rust toolchain is installed.
2. Clone the repository:
   git clone https://github.com/phantekzy/rust-bank-account.git
3. Build and execute:
   cargo run

## Usage

- **Initialization**: Provide a username to create a unique bank account instance.
- **Transactions**: Input numerical values to increment the account balance.
- **Session Termination**: Type `exit` to stop the loop and generate a final financial report including currency conversion.

# --- END OF README.md ---
