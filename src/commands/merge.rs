use crate::{
    compose::{merge_files, ComposeFile},
    Result,
};
use std::fs;
use std::path::PathBuf;

pub struct MergeCommand;

impl MergeCommand {
    pub fn execute(files: &[PathBuf], output: Option<&PathBuf>) -> Result<()> {
        let compose_files = Self::load_files(files)?;
        let merged_content = merge_files(&compose_files)?;
        let yaml_output = serde_yaml::to_string(&merged_content)?;

        match output {
            Some(output_path) => {
                fs::write(output_path, yaml_output)?;
            }
            None => {
                print!("{yaml_output}");
            }
        }

        Ok(())
    }

    fn load_files(paths: &[PathBuf]) -> Result<Vec<ComposeFile>> {
        let mut files = Vec::new();
        for path in paths {
            files.push(ComposeFile::load(path)?);
        }
        Ok(files)
    }
}
