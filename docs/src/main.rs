#[cfg(not(target_arch = "wasm32"))]
use std::{env, process::exit};

#[cfg(not(target_arch = "wasm32"))]
use euv_docs::{
    DocSite, DocSiteConfig, DocsBuildOptions, DocsCliCommand, DocsViewerState, GeneratedSiteReport,
};

/// Entry point stub when `euv-docs` binary is checked for `wasm32`.
#[cfg(target_arch = "wasm32")]
fn main() {}

/// Entry point for the `euv-docs` multi-locale WASM site builder, static HTML generator, and native documentation viewer.
#[cfg(not(target_arch = "wasm32"))]
fn main() {
    let args: Vec<String> = env::args().collect();
    let command: DocsCliCommand = match DocsCliCommand::parse(&args) {
        Ok(parsed) => parsed,
        Err(err) => {
            eprintln!("{err}");
            eprintln!("{}", DocsCliCommand::usage(env!("CARGO_PKG_VERSION")));
            exit(2);
        }
    };
    match command {
        DocsCliCommand::Help => {
            print_usage();
        }
        DocsCliCommand::Version => {
            println!("euv-docs {}", env!("CARGO_PKG_VERSION"));
        }
        DocsCliCommand::Build(build_args) => {
            let has_locales: bool = !build_args.get_force_static_html()
                && DocSiteConfig::load(build_args.get_src_dir()).is_some_and(
                    |config_spec: DocSiteConfig| !config_spec.get_locales().is_empty(),
                );
            if has_locales {
                match DocsBuildOptions::build_multilocale_wasm_site(
                    build_args.get_src_dir(),
                    build_args.get_out_dir(),
                    build_args.get_release_mode(),
                    build_args.try_get_locale_filter().as_deref(),
                ) {
                    Ok(report) => print_report(&report),
                    Err(err) => {
                        eprintln!("{err}");
                        exit(1);
                    }
                }
                return;
            }
            let mut opts: DocsBuildOptions = DocsBuildOptions::default();
            opts.set_title(build_args.try_get_title().clone())
                .set_base_url(build_args.get_base_url().clone())
                .set_clean_urls(true);
            match DocsBuildOptions::build_docs_bundle(
                build_args.get_src_dir(),
                build_args.get_out_dir(),
                &opts,
            ) {
                Ok(report) => print_report(&report),
                Err(err) => {
                    eprintln!("{err}");
                    exit(1);
                }
            }
        }
        DocsCliCommand::View(view_args) => {
            let site: DocSite = match DocSite::load_with_options(
                view_args.get_src_dir(),
                view_args.try_get_title().as_deref(),
            ) {
                Ok(loaded) => loaded,
                Err(err) => {
                    eprintln!("{err}");
                    exit(1);
                }
            };
            match DocsViewerState::render_app(
                &site,
                view_args.get_headless(),
                view_args.get_interactive(),
            ) {
                Ok(stats) => {
                    println!(
                        "pages={} draw_commands={} frame_hash={:#018x}",
                        site.get_pages().len(),
                        stats.get_draw_commands(),
                        stats.get_frame_hash()
                    );
                }
                Err(err) => {
                    eprintln!("{err}");
                    exit(1);
                }
            }
        }
    }
}

/// Prints CLI usage instructions for `euv-docs`.
#[cfg(not(target_arch = "wasm32"))]
fn print_usage() {
    println!("{}", DocsCliCommand::usage(env!("CARGO_PKG_VERSION")));
}

/// Prints a concise build summary for a generated documentation site.
///
/// # Arguments
///
/// - `&GeneratedSiteReport` - Shared reference to a `GeneratedSiteReport`.
#[cfg(not(target_arch = "wasm32"))]
fn print_report(report: &GeneratedSiteReport) {
    println!(
        "generated_pages={} index={} timestamp={}",
        report.get_page_count(),
        report.get_index_path(),
        report.get_generated_at()
    );
}
