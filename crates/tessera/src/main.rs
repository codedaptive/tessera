//! The `tessera` binary: the command line to an exit code. Everything it does is in `::cli`.

fn main() {
    std::process::exit(::cli::run(std::env::args().skip(1).collect()));
}
