# Constant-Time Rust Examples

A small Rust demonstration of branchless, constant-time primitives. The
examples show how to compare secret values, select values, copy buffers, and
swap buffers without returning from comparison loops early or branching on
secret data.

This project is educational and is not intended as a complete cryptographic
library.

## Features

- `Choice`: represents a branchless 8-bit choice as `0x00` or `0xFF`
- `ct_eq_u8`: constant-time equality for two bytes
- `ct_eq_slices`: constant-time equality for equal-length byte slices
- `ct_select_u8`: constant-time byte selection
- `ct_select_u64`: constant-time 64-bit word selection
- `ct_swap_slices`: constant-time conditional buffer swap
- `ct_assign_slices`: constant-time conditional buffer copy

## Requirements

- Rust and Cargo
- Rust 2024 edition support

## Build and run

Run the commands from the project directory:

```powershell
cargo build
cargo run
```

The example compares a valid and forged 32-byte tag, selects a session key,
and demonstrates a conditional swap.

## Usage

Create a choice from a public bit:

```rust
let choice = Choice::from_bit(1);
assert_eq!(choice.unwrap_mask(), 0xff);
assert!(choice.into_bool());
```

Compare two byte slices:

```rust
let expected = [0x41u8, 0x42, 0x43];
let received = [0x41u8, 0x42, 0x43];

let matches = ct_eq_slices(&expected, &received).into_bool();
assert!(matches);
```

Select one of two byte values without a secret-dependent branch:

```rust
let choice = Choice::from_bit(1);
let selected = ct_select_u8(0x2a, 0x11, choice);

assert_eq!(selected, 0x2a);
```

## API notes

- `Choice::from_bit` expects only `0` or `1`. Its debug build assertion
  catches invalid input.
- `ct_eq_slices` returns false when the slice lengths differ.
- `ct_swap_slices` and `ct_assign_slices` require equal-length buffers and
  panic if their lengths differ.
- `into_bool` should only be used at the final result boundary. Keeping the
  result as a `Choice` avoids converting secret-dependent data into a branch
  inside the operation.

## Security considerations

This repository demonstrates a few primitive constant-time techniques. It does
not prove that the compiled program is free from timing side channels. Compiler
optimizations, CPU behavior, and the surrounding application can affect actual
runtime characteristics.

For production cryptography, use a maintained cryptographic library that
provides reviewed constant-time implementations and suitable secret-handling
guarantees.
