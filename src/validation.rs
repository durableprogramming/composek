use crate::Result;
use serde_yaml::Value as YamlValue;

pub fn validate_compose_basic(content: &YamlValue) -> Result<Vec<String>> {
    let mut errors = Vec::new();

    match content {
        YamlValue::Mapping(map) => {
            // Check for required top-level structure
            if !map.contains_key(YamlValue::String("services".to_string())) {
                errors.push("Missing required 'services' section".to_string());
            }

            // Validate services section if present
            if let Some(services) = map.get(YamlValue::String("services".to_string())) {
                match services {
                    YamlValue::Mapping(services_map) => {
                        for (service_name, service_config) in services_map {
                            if let YamlValue::String(name) = service_name {
                                validate_service(name, service_config, &mut errors);
                            }
                        }
                    }
                    _ => {
                        errors.push("'services' must be a mapping".to_string());
                    }
                }
            }
        }
        _ => {
            errors.push("Docker Compose file must be a YAML mapping".to_string());
        }
    }

    Ok(errors)
}

pub fn validate_compose_strict(content: &YamlValue) -> Result<Vec<String>> {
    let mut errors = validate_compose_basic(content)?;

    if let YamlValue::Mapping(map) = content {
        // Check version
        match map.get(YamlValue::String("version".to_string())) {
            Some(YamlValue::String(version)) => {
                if !is_supported_version(version) {
                    errors.push(format!("Unsupported Docker Compose version: {version}"));
                }
            }
            Some(_) => {
                errors.push("'version' must be a string".to_string());
            }
            None => {
                errors.push("Missing 'version' field (required for strict validation)".to_string());
            }
        }
    }

    Ok(errors)
}

fn validate_service(service_name: &str, service_config: &YamlValue, errors: &mut Vec<String>) {
    match service_config {
        YamlValue::Mapping(config_map) => {
            // Validate required or common service fields
            validate_service_image(service_name, config_map, errors);
            validate_service_ports(service_name, config_map, errors);
            validate_service_environment(service_name, config_map, errors);
        }
        _ => {
            errors.push(format!(
                "Service '{service_name}' configuration must be a mapping"
            ));
        }
    }
}

fn validate_service_image(
    service_name: &str,
    config: &serde_yaml::Mapping,
    errors: &mut Vec<String>,
) {
    if let Some(image) = config.get(YamlValue::String("image".to_string())) {
        match image {
            YamlValue::String(image_str) => {
                if image_str.is_empty() {
                    errors.push(format!("Service '{service_name}': image cannot be empty"));
                }
            }
            _ => {
                errors.push(format!(
                    "Service '{service_name}': image must be a string"
                ));
            }
        }
    }
}

fn validate_service_ports(
    service_name: &str,
    config: &serde_yaml::Mapping,
    errors: &mut Vec<String>,
) {
    if let Some(ports) = config.get(YamlValue::String("ports".to_string())) {
        match ports {
            YamlValue::Sequence(port_list) => {
                for (index, port) in port_list.iter().enumerate() {
                    match port {
                        YamlValue::String(_) | YamlValue::Number(_) => {
                            // Valid port format - would need more detailed validation in full implementation
                        }
                        YamlValue::Mapping(_) => {
                            // Long form port mapping - would validate structure in full implementation
                        }
                        _ => {
                            errors.push(format!(
                                "Service '{service_name}': port[{index}] must be string, number, or mapping"
                            ));
                        }
                    }
                }
            }
            _ => {
                errors.push(format!(
                    "Service '{service_name}': ports must be a sequence"
                ));
            }
        }
    }
}

fn validate_service_environment(
    service_name: &str,
    config: &serde_yaml::Mapping,
    errors: &mut Vec<String>,
) {
    if let Some(environment) = config.get(YamlValue::String("environment".to_string())) {
        match environment {
            YamlValue::Mapping(_) => {
                // Valid - environment as mapping
            }
            YamlValue::Sequence(_) => {
                // Valid - environment as list
            }
            _ => {
                errors.push(format!(
                    "Service '{service_name}': environment must be a mapping or sequence"
                ));
            }
        }
    }
}

fn is_supported_version(version: &str) -> bool {
    matches!(
        version,
        "3.0"
            | "3.1"
            | "3.2"
            | "3.3"
            | "3.4"
            | "3.5"
            | "3.6"
            | "3.7"
            | "3.8"
            | "3.9"
            | "2.0"
            | "2.1"
            | "2.2"
            | "2.3"
            | "2.4"
    )
}
