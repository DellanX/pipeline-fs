use std::path::PathBuf;
use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "pipeline-fs",
    author,
    version,
    about = "Multi-stage cascading FUSE filesystem with tier demotion"
)]
pub struct Cli {
    #[arg(short, long, value_name = "STAGES", num_args = 1.., help = "Ordered stage directories (source, 0, 1, ... N)")]
    stages: Vec<PathBuf>,

    #[arg(short, long, value_name = "PORT", help = "HTTP API port")]
    port: Option<u16>,

    #[arg(
        short,
        long,
        value_name = "CONFIG",
        help = "Configuration file path (TOML format)"
    )]
    config: Option<String>,
}