use crate::{
    compose::ComposeFile,
    path::{parse_value, Path},
    Result,
};
use std::path::Path as StdPath;

pub struct SetCommand;

impl SetCommand {
    pub fn execute(file: &StdPath, path: &str, value: &str, no_backup: bool) -> Result<()> {
        let mut compose_file = ComposeFile::load(file)?;
        let path_obj = Path::parse(path)?;
        let yaml_value = parse_value(value);

        path_obj.set_value(&mut compose_file.content, yaml_value)?;
        compose_file.save(!no_backup)?;

        Ok(())
    }
}
