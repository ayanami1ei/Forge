use crate::file::File;
use std::{env, fs, io};

impl File {
    pub fn new(path: String) -> Result<File, anyhow::Error> {
        let mut res = File {
            path: path.clone(),
            cwd: env::current_dir()?,
        };
        let dir = res.cwd.join(path.clone());
        fs::create_dir_all(&dir)?;
        res.cwd.push(path);

        Ok(res)
    }

    pub fn new_as_dir(&self, name: String) -> io::Result<()> {
        let dir = self.cwd.join(name);
        fs::create_dir_all(&dir)?;

        Ok(())
    }

    pub fn new_as_file(&self, name: String) -> io::Result<()> {
        let dir = self.cwd.join(name);
        fs::File::create(&dir)?;

        Ok(())
    }

    pub fn write_file(&self, path: &str, contents: &str) -> Result<(), anyhow::Error> {
        let dir =self.cwd.join(path);
        fs::write(dir, contents)?;

        Ok(())
    }
}
