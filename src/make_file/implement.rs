use crate::make_file::{MakeFile, MultyLinesString};
use std::{fs, path::Path, process::Command};

impl MultyLinesString {
    pub fn push(&mut self, new: String) {
        self.text.push(new);
    }

    pub fn new() -> MultyLinesString {
        MultyLinesString {
            text: Vec::<String>::new(),
        }
    }

    pub fn push_str(&mut self, new: &str) {
        self.text.push(new.to_string());
    }

    pub fn extend<I>(&mut self, lines: I)
    where
        I: IntoIterator,
        I::Item: Into<String>,
    {
        for l in lines {
            self.text.push(l.into());
        }
    }
}

impl std::fmt::Display for MultyLinesString {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for s in self.text.clone() {
            writeln!(f, "{}", s)?;
        }

        write!(f, "")
    }
}

impl MakeFile {
    fn exists(cmd: &str) -> bool {
        Command::new("sh")
            .arg("-c")
            .arg(format!("command -v {cmd}"))
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }

    fn preflight() -> Result<(), anyhow::Error> {
        let must = ["make", "pkg-config"];
        for m in must {
            if !Self::exists(m) {
                anyhow::bail!("cannot find demanding depandencise: {m}");
            }
        }
        Ok(())
    }

    fn ensure_dirs(dirs: &[&str]) -> std::io::Result<()> {
        for d in dirs {
            if !Path::new(d).exists() {
                fs::create_dir_all(d)?;
            }
        }
        Ok(())
    }

    fn has_pkg(name: &str) -> bool {
        Command::new("pkg-config")
            .arg("--exists")
            .arg(name)
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }

    pub fn new(path: &str) -> Result<MakeFile, anyhow::Error> {
        Self::preflight()?;
        let mut res=MakeFile {
            path: path.to_string(),
            compiler_and_option: MultyLinesString::new(),
            dir_and_target: MultyLinesString::new(),
            src_target_dependencies: MultyLinesString::new(),
            default_target: MultyLinesString::new(),
            connect: MultyLinesString::new(),
            compile: MultyLinesString::new(),
            head_file_dependencies: MultyLinesString::new(),
            convenient_command: MultyLinesString::new(),
        };

        let mut cxx=String::new();
        for m in ["g++,gcc","clang++"]{
            if Self::exists(m){
                cxx=m.to_string();
                break;
            }
        }

        res.init_default(&cxx);
        Ok(res)
    }

    // 追加到各个分区的便捷方法
    pub fn add_compiler_and_option(&mut self, line: &str) {
        self.compiler_and_option.push_str(line);
    }
    pub fn add_dir_and_target(&mut self, line: &str) {
        self.dir_and_target.push_str(line);
    }
    pub fn add_src_target_dependencies(&mut self, line: &str) {
        self.src_target_dependencies.push_str(line);
    }
    pub fn add_default_target(&mut self, line: &str) {
        self.default_target.push_str(line);
    }
    pub fn add_connect(&mut self, line: &str) {
        self.connect.push_str(line);
    }
    pub fn add_compile(&mut self, line: &str) {
        self.compile.push_str(line);
    }
    pub fn add_head_file_dependencies(&mut self, line: &str) {
        self.head_file_dependencies.push_str(line);
    }
    pub fn add_convenient_command(&mut self, line: &str) {
        self.convenient_command.push_str(line);
    }

    // 使用常见模板填充各分区（cxx: g++/clang++/c++）
    pub fn init_default(&mut self, cxx: &str) {
        // 编译器与选项
        self.compiler_and_option.extend([
            format!("CXX      := {}", cxx),
            "CXXFLAGS := -std=c++17 -O2 -g -Wall -Wextra -MMD -MP".into(),
            "LDFLAGS  :=".into(),
            "LDLIBS   :=".into(),
            "".into(),
        ]);

        // 目录与目标
        self.dir_and_target.extend(vec![
            "SRCDIR   := src",
            "INCDIR   := include",
            "BUILDDIR := build",
            "BINDIR   := bin",
            &format!("TARGET   := {}",self.path),
            "",
        ]);

        // 源、对象与依赖文件集合
        self.src_target_dependencies.extend([
            "SOURCES  := $(shell find $(SRCDIR) -name '*.cpp')",
            "OBJECTS  := $(patsubst $(SRCDIR)/%.cpp,$(BUILDDIR)/%.o,$(SOURCES))",
            "DEPS     := $(OBJECTS:.o=.d)",
            "",
        ]);

        // 默认目标
        self.default_target.extend([
            ".PHONY: all",
            "all: $(BINDIR)/$(TARGET)",
            "",
        ]);

        // 链接（connect）：$@, $^ 等自动变量
        self.connect.extend([
            "$(BINDIR)/$(TARGET): $(OBJECTS)",
            "\t@mkdir -p $(dir $@)".into(),
            "\t$(CXX) $(OBJECTS) $(LDFLAGS) $(LDLIBS) -o $@",
            "",
        ]);

        // 编译（compile）：生成 .o 和 .d
        self.compile.extend([
            "$(BUILDDIR)/%.o: $(SRCDIR)/%.cpp",
            "\t@mkdir -p $(dir $@)".into(),
            "\t$(CXX) $(CXXFLAGS) -I$(INCDIR) -c $< -o $@",
            "",
        ]);

        // 头文件依赖自动包含
        self.head_file_dependencies
            .extend(["-include $(DEPS)", ""]);

        // 便捷命令
        self.convenient_command.extend([
            ".PHONY: run clean",
            "run: all",
            "\t./$(BINDIR)/$(TARGET)",
            "",
            "clean:",
            "\trm -rf $(BUILDDIR) $(BINDIR)",
        ]);
    }

    // 渲染为完整 Makefile 文本
    pub fn render(&self) -> String {
        let mut out = String::new();
        out.push_str("# Auto-generated by Forge\n");
        out.push_str(&self.compiler_and_option.to_string());
        out.push_str(&self.dir_and_target.to_string());
        out.push_str(&self.src_target_dependencies.to_string());
        out.push_str(&self.default_target.to_string());
        out.push_str(&self.connect.to_string());
        out.push_str(&self.compile.to_string());
        out.push_str(&self.head_file_dependencies.to_string());
        out.push_str(&self.convenient_command.to_string());
        out
    }

    // 将渲染结果写入到 path 指定的 Makefile
    pub fn save(&self) -> std::io::Result<()> {
        fs::write(&format!("{}/Makefile",self.path), self.render())
    }
}
