# hello-rs

A zero-dependency, 1-to-1 Rust edition of **GNU Hello**—without the thousands of lines of Autotools, M4 macros, and C boilerplate just to print `"Hello, world!"`.

## Why?

Because printing one sentence shouldn't require `./configure` or external crates. It compiles directly with `rustc` into a stripped, standalone ELF binary while keeping GNU Hello's exact flag rules and error messages intact.

## Features

- **Zero dependencies:** Pure Rust standard library (`std`), built directly via `rustc`.
- **1-to-1 CLI behavior:** Supports `-t` / `--traditional`, `-g` / `--greeting=TEXT`, clustered short flags (`-tg`), `--` operand separation, and strict GNU-style error messages.
- **Prebuilt Linux binaries:** Clean `.tar.zst` archives for `x86_64` and `aarch64` built via GitHub Actions, containing only the stripped `hello` ELF binary and `LICENSE`.

## Installation

### Option 1: Prebuilt Binaries (x86_64 & aarch64)

Download the archive and SHA-256 checksum for your architecture from the [Releases](https://github.com/dev-saifan/hello-rs/releases/) page:

```sh
# Example for x86_64 (replace x86_64 with aarch64 for ARM64)
curl -LO https://github.com/dev-saifan/hello-rs/releases/download/v2.12.3/hello-rs-2.12.3-x86_64-linux.tar.zst
curl -LO https://github.com/dev-saifan/hello-rs/releases/download/v2.12.3/hello-rs-2.12.3-x86_64-linux.tar.zst.sha256

# Verify checksum
sha256sum -c hello-rs-2.12.3-x86_64-linux.tar.zst.sha256

# Extract and install
tar -xf hello-rs-2.12.3-x86_64-linux.tar.zst
sudo install -m 755 hello /usr/local/bin/hello
```

### Option 2: Build from Source

Requires `rustc` and `make`:

```sh
git clone https://github.com/dev-saifan/hello-rs.git
cd hello-rs
make
sudo make install
```

To install into a custom directory without `sudo`:

```sh
make install PREFIX="\$HOME/.local"
```

### Uninstall

```sh
sudo rm -f /usr/local/bin/hello
```

## Usage

```sh
hello
# Hello, world!

hello -t
# hello, world

hello -g "Greetings from Rust!"
# Greetings from Rust!

hello --help
```

## Reporting Bugs

It prints `"Hello, world!"`, so there probably aren't any—but if you somehow manage to break it, report bugs to: `saifanaliayyat@proton.me`

## License

This project is licensed under the **GNU General Public License v3.0 (GPLv3)**—see the [LICENSE](LICENSE) file for details.
