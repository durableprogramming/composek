use crate::{ComposekError, Result};
use handlebars::{no_escape, Handlebars};
use serde_json::json;
use std::collections::HashMap;

pub struct TemplateEngine {
    handlebars: Handlebars<'static>,
}

impl Default for TemplateEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl TemplateEngine {
    pub fn new() -> Self {
        let mut handlebars = Handlebars::new();
        handlebars.register_escape_fn(no_escape);

        TemplateEngine { handlebars }
    }

    pub fn render(&self, template: &str, variables: &HashMap<String, String>) -> Result<String> {
        let context = json!(variables);
        Ok(self.handlebars.render_template(template, &context)?)
    }

    pub fn parse_variables(var_strings: &[String]) -> Result<HashMap<String, String>> {
        let mut variables = HashMap::new();

        for var_str in var_strings {
            if let Some((key, value)) = var_str.split_once('=') {
                variables.insert(key.to_string(), value.to_string());
            } else {
                return Err(ComposekError::General {
                    message: format!("Invalid variable format: {var_str}. Expected KEY=value"),
                });
            }
        }

        Ok(variables)
    }
}
