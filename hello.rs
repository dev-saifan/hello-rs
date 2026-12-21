use std::env;
use std::io::{self, Write};
use std::process;

const VERSION: &str = "2.12.3";
const BUG_EMAIL: &str = "saifanaliayyat@proton.me";

fn print_help(program: &str) {
    println!(
        "Usage: {program} [OPTION]...\n\
         Print a friendly, customizable greeting (rust edition).\n\n\
         \x20 -t, --traditional       use traditional greeting\n\
         \x20 -g, --greeting=TEXT     use TEXT as the greeting message\n\n\
         \x20     --help     display this help and exit\n\
         \x20     --version  output version information and exit\n\n\
         Report bugs to: {BUG_EMAIL}"
    );
}

fn print_version() {
    println!("hello (rust edition) {VERSION}");
}

fn fail_invalid_short(program: &str, ch: char) -> ! {
    eprintln!(
        "{program}: invalid option -- '{ch}'\n\
         Try '{program} --help' for more information."
    );
    process::exit(1);
}

fn fail_unrecognized_long(program: &str, opt: &str) -> ! {
    eprintln!(
        "{program}: unrecognized option '{opt}'\n\
         Try '{program} --help' for more information."
    );
    process::exit(1);
}

fn main() {
    let mut args = env::args();
    let program = args.next().unwrap_or_else(|| String::from("hello"));
    let mut greeting = String::from("Hello, world!");
    let mut parse_options = true;

    while let Some(arg) = args.next() {
        if parse_options && arg == "--" {
            parse_options = false;
            continue;
        }

        if !parse_options || !arg.starts_with('-') || arg == "-" {
            eprintln!(
                "{program}: extra operand '{arg}'\n\
                 Try '{program} --help' for more information."
            );
            process::exit(1);
        }

        if arg.starts_with("--") {
            let (flag, attached_val) = match arg.find('=') {
                Some(idx) => (&arg[..idx], Some(&arg[idx + 1..])),
                None => (arg.as_str(), None),
            };

            match flag {
                "--help" => {
                    if attached_val.is_some() {
                        eprintln!(
                            "{program}: option '--help' doesn't allow an argument\n\
                             Try '{program} --help' for more information."
                        );
                        process::exit(1);
                    }
                    print_help(&program);
                    return;
                }
                "--version" => {
                    if attached_val.is_some() {
                        eprintln!(
                            "{program}: option '--version' doesn't allow an argument\n\
                             Try '{program} --help' for more information."
                        );
                        process::exit(1);
                    }
                    print_version();
                    return;
                }
                "--traditional" => {
                    if attached_val.is_some() {
                        eprintln!(
                            "{program}: option '--traditional' doesn't allow an argument\n\
                             Try '{program} --help' for more information."
                        );
                        process::exit(1);
                    }
                    greeting = String::from("hello, world");
                }
                "--greeting" => match attached_val {
                    Some(val) => greeting = val.to_string(),
                    None => match args.next() {
                        Some(val) => greeting = val,
                        None => {
                            eprintln!(
                                "{program}: option '--greeting' requires an argument\n\
                                 Try '{program} --help' for more information."
                            );
                            process::exit(1);
                        }
                    },
                },
                _ => fail_unrecognized_long(&program, &arg),
            }
        } else {
            let mut chars = arg[1..].chars();
            while let Some(ch) = chars.next() {
                match ch {
                    't' => greeting = String::from("hello, world"),
                    'g' => {
                        let rest: String = chars.collect();
                        if !rest.is_empty() {
                            greeting = rest;
                        } else {
                            match args.next() {
                                Some(val) => greeting = val,
                                None => {
                                    eprintln!(
                                        "{program}: option requires an argument -- 'g'\n\
                                         Try '{program} --help' for more information."
                                    );
                                    process::exit(1);
                                }
                            }
                        }
                        break;
                    }
                    other => fail_invalid_short(&program, other),
                }
            }
        }
    }

    let mut stdout = io::stdout().lock();
    if let Err(err) = writeln!(stdout, "{greeting}") {
        eprintln!("{program}: write error: {err}");
        process::exit(1);
    }
}
