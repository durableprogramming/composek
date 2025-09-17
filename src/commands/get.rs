use crate::{
    compose::{merge_files, ComposeFile},
    output::{format_value, OutputFormat},
    path::Path,
    Result,
};
use std::path::PathBuf;

pub struct GetCommand;

impl GetCommand {
    pub fn execute(
        files: &[PathBuf],
        path: &str,
        json: bool,
        raw: bool,
        yaml: bool,
        merge: bool,
    ) -> Result<String> {
        let format = Self::determine_format(json, raw, yaml);
        let compose_files = Self::load_files(files)?;

        if merge && files.len() > 1 {
            let merged_content = merge_files(&compose_files)?;
            let path_obj = Path::parse(path)?;
            let value = path_obj.get_value(&merged_content)?;
            format_value(&value, &format)
        } else {
            // For single file or non-merge operation, use first file
            let path_obj = Path::parse(path)?;
            let value = path_obj.get_value(&compose_files[0].content)?;
            format_value(&value, &format)
        }
    }

    fn determine_format(json: bool, raw: bool, yaml: bool) -> OutputFormat {
        if json {
            OutputFormat::Json
        } else if raw {
            OutputFormat::Raw
        } else if yaml {
            OutputFormat::Yaml
        } else {
            OutputFormat::default()
        }
    }

    fn load_files(paths: &[PathBuf]) -> Result<Vec<ComposeFile>> {
        let mut files = Vec::new();
        for path in paths {
            files.push(ComposeFile::load(path)?);
        }
        Ok(files)
    }
}
