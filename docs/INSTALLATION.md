# Installation

## Requirements

- Rust and Cargo from [rustup](https://rustup.rs/).
- A source checkout of this repository.

There are four direct Rust dependencies declared in `Cargo.toml`. Cargo resolves their locked versions from `Cargo.lock`.

## Windows

Install the stable Rust toolchain with the official rustup installer, open a new PowerShell session, then build:

```powershell
cargo build --release --locked
```

Run the executable:

```powershell
.\target\release\linkfinder.exe --help
```

## Ubuntu and other Linux distributions

Install the platform build tools and Rust. The exact package command can differ by distribution; on Ubuntu the native build tools are available with:

```sh
sudo apt update
sudo apt install build-essential curl
```

Install Rust using the instructions at [rustup.rs](https://rustup.rs/), reopen the shell if needed, then build:

```sh
cargo build --release --locked
./target/release/linkfinder --help
```

## macOS

Install Apple's command-line tools if they are not already present, then install Rust using [rustup.rs](https://rustup.rs/):

```sh
xcode-select --install
cargo build --release --locked
./target/release/linkfinder --help
```

## Offline builds

If all locked crates are already present in Cargo's local cache, this command avoids network access:

```sh
cargo build --release --locked --offline
```

An offline build fails when a required crate is not cached. No Rust dependencies need to be added manually.

## Platform verification

The repository's v0.1 and P1 validation was performed on Windows 11 x64. Linux and macOS build instructions are supplied, but builds on those systems have not yet been verified. No prebuilt binaries are published.
