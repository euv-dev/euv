use std::process::exit;

use {
    clap::Parser, euv_automation::VerifyCountingAllocator, euv_cli::Cli,
    euv_core::PanicForensicsRecord,
};

#[global_allocator]
static EUV_VERIFY_ALLOCATOR: VerifyCountingAllocator = VerifyCountingAllocator;

/// Body of the `main` free function.
fn main() {
    PanicForensicsRecord::install_hook();
    let cli: Cli = Cli::parse();
    match cli.execute() {
        Ok(output) => {
            println!("{output}");
        }
        Err(err) => {
            eprintln!("{err}");
            exit(1);
        }
    }
}
