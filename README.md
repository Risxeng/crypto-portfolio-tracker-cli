# Crypto Portfolio Tracker CLI

A command-line cryptocurrency portfolio tracker built with Rust.

## Features

- Add Coins
- Remove Coins
- Update Coin Holdings
- Find Coins
- List Portfolio
- Calculate Total Holdings
- Save Portfolio to File
- Load Portfolio from File
- Case-Insensitive Commands
- Auto Save Support

## Commands

```bash
add BTC 10
add ETH 5

remove BTC 2

update ETH 20

find BTC

list

total

save

load

help

exit
```

## Example

```bash
ADD btc 10
Add Eth 20

list
```

Output:

```bash
BTC : 10
ETH : 20
```

## Project Structure

```text
src/
├── main.rs
└── portfolio.rs
```

## Technologies Used

- Rust
- File Handling (std::fs)
- Structs
- Methods
- Vectors
- Ownership & Borrowing
- Error Handling
- Pattern Matching

## Future Improvements

- JSON Storage using serde
- Live Crypto Price API
- Portfolio Value Tracking
- SQLite Database
- Web Dashboard

## Author

Rishav