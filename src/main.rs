//! The `tessera` binary: the command line to an exit code. Everything it does is in `tessera::cli`.

fn main() {
    std::process::exit(tessera::cli::run(std::env::args().skip(1).collect()));
}
