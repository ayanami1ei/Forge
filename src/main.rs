mod args;
use std::io::Write;

use Forge::{build, new, run};
use args::{Args, Command};
use clap::Parser;
use termcolor::{Color, ColorChoice, ColorSpec, StandardStream, WriteColor};

#[test]
fn test() {
    color_writeln("Error: ", Color::Red).unwrap();
}

fn color_write(msg: &str, color: Color) -> Result<(), anyhow::Error> {
    let mut out = StandardStream::stdout(ColorChoice::Auto);
    out.set_color(ColorSpec::new().set_fg(Some(color)).set_bold(true))?;
    write!(&mut out, "{}", msg)?;
    out.reset()?;

    Ok(())
}

fn color_writeln(msg: &str, color: Color) -> Result<(), anyhow::Error> {
    let mut out = StandardStream::stdout(ColorChoice::Auto);
    out.set_color(ColorSpec::new().set_fg(Some(color)).set_bold(true))?;
    writeln!(&mut out, "{}", msg)?;
    out.reset()?;

    Ok(())
}

fn main() {
    let args = Args::parse();
    let exit_code = match args.command {
        Command::New { name } => {
            match new(name) {
                Ok(_) => 0,
                Err(e) => {
                    color_write("Error: ", Color::Red).unwrap();
                    eprintln!("{e:#}");
                    1
                }
            }
        }
        Command::Run {} => match run() {
            Ok(_) => 0,
            Err(e) => {
                color_write("Error: ", Color::Red).unwrap();
                eprintln!("{e:#}");
                1
            }
        },
        Command::Build {} => match build() {
            Ok(_) => 0,
            Err(e) => {
                color_write("Error: ", Color::Red).unwrap();
                eprintln!("{e:#}");
                1
            }
        },
    };
    if exit_code != 0 {
        std::process::exit(exit_code);
    }
}
