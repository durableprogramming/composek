use crate::{ComposekError, Result};
use serde_yaml::Value as YamlValue;
use std::fs;
use std::path::{Path, PathBuf};

pub struct ComposeFile {
    pub path: PathBuf,
    pub content: YamlValue,
    pub raw_content: String,
}

impl ComposeFile {
    pub fn load(path: &Path) -> Result<Self> {
        if !path.exists() {
            return Err(ComposekError::FileNotFound {
                path: path.to_path_buf(),
            });
        }

        let raw_content = fs::read_to_string(path)?;
        let content: YamlValue = serde_yaml::from_str(&raw_content)?;

        Ok(ComposeFile {
            path: path.to_path_buf(),
            content,
            raw_content,
        })
    }

    pub fn save(&self, create_backup: bool) -> Result<()> {
        if create_backup {
            let backup_path = self.path.with_extension("yml.bak");
            fs::copy(&self.path, backup_path)?;
        }

        let yaml_str = serde_yaml::to_string(&self.content)?;
        fs::write(&self.path, yaml_str)?;
        Ok(())
    }

    pub fn merge_with(&mut self, other: &ComposeFile) -> Result<()> {
        self.content = merge_yaml_values(&self.content, &other.content)?;
        Ok(())
    }

    pub fn validate(&self) -> Result<Vec<String>> {
        let mut warnings = Vec::new();

        // Basic validation - check for required top-level keys
        if let YamlValue::Mapping(map) = &self.content {
            if !map.contains_key(YamlValue::String("version".to_string()))
                && !map.contains_key(YamlValue::String("services".to_string()))
            {
                warnings.push(
                    "Missing 'version' or 'services' key - may not be a valid Docker Compose file"
                        .to_string(),
                );
            }
        } else {
            warnings.push("Root element must be a mapping".to_string());
        }

        Ok(warnings)
    }

    pub fn strict_validate(&self) -> Result<Vec<String>> {
        // Placeholder for strict Docker Compose schema validation
        // In a full implementation, this would validate against the official schema
        let mut errors = self.validate()?;

        if let YamlValue::Mapping(map) = &self.content {
            // Check version format
            if let Some(YamlValue::String(version)) =
                map.get(YamlValue::String("version".to_string()))
            {
                if !version.starts_with("3.") && !version.starts_with("2.") {
                    errors.push(format!("Unsupported or invalid version: {version}"));
                }
            }

            // Check services structure
            if let Some(services) = map.get(YamlValue::String("services".to_string())) {
                if !services.is_mapping() {
                    errors.push("'services' must be a mapping".to_string());
                }
            }
        }

        Ok(errors)
    }
}

pub fn load_multiple_files(paths: &[PathBuf]) -> Result<Vec<ComposeFile>> {
    let mut files = Vec::new();
    for path in paths {
        files.push(ComposeFile::load(path)?);
    }
    Ok(files)
}

pub fn merge_files(files: &[ComposeFile]) -> Result<YamlValue> {
    if files.is_empty() {
        return Ok(YamlValue::Null);
    }

    let mut result = files[0].content.clone();

    for file in &files[1..] {
        result = merge_yaml_values(&result, &file.content)?;
    }

    Ok(result)
}

fn merge_yaml_values(base: &YamlValue, overlay: &YamlValue) -> Result<YamlValue> {
    match (base, overlay) {
        (YamlValue::Mapping(base_map), YamlValue::Mapping(overlay_map)) => {
            let mut result = base_map.clone();

            for (key, value) in overlay_map {
                match result.get(key) {
                    Some(existing) => {
                        result.insert(key.clone(), merge_yaml_values(existing, value)?);
                    }
                    None => {
                        result.insert(key.clone(), value.clone());
                    }
                }
            }

            Ok(YamlValue::Mapping(result))
        }
        (YamlValue::Sequence(base_seq), YamlValue::Sequence(overlay_seq)) => {
            let mut result = base_seq.clone();
            result.extend(overlay_seq.clone());
            Ok(YamlValue::Sequence(result))
        }
        _ => {
            // For non-collections, overlay wins
            Ok(overlay.clone())
        }
    }
}
