use crate::{
    compose::ComposeFile,
    validation::{validate_compose_basic, validate_compose_strict},
    Result,
};
use std::path::PathBuf;

pub struct ValidateCommand;

impl ValidateCommand {
    pub fn execute(files: &[PathBuf], strict: bool) -> Result<bool> {
        let mut all_valid = true;

        for file_path in files {
            let compose_file = ComposeFile::load(file_path)?;
            let errors = if strict {
                validate_compose_strict(&compose_file.content)?
            } else {
                validate_compose_basic(&compose_file.content)?
            };

            if !errors.is_empty() {
                all_valid = false;
                println!("Validation errors in {}:", file_path.display());
                for error in errors {
                    println!("  - {error}");
                }
            } else {
                println!("{}: Valid", file_path.display());
            }
        }

        Ok(all_valid)
    }
}
