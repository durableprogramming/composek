use composek::commands::TemplateCommand;
use std::fs;
use tempfile::{tempdir, NamedTempFile};

const TEMPLATE_COMPOSE: &str = r#"version: '3.8'
services:
  web:
    image: {{IMAGE_TAG}}
    ports:
      - "{{HOST_PORT}}:80"
    environment:
      DEBUG: {{DEBUG}}
      DATABASE_URL: {{DATABASE_URL}}
      LOG_LEVEL: {{LOG_LEVEL}}
  api:
    image: myapp:{{VERSION}}
    environment:
      API_KEY: {{API_KEY}}
      REDIS_URL: {{REDIS_URL}}
volumes:
  data:
    driver: {{VOLUME_DRIVER}}
"#;

const COMPLEX_TEMPLATE: &str = r#"version: '3.8'
services:
  {{SERVICE_NAME}}:
    image: {{IMAGE_REGISTRY}}/{{IMAGE_NAME}}:{{IMAGE_TAG}}
    ports:
      - "{{EXTERNAL_PORT}}:{{INTERNAL_PORT}}"
    environment:
      APP_ENV: {{ENVIRONMENT}}
      {{#if USE_DATABASE}}
      DATABASE_URL: {{DATABASE_URL}}
      {{/if}}
      {{#each FEATURE_FLAGS}}
      {{@key}}: {{this}}
      {{/each}}
    deploy:
      replicas: {{REPLICAS}}
      {{#if PRODUCTION}}
      resources:
        limits:
          memory: {{MEMORY_LIMIT}}
          cpus: '{{CPU_LIMIT}}'
      {{/if}}
"#;

const INVALID_TEMPLATE: &str = r#"version: '3.8'
services:
  web:
    image: {{UNCLOSED_TAG
    ports:
      - "80:80"
"#;

fn create_temp_template_file(content: &str) -> NamedTempFile {
    let file = NamedTempFile::new().expect("Failed to create temp file");
    fs::write(file.path(), content).expect("Failed to write to temp file");
    file
}

#[test]
fn test_template_basic_substitution() {
    let temp_template = create_temp_template_file(TEMPLATE_COMPOSE);
    let temp_dir = tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("output.yml");

    let variables = vec![
        "IMAGE_TAG=nginx:alpine".to_string(),
        "HOST_PORT=8080".to_string(),
        "DEBUG=true".to_string(),
        "DATABASE_URL=postgres://localhost/app".to_string(),
        "LOG_LEVEL=debug".to_string(),
        "VERSION=v2.0".to_string(),
        "API_KEY=secret123".to_string(),
        "REDIS_URL=redis://localhost:6379".to_string(),
        "VOLUME_DRIVER=local".to_string(),
    ];

    let result = TemplateCommand::execute(
        &temp_template.path().to_path_buf(),
        &variables,
        Some(&output_path),
    );
    assert!(result.is_ok(), "Template command should succeed");

    let output_content = fs::read_to_string(&output_path).expect("Should read output file");

    // Verify substitutions
    assert!(
        output_content.contains("image: nginx:alpine"),
        "Should substitute IMAGE_TAG"
    );
    assert!(
        output_content.contains("- \"8080:80\""),
        "Should substitute HOST_PORT"
    );
    assert!(
        output_content.contains("DEBUG: true"),
        "Should substitute DEBUG"
    );
    assert!(
        output_content.contains("postgres://localhost/app"),
        "Should substitute DATABASE_URL"
    );
    assert!(
        output_content.contains("LOG_LEVEL: debug"),
        "Should substitute LOG_LEVEL"
    );
    assert!(
        output_content.contains("myapp:v2.0"),
        "Should substitute VERSION"
    );
    assert!(
        output_content.contains("API_KEY: secret123"),
        "Should substitute API_KEY"
    );
    assert!(
        output_content.contains("redis://localhost:6379"),
        "Should substitute REDIS_URL"
    );
    assert!(
        output_content.contains("driver: local"),
        "Should substitute VOLUME_DRIVER"
    );
}

#[test]
fn test_template_output_to_stdout() {
    let temp_template = create_temp_template_file(TEMPLATE_COMPOSE);

    let variables = vec![
        "IMAGE_TAG=nginx:latest".to_string(),
        "HOST_PORT=80".to_string(),
        "DEBUG=false".to_string(),
        "DATABASE_URL=postgres://prod/app".to_string(),
        "LOG_LEVEL=warn".to_string(),
        "VERSION=v1.0".to_string(),
        "API_KEY=prod456".to_string(),
        "REDIS_URL=redis://prod:6379".to_string(),
        "VOLUME_DRIVER=nfs".to_string(),
    ];

    // Output to stdout (None output path)
    let result = TemplateCommand::execute(&temp_template.path().to_path_buf(), &variables, None);
    assert!(result.is_ok(), "Template command should succeed");
}

#[test]
fn test_template_missing_variables() {
    let temp_template = create_temp_template_file(TEMPLATE_COMPOSE);
    let temp_dir = tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("output.yml");

    // Only provide some variables
    let variables = vec![
        "IMAGE_TAG=nginx:alpine".to_string(),
        "HOST_PORT=8080".to_string(),
    ];

    let result = TemplateCommand::execute(
        &temp_template.path().to_path_buf(),
        &variables,
        Some(&output_path),
    );
    assert!(result.is_ok(), "Template command should succeed");

    let output_content = fs::read_to_string(&output_path).expect("Should read output file");

    // Provided variables should be substituted
    assert!(
        output_content.contains("image: nginx:alpine"),
        "Should substitute provided IMAGE_TAG"
    );
    assert!(
        output_content.contains("- \"8080:80\""),
        "Should substitute provided HOST_PORT"
    );

    // Missing variables should remain as placeholders (handlebars behavior)
    // This depends on the handlebars configuration - strict mode would error
}

#[test]
fn test_template_empty_variables() {
    let simple_template = r#"version: '3.8'
services:
  web:
    image: nginx:latest
"#;

    let temp_template = create_temp_template_file(simple_template);
    let temp_dir = tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("output.yml");

    let variables = vec![];

    let result = TemplateCommand::execute(
        &temp_template.path().to_path_buf(),
        &variables,
        Some(&output_path),
    );
    assert!(
        result.is_ok(),
        "Template command should succeed with no variables"
    );

    let output_content = fs::read_to_string(&output_path).expect("Should read output file");
    assert!(
        output_content.contains("nginx:latest"),
        "Should preserve non-template content"
    );
}

#[test]
fn test_template_invalid_variable_format() {
    let temp_template = create_temp_template_file(TEMPLATE_COMPOSE);

    let variables = vec![
        "IMAGE_TAG=nginx:alpine".to_string(),
        "INVALID_FORMAT".to_string(), // Missing equals sign
    ];

    let result = TemplateCommand::execute(&temp_template.path().to_path_buf(), &variables, None);
    assert!(result.is_err(), "Should fail with invalid variable format");
    let error = result.unwrap_err();
    assert!(error.to_string().contains("Invalid variable format"));
}

#[test]
fn test_template_nonexistent_file() {
    use std::path::PathBuf;

    let file_path = PathBuf::from("/nonexistent/template.yml");
    let variables = vec!["VAR=value".to_string()];

    let result = TemplateCommand::execute(&file_path, &variables, None);
    assert!(result.is_err(), "Should fail for nonexistent file");
}

#[test]
fn test_template_special_characters_in_values() {
    let temp_template = create_temp_template_file(TEMPLATE_COMPOSE);
    let temp_dir = tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("output.yml");

    let variables = vec![
        "IMAGE_TAG=registry.example.com:5000/app:v1.0".to_string(),
        "HOST_PORT=8080".to_string(),
        "DEBUG=true".to_string(),
        "DATABASE_URL=postgres://user:p@ssw0rd@host:5432/db?sslmode=require".to_string(),
        "LOG_LEVEL=info".to_string(),
        "VERSION=v1.0-beta.1".to_string(),
        "API_KEY=sk-1234567890abcdef".to_string(),
        "REDIS_URL=redis://user:password@host:6379/0".to_string(),
        "VOLUME_DRIVER=local".to_string(),
    ];

    let result = TemplateCommand::execute(
        &temp_template.path().to_path_buf(),
        &variables,
        Some(&output_path),
    );
    assert!(result.is_ok(), "Template command should succeed");

    let output_content = fs::read_to_string(&output_path).expect("Should read output file");
    assert!(
        output_content.contains("registry.example.com:5000/app:v1.0"),
        "Should handle registry URL"
    );
    assert!(
        output_content.contains("p@ssw0rd"),
        "Should handle special characters in passwords"
    );
    assert!(
        output_content.contains("v1.0-beta.1"),
        "Should handle version with dashes and dots"
    );
}

#[test]
fn test_template_boolean_and_numeric_values() {
    let temp_template = create_temp_template_file(TEMPLATE_COMPOSE);
    let temp_dir = tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("output.yml");

    let variables = vec![
        "IMAGE_TAG=nginx:alpine".to_string(),
        "HOST_PORT=443".to_string(),
        "DEBUG=false".to_string(), // boolean
        "DATABASE_URL=postgres://localhost/app".to_string(),
        "LOG_LEVEL=error".to_string(),
        "VERSION=1.0".to_string(), // numeric
        "API_KEY=abc123".to_string(),
        "REDIS_URL=redis://localhost:6379".to_string(),
        "VOLUME_DRIVER=local".to_string(),
    ];

    let result = TemplateCommand::execute(
        &temp_template.path().to_path_buf(),
        &variables,
        Some(&output_path),
    );
    assert!(result.is_ok(), "Template command should succeed");

    let output_content = fs::read_to_string(&output_path).expect("Should read output file");
    assert!(
        output_content.contains("DEBUG: false"),
        "Should preserve boolean false"
    );
    assert!(
        output_content.contains("myapp:1.0"),
        "Should handle numeric version"
    );
    assert!(
        output_content.contains("- \"443:80\""),
        "Should handle numeric port"
    );
}

#[test]
fn test_template_quoted_values() {
    let temp_template = create_temp_template_file(TEMPLATE_COMPOSE);
    let temp_dir = tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("output.yml");

    let variables = vec![
        "IMAGE_TAG=\"nginx:alpine\"".to_string(), // Quoted value
        "HOST_PORT=8080".to_string(),
        "DEBUG=\"true\"".to_string(), // Quoted boolean
        "DATABASE_URL=postgres://localhost/app".to_string(),
        "LOG_LEVEL=\"debug\"".to_string(), // Quoted string
        "VERSION=v1.0".to_string(),
        "API_KEY=secret123".to_string(),
        "REDIS_URL=redis://localhost:6379".to_string(),
        "VOLUME_DRIVER=local".to_string(),
    ];

    let result = TemplateCommand::execute(
        &temp_template.path().to_path_buf(),
        &variables,
        Some(&output_path),
    );
    assert!(result.is_ok(), "Template command should succeed");

    let output_content = fs::read_to_string(&output_path).expect("Should read output file");
    assert!(
        output_content.contains("nginx:alpine"),
        "Should handle quoted image value"
    );
    assert!(
        output_content.contains("DEBUG: \"true\""),
        "Should preserve quoted boolean"
    );
    assert!(
        output_content.contains("LOG_LEVEL: \"debug\""),
        "Should preserve quoted string"
    );
}

#[test]
fn test_template_multiple_same_variable() {
    let multi_var_template = r#"version: '3.8'
services:
  web:
    image: {{IMAGE_TAG}}
  api:
    image: {{IMAGE_TAG}}
  worker:
    image: {{IMAGE_TAG}}
"#;

    let temp_template = create_temp_template_file(multi_var_template);
    let temp_dir = tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("output.yml");

    let variables = vec!["IMAGE_TAG=myapp:v1.0".to_string()];

    let result = TemplateCommand::execute(
        &temp_template.path().to_path_buf(),
        &variables,
        Some(&output_path),
    );
    assert!(result.is_ok(), "Template command should succeed");

    let output_content = fs::read_to_string(&output_path).expect("Should read output file");

    // All instances should be replaced
    let tag_count = output_content.matches("myapp:v1.0").count();
    assert_eq!(tag_count, 3, "Should replace all instances of the variable");
}

#[test]
fn test_template_preserve_yaml_structure() {
    let temp_template = create_temp_template_file(TEMPLATE_COMPOSE);
    let temp_dir = tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("output.yml");

    let variables = vec![
        "IMAGE_TAG=nginx:alpine".to_string(),
        "HOST_PORT=8080".to_string(),
        "DEBUG=true".to_string(),
        "DATABASE_URL=postgres://localhost/app".to_string(),
        "LOG_LEVEL=debug".to_string(),
        "VERSION=v2.0".to_string(),
        "API_KEY=secret123".to_string(),
        "REDIS_URL=redis://localhost:6379".to_string(),
        "VOLUME_DRIVER=local".to_string(),
    ];

    let result = TemplateCommand::execute(
        &temp_template.path().to_path_buf(),
        &variables,
        Some(&output_path),
    );
    assert!(result.is_ok(), "Template command should succeed");

    let output_content = fs::read_to_string(&output_path).expect("Should read output file");

    // Verify it's valid YAML structure
    let _parsed: serde_yaml::Value =
        serde_yaml::from_str(&output_content).expect("Output should be valid YAML");

    // Should maintain compose structure
    assert!(
        output_content.contains("version:"),
        "Should have version section"
    );
    assert!(
        output_content.contains("services:"),
        "Should have services section"
    );
    assert!(
        output_content.contains("volumes:"),
        "Should have volumes section"
    );
}
