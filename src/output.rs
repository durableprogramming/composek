use crate::Result;
use serde_json::Value as JsonValue;
use serde_yaml::Value as YamlValue;

#[derive(Debug, Clone)]
#[derive(Default)]
pub enum OutputFormat {
    Json,
    #[default]
    Yaml,
    Raw,
}


pub fn format_value(value: &YamlValue, format: &OutputFormat) -> Result<String> {
    match format {
        OutputFormat::Json => {
            let json_value: JsonValue = serde_json::from_str(&serde_json::to_string(&value)?)?;
            Ok(serde_json::to_string_pretty(&json_value)?)
        }
        OutputFormat::Yaml => Ok(serde_yaml::to_string(value)?.trim_end().to_string()),
        OutputFormat::Raw => match value {
            YamlValue::String(s) => Ok(s.clone()),
            YamlValue::Number(n) => Ok(n.to_string()),
            YamlValue::Bool(b) => Ok(b.to_string()),
            YamlValue::Null => Ok("null".to_string()),
            _ => Ok(serde_yaml::to_string(value)?.trim_end().to_string()),
        },
    }
}
