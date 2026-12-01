//! astralia-open key [args...] -- launch the app configured for `key`.

mod command;
mod config;
mod launch;

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some((key, extra)) = args.split_first() else {
        eprintln!("usage: astralia-open key [args...]");
        return ExitCode::FAILURE;
    };
    let result = config::load().and_then(|table| command::build(&table, key, extra));
    match result {
        Ok(argv) if launch::spawn(&argv) => ExitCode::SUCCESS,
        Ok(_) => {
            eprintln!("cannot launch: {key}");
            ExitCode::FAILURE
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
