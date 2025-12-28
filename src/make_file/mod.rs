pub mod implement;

struct MultyLinesString{
    text:Vec<String>,
}
pub struct MakeFile{
    path:String,

    compiler_and_option:MultyLinesString,
    dir_and_target:MultyLinesString,
    src_target_dependencies:MultyLinesString,
    default_target:MultyLinesString,
    connect:MultyLinesString,
    compile:MultyLinesString,
    head_file_dependencies:MultyLinesString,
    convenient_command:MultyLinesString,
}