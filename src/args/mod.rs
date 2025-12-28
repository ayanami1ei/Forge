use clap::{Parser, Subcommand, ValueHint};
pub mod implement;

#[derive(Debug,Parser)]
#[command(name = "Forge", version, about)]
pub struct Args{
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// 运行命令：new <INPUT> <VERBOSE>
    New {
        /// 文件名称
        #[arg(value_name = "NAME", value_hint = ValueHint::FilePath)]
        name: String,
    },

    Run{
        
    },

    Build{
        
    },
}