# hello-rs

A zero-dependency, 1-to-1 Rust edition of **GNU Hello**—without the thousands of lines of Autotools, M4 macros, and C boilerplate just to print `"Hello, world!"`.

## Why?

Because printing one sentence shouldn't require `./configure` or external crates. It compiles directly with `rustc` into a stripped, standalone ELF binary while keeping GNU Hello's exact flag rules and error messages intact.

## Features

- **Zero dependencies:** Pure Rust standard library (`std`), built directly via `rustc`.
- **1-to-1 CLI behavior:** Supports `-t` / `--traditional`, `-g` / `--greeting=TEXT`, clustered short flags (`-tg`), `--` operand separation, and strict GNU-style error messages.
- **Simple build:** Just `make` and `sudo make install`.

## Installation

### From Source
```sh
git clone https://github.com/dev-saifan/hello-rs.git
cd hello-rs
make
sudo make install
```

### Custom Prefix (No Root Required but required .local to be in PATH)
```sh
make install PREFIX="\$HOME/.local"
```

### Uninstall
```sh
sudo make uninstall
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
