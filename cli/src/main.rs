use std::process::exit;

use {
    clap::Parser,
    euv_automation::VerifyCountingAllocator,
    euv_cli::{Cli, execute_cli},
    euv_core::install_panic_forensics_hook,
};

#[global_allocator]
static EUV_VERIFY_ALLOCATOR: VerifyCountingAllocator = VerifyCountingAllocator;

/// Body of the `main` free function.
fn main() {
    install_panic_forensics_hook();
    let cli: Cli = Cli::parse();
    match execute_cli(&cli) {
        Ok(output) => {
            println!("{output}");
        }
        Err(err) => {
            eprintln!("{err}");
            exit(1);
        }
    }
}
