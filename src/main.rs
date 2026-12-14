use std::fs::File;
use std::io::{self, BufReader, BufWriter, Write};
use std::process::ExitCode;

use clap::Parser;
use cli_cat::{CatOptions, CatState, cat_stream};

#[derive(Parser, Debug)]
#[command(name = "cli-cat", version, about = "Concatenate files and print on standard output")]
struct Cli {
    /// Number all output lines
    #[arg(short = 'n', long = "number")]
    number_all: bool,

    /// Number nonempty output lines (overrides -n)
    #[arg(short = 'b', long = "number-nonblank")]
    number_nonblank: bool,

    /// Suppress repeated empty output lines
    #[arg(short = 's', long = "squeeze-blank")]
    squeeze_blank: bool,

    /// Display $ at end of each line
    #[arg(short = 'E', long = "show-ends")]
    show_ends: bool,

    /// Input files (reads stdin when omitted or '-')
    files: Vec<String>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let opts = CatOptions {
        number_all: cli.number_all && !cli.number_nonblank,
        number_nonblank: cli.number_nonblank,
        squeeze_blank: cli.squeeze_blank,
        show_ends: cli.show_ends,
    };

    let stdout = io::stdout();
    let mut writer = BufWriter::with_capacity(64 * 1024, stdout.lock());
    let mut state = CatState::default();
    let mut had_error = false;

    let inputs: Vec<String> = if cli.files.is_empty() {
        vec!["-".to_string()]
    } else {
        cli.files
    };

    for path in &inputs {
        let res = if path == "-" {
            let stdin = io::stdin();
            cat_stream(stdin.lock(), &mut writer, opts, &mut state)
        } else {
            File::open(path).and_then(|f| {
                cat_stream(BufReader::with_capacity(64 * 1024, f), &mut writer, opts, &mut state)
            })
        };

        if let Err(err) = res {
            if err.kind() == io::ErrorKind::BrokenPipe {
                return ExitCode::SUCCESS;
            }
            eprintln!("cli-cat: {path}: {err}");
            had_error = true;
        }
    }

    if let Err(err) = writer.flush()
        && err.kind() != io::ErrorKind::BrokenPipe
    {
        eprintln!("cli-cat: write error: {err}");
        had_error = true;
    }

    if had_error { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}
