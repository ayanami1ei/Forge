pub mod file;
pub mod make_file;
use std::{env, path::PathBuf, process::Command};

use anyhow::Context;
use crate::{file::File, make_file::MakeFile};

#[test]
fn test(){
    new("test".to_string()).unwrap();
}

/*
project
├────MakeFile
├────include/
├────src/
├────build/
├────bin/
└────lib/
*/
pub fn new(name: String) -> Result<(), anyhow::Error> {
    let root = File::new(name.clone()).context("初始化项目根目录失败")?;

    root.new_as_dir("include".to_string())
        .context("failed in creating dir \"include\"")?;
    root.new_as_dir("src".to_string())
        .context("failed in creating dir \"src\"")?;
    root.new_as_dir("build".to_string())
        .context("failed in creating dir \"build\"")?;
    root.new_as_dir("bin".to_string())
        .context("failed in creating dir \"bin\"")?;
    root.new_as_dir("lib".to_string())
        .context("failed in creating dir \"lib\"")?;
    root.new_as_file("src/main.cpp".to_string())
        .context("failed in creating file \"src/main.cpp\"")?;
    root.new_as_file("src/Makefile".to_string())
        .context("failed in creating file \"src/Makefile\"")?;

    root.write_file("src/main.cpp","#include<iostream>\nint main() {\n   std::cout << \"Hello World\\n\";\n}")
    .context("failed in writing into src/main.cpp")?;

    let make_file = MakeFile::new(&format!("{}",name))?;
    make_file.save()?;

    Ok(())
}

fn find_makefile() -> Result<PathBuf, anyhow::Error> {
    let cwd = env::current_dir().context("cannot read current dir")?;
    let candidates = ["MakeFile", "Makefile", "makefile", "GNUmakefile"];
    for c in candidates {
        let p = cwd.join(c);
        if p.is_file() {
            return Ok(p);
        }
    }
    anyhow::bail!("未找到 Makefile，请在项目目录下运行或指定 Makefile 名称")
}

fn run_make(target: &str) -> Result<(), anyhow::Error> {
    let makefile = find_makefile()?;
    let dir = makefile
        .parent()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));

    let status = Command::new("make")
        .arg("-f")
        .arg(&makefile)
        .arg(target)
        .current_dir(dir)
        .status()
        .context("执行 make 失败")?;

    if !status.success() {
        anyhow::bail!("make {target} 失败，退出码 {:?}", status.code());
    }
    Ok(())
}

/// 编译但不运行（默认 debug 规则）
pub fn build() -> Result<(), anyhow::Error> {
    run_make("all")
}

/// 编译并运行（默认 debug 规则，调用 Makefile 的 run 目标）
pub fn run() -> Result<(), anyhow::Error> {
    run_make("run")
}