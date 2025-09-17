use composek::commands::GetCommand;
use pretty_assertions::assert_eq;
use std::fs;
use std::path::PathBuf;
use tempfile::NamedTempFile;

const SAMPLE_COMPOSE: &str = r#"version: '3.8'
services:
  web:
    image: nginx:latest
    ports:
      - "80:80"
      - "443:443"
    environment:
      DEBUG: false
      DATABASE_URL: postgres://localhost/myapp
    deploy:
      replicas: 3
      restart_policy:
        condition: on-failure
  api:
    image: myapp:v1.0
    ports:
      - "3000:3000"
    environment:
      - DEBUG=true
      - API_KEY=secret123
volumes:
  data:
    driver: local
networks:
  default:
    driver: bridge
"#;

const SECOND_COMPOSE: &str = r#"version: '3.8'
services:
  web:
    image: nginx:alpine
    environment:
      DEBUG: true
      NEW_VAR: test_value
  cache:
    image: redis:latest
    ports:
      - "6379:6379"
"#;

fn create_temp_compose_file(content: &str) -> NamedTempFile {
    let file = NamedTempFile::new().expect("Failed to create temp file");
    fs::write(file.path(), content).expect("Failed to write to temp file");
    file
}

#[test]
fn test_get_simple_string_value() {
    let temp_file = create_temp_compose_file(SAMPLE_COMPOSE);
    let files = vec![temp_file.path().to_path_buf()];

    let result = GetCommand::execute(&files, "services.web.image", false, false, false, false);
    assert!(result.is_ok());
    assert_eq!(result.unwrap().trim(), "nginx:latest");
}

#[test]
fn test_get_nested_value() {
    let temp_file = create_temp_compose_file(SAMPLE_COMPOSE);
    let files = vec![temp_file.path().to_path_buf()];

    let result = GetCommand::execute(
        &files,
        "services.web.deploy.replicas",
        false,
        false,
        false,
        false,
    );
    assert!(result.is_ok());
    assert_eq!(result.unwrap().trim(), "3");
}

#[test]
fn test_get_array_element() {
    let temp_file = create_temp_compose_file(SAMPLE_COMPOSE);
    let files = vec![temp_file.path().to_path_buf()];

    let result = GetCommand::execute(&files, "services.web.ports[0]", false, false, false, false);
    assert!(result.is_ok());
    assert_eq!(result.unwrap().trim(), "80:80");
}

#[test]
fn test_get_array_full() {
    let temp_file = create_temp_compose_file(SAMPLE_COMPOSE);
    let files = vec![temp_file.path().to_path_buf()];

    let result = GetCommand::execute(&files, "services.web.ports", false, false, false, false);
    assert!(result.is_ok());
    let output = result.unwrap();
    assert!(output.contains("80:80"));
    assert!(output.contains("443:443"));
}

#[test]
fn test_get_nested_object() {
    let temp_file = create_temp_compose_file(SAMPLE_COMPOSE);
    let files = vec![temp_file.path().to_path_buf()];

    let result = GetCommand::execute(&files, "services.web.deploy", false, false, false, false);
    assert!(result.is_ok());
    let output = result.unwrap();
    assert!(output.contains("replicas: 3"));
    assert!(output.contains("restart_policy"));
    assert!(output.contains("condition: on-failure"));
}

#[test]
fn test_get_environment_mapping() {
    let temp_file = create_temp_compose_file(SAMPLE_COMPOSE);
    let files = vec![temp_file.path().to_path_buf()];

    let result = GetCommand::execute(
        &files,
        "services.web.environment.DEBUG",
        false,
        false,
        false,
        false,
    );
    assert!(result.is_ok());
    assert_eq!(result.unwrap().trim(), "false");
}

#[test]
fn test_get_json_output() {
    let temp_file = create_temp_compose_file(SAMPLE_COMPOSE);
    let files = vec![temp_file.path().to_path_buf()];

    let result = GetCommand::execute(
        &files,
        "services.web.deploy.replicas",
        true,
        false,
        false,
        false,
    );
    assert!(result.is_ok());
    assert_eq!(result.unwrap().trim(), "3");
}

#[test]
fn test_get_raw_output() {
    let temp_file = create_temp_compose_file(SAMPLE_COMPOSE);
    let files = vec![temp_file.path().to_path_buf()];

    let result = GetCommand::execute(&files, "services.web.image", false, true, false, false);
    assert!(result.is_ok());
    assert_eq!(result.unwrap().trim(), "nginx:latest");
}

#[test]
fn test_get_yaml_output() {
    let temp_file = create_temp_compose_file(SAMPLE_COMPOSE);
    let files = vec![temp_file.path().to_path_buf()];

    let result = GetCommand::execute(&files, "services.web.image", false, false, true, false);
    assert!(result.is_ok());
    assert_eq!(result.unwrap().trim(), "nginx:latest");
}

#[test]
fn test_get_nonexistent_path() {
    let temp_file = create_temp_compose_file(SAMPLE_COMPOSE);
    let files = vec![temp_file.path().to_path_buf()];

    let result = GetCommand::execute(&files, "services.web.imagen", false, false, false, false);
    assert!(result.is_err());
    let error = result.unwrap_err();
    assert!(error.to_string().contains("Path not found"));
}

#[test]
fn test_get_nonexistent_file() {
    let files = vec![PathBuf::from("/nonexistent/docker-compose.yml")];

    let result = GetCommand::execute(&files, "services.web.image", false, false, false, false);
    assert!(result.is_err());
    let error = result.unwrap_err();
    assert!(error.to_string().contains("Cannot open file"));
}

#[test]
fn test_get_array_out_of_bounds() {
    let temp_file = create_temp_compose_file(SAMPLE_COMPOSE);
    let files = vec![temp_file.path().to_path_buf()];

    let result = GetCommand::execute(&files, "services.web.ports[10]", false, false, false, false);
    assert!(result.is_err());
    let error = result.unwrap_err();
    assert!(error.to_string().contains("Path not found"));
}

#[test]
fn test_get_merge_multiple_files() {
    let temp_file1 = create_temp_compose_file(SAMPLE_COMPOSE);
    let temp_file2 = create_temp_compose_file(SECOND_COMPOSE);
    let files = vec![
        temp_file1.path().to_path_buf(),
        temp_file2.path().to_path_buf(),
    ];

    // Test that merge gives us the overridden value
    let result = GetCommand::execute(&files, "services.web.image", false, false, false, true);
    assert!(result.is_ok());
    assert_eq!(result.unwrap().trim(), "nginx:alpine");
}

#[test]
fn test_get_merge_new_service() {
    let temp_file1 = create_temp_compose_file(SAMPLE_COMPOSE);
    let temp_file2 = create_temp_compose_file(SECOND_COMPOSE);
    let files = vec![
        temp_file1.path().to_path_buf(),
        temp_file2.path().to_path_buf(),
    ];

    // Test that merge includes new services from second file
    let result = GetCommand::execute(&files, "services.cache.image", false, false, false, true);
    assert!(result.is_ok());
    assert_eq!(result.unwrap().trim(), "redis:latest");
}

#[test]
fn test_get_complex_path_with_dots_in_env_var() {
    let complex_compose = r#"version: '3.8'
services:
  web:
    environment:
      "SPRING_DATASOURCE_URL": "jdbc:mysql://localhost:3306/app"
      "LOG_LEVEL": "debug"
"#;
    let temp_file = create_temp_compose_file(complex_compose);
    let files = vec![temp_file.path().to_path_buf()];

    let result = GetCommand::execute(
        &files,
        "services.web.environment.LOG_LEVEL",
        false,
        false,
        false,
        false,
    );
    assert!(result.is_ok());
    assert_eq!(result.unwrap().trim(), "debug");
}

#[test]
fn test_get_volume_configuration() {
    let temp_file = create_temp_compose_file(SAMPLE_COMPOSE);
    let files = vec![temp_file.path().to_path_buf()];

    let result = GetCommand::execute(&files, "volumes.data.driver", false, false, false, false);
    assert!(result.is_ok());
    assert_eq!(result.unwrap().trim(), "local");
}

#[test]
fn test_get_network_configuration() {
    let temp_file = create_temp_compose_file(SAMPLE_COMPOSE);
    let files = vec![temp_file.path().to_path_buf()];

    let result = GetCommand::execute(
        &files,
        "networks.default.driver",
        false,
        false,
        false,
        false,
    );
    assert!(result.is_ok());
    assert_eq!(result.unwrap().trim(), "bridge");
}
