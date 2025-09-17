use crate::{template::TemplateEngine, Result};
use std::fs;
use std::path::PathBuf;

pub struct TemplateCommand;

impl TemplateCommand {
    pub fn execute(file: &PathBuf, var_strings: &[String], output: Option<&PathBuf>) -> Result<()> {
        let template_content = fs::read_to_string(file)?;
        let engine = TemplateEngine::new();
        let variables = TemplateEngine::parse_variables(var_strings)?;

        let rendered = engine.render(&template_content, &variables)?;

        match output {
            Some(output_path) => {
                fs::write(output_path, rendered)?;
            }
            None => {
                print!("{rendered}");
            }
        }

        Ok(())
    }
}
