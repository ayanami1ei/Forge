use std::path::PathBuf;
pub mod implement;

pub struct File{
    path:String,
    cwd: PathBuf,
}