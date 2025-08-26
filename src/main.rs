mod cdnsel;
mod cli;
mod pkgquery;
mod utils;

use clap::Parser;
use cli::{Cli, Commands};
use pkgquery::{PkgQuery, SortType};
use utils::{END, GREEN, Logs, WHITE};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Cli::parse();
    let mut pkgq = PkgQuery::new();

    pkgq.create_cache_dir()?;
    // Kinda ugly way to check whether we have "init" argument.
    // As we're doing bunch of initialization tasks
    match &args.command {
        Commands::Init {
            version: _,
            arch: _,
        } => {}
        _ => {
            let (release, arch) = match pkgq.release_arch_conf() {
                Some((release, arch)) => (release, arch),
                None => {
                    Logs::Err("config file or release, arch, and/or CDN entry is missing").show();
                    return Ok(());
                }
            };

            // Set retrieve versions
            pkgq.set_openbsd_version(release);
            pkgq.set_openbsd_arch(&arch);
            pkgq.set_show_emoji(args.emoji);

            // Select a mirror
            let mirror = match pkgq.conf_mirror() {
                Some(mirror) => mirror,
                None => {
                    let mut cdn = cdnsel::CDNSel::apply_cdn_list();
                    cdn.apply_cdn_config(&pkgq, true)?
                }
            };

            pkgq.retrieve_index(&mirror, args.update)?;
            pkgq.read_index()?;

            if (args.sort_by_size && args.sort_by_name)
                || (args.rsort_by_size && args.rsort_by_name)
            {
                Logs::Err("cannot apply both sorting methods at once").show();
                return Ok(());
            }

            // Sort type
            let (by_size, rev_what) = if args.sort_by_size || args.rsort_by_size {
                (SortType::Size, args.rsort_by_size)
            } else {
                (SortType::Name, args.rsort_by_name)
            };
            pkgq.sort_by_type(by_size, rev_what);
        }
    }

    match args.command {
        Commands::Init { version, arch } => {
            pkgq.create_pkg_config(version, &arch)?;
            println!("{GREEN}*{END} ok");
        }

        Commands::Contains { query } => {
            if let Some(pkgs) = pkgq.search_by_relative_name(&query) {
                if pkgs.len() > 5 {
                    println!(
                        "{GREEN}*{END} found {WHITE}{}{END} pkgs {GREEN}*{END}",
                        pkgs.len()
                    );
                }
                for pkg in pkgs {
                    print_pretty!(pkg.name, pkg.size);
                }
            } else {
                Logs::Err(&format!("no packages were found named: {}", query)).show();
            }
        }

        Commands::Exact { query } => {
            if let Some(pkg) = pkgq.search_by_exact_name(&query) {
                print_pretty!(pkg.name, pkg.size);
            } else {
                Logs::Err(&format!("no package was found named: {}", query)).show();
            }
        }

        Commands::Search { query } => {
            if let Some(pkgs) = pkgq.search_by_pattern(&query) {
                if pkgs.len() > 5 {
                    println!(
                        "{GREEN}*{END} found {WHITE}{}{END} pkgs {GREEN}*{END}",
                        pkgs.len()
                    );
                }
                for pkg in pkgs {
                    print_pretty!(pkg.0, pkg.1);
                }
            } else {
                Logs::Err(&format!("no packages were found named: {}", query)).show();
            }
        }

        Commands::Autocdn { force } => {
            let mut cdn = cdnsel::CDNSel::apply_cdn_list();
            pkgq.clean_previous_index();
            cdn.apply_cdn_config(&pkgq, force)?;
        }
    }

    Ok(())
}
