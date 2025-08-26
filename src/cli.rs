use clap::{Parser, Subcommand};

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Initialize pkgquery config file
    #[command(arg_required_else_help = true)]
    Init { version: f32, arch: String },

    /// List packages containing the query name
    #[command(arg_required_else_help = true)]
    Contains { query: String },

    /// Sort out the exact name of a package
    #[command(arg_required_else_help = true)]
    Exact { query: String },

    /// Search packages by their names
    #[command(arg_required_else_help = true)]
    Search { query: String },

    /// Select a CDN/mirror to download the index file
    #[command(arg_required_else_help = false)]
    Autocdn {
        #[clap(short, long, default_value_t = false)]
        force: bool,
    },
}

#[derive(Debug, Parser)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// Forcefully update the package index
    #[clap(short, long, default_value_t = false)]
    pub update: bool,

    /// Sort packages by their size (ascending order)
    #[clap(long, default_value_t = false)]
    pub sort_by_size: bool,

    /// Sort packages by their size (descending order)
    #[clap(long, default_value_t = false)]
    pub rsort_by_size: bool,

    /// Sort packages by their name (ascending order)
    #[clap(long, default_value_t = false)]
    pub sort_by_name: bool,

    /// Sort packages by their name (descending order)
    #[clap(long, default_value_t = false)]
    pub rsort_by_name: bool,

    /// Set a CDN/mirror URL
    #[clap(long)]
    pub setcdn: Option<String>,

    /// Print a box emoji with the package name
    #[clap(short, long)]
    pub emoji: bool,
}
