use composek::commands::{GetCommand, SetCommand};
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
    environment:
      - DEBUG=true
      - API_KEY=secret123
volumes:
  data:
    driver: local
"#;

fn create_temp_compose_file(content: &str) -> NamedTempFile {
    let file = NamedTempFile::new().expect("Failed to create temp file");
    fs::write(file.path(), content).expect("Failed to write to temp file");
    file
}

#[test]
fn test_set_simple_string_value() {
    let temp_file = create_temp_compose_file(SAMPLE_COMPOSE);
    let file_path = temp_file.path().to_path_buf();

    // Set new image value
    let result = SetCommand::execute(&file_path, "services.web.image", "nginx:alpine", true);
    assert!(result.is_ok(), "Set command should succeed");

    // Verify the change
    let files = vec![file_path];
    let get_result = GetCommand::execute(&files, "services.web.image", false, true, false, false);
    assert!(get_result.is_ok());
    assert_eq!(get_result.unwrap().trim(), "nginx:alpine");
}

#[test]
fn test_set_numeric_value() {
    let temp_file = create_temp_compose_file(SAMPLE_COMPOSE);
    let file_path = temp_file.path().to_path_buf();

    // Set new replicas value
    let result = SetCommand::execute(&file_path, "services.web.deploy.replicas", "5", true);
    assert!(result.is_ok(), "Set command should succeed");

    // Verify the change
    let files = vec![file_path];
    let get_result = GetCommand::execute(
        &files,
        "services.web.deploy.replicas",
        false,
        true,
        false,
        false,
    );
    assert!(get_result.is_ok());
    assert_eq!(get_result.unwrap().trim(), "5");
}

#[test]
fn test_set_boolean_value() {
    let temp_file = create_temp_compose_file(SAMPLE_COMPOSE);
    let file_path = temp_file.path().to_path_buf();

    // Set environment variable to true
    let result = SetCommand::execute(&file_path, "services.web.environment.DEBUG", "true", true);
    assert!(result.is_ok(), "Set command should succeed");

    // Verify the change
    let files = vec![file_path];
    let get_result = GetCommand::execute(
        &files,
        "services.web.environment.DEBUG",
        false,
        true,
        false,
        false,
    );
    assert!(get_result.is_ok());
    assert_eq!(get_result.unwrap().trim(), "true");
}

#[test]
fn test_set_new_environment_variable() {
    let temp_file = create_temp_compose_file(SAMPLE_COMPOSE);
    let file_path = temp_file.path().to_path_buf();

    // Add new environment variable
    let result = SetCommand::execute(
        &file_path,
        "services.web.environment.NEW_VAR",
        "test_value",
        true,
    );
    assert!(result.is_ok(), "Set command should succeed");

    // Verify the addition
    let files = vec![file_path];
    let get_result = GetCommand::execute(
        &files,
        "services.web.environment.NEW_VAR",
        false,
        true,
        false,
        false,
    );
    assert!(get_result.is_ok());
    assert_eq!(get_result.unwrap().trim(), "test_value");
}

#[test]
fn test_set_array_element() {
    let temp_file = create_temp_compose_file(SAMPLE_COMPOSE);
    let file_path = temp_file.path().to_path_buf();

    // Update first port mapping
    let result = SetCommand::execute(&file_path, "services.web.ports[0]", "8080:80", true);
    assert!(result.is_ok(), "Set command should succeed");

    // Verify the change
    let files = vec![file_path];
    let get_result =
        GetCommand::execute(&files, "services.web.ports[0]", false, false, false, false);
    assert!(get_result.is_ok());
    assert!(get_result.unwrap().contains("8080:80"));
}

#[test]
fn test_set_array_element_beyond_length() {
    let temp_file = create_temp_compose_file(SAMPLE_COMPOSE);
    let file_path = temp_file.path().to_path_buf();

    // Set element beyond current array length
    let result = SetCommand::execute(&file_path, "services.web.ports[5]", "9000:9000", true);
    assert!(result.is_ok(), "Set command should succeed");

    // Verify the change
    let files = vec![file_path];
    let get_result =
        GetCommand::execute(&files, "services.web.ports[5]", false, false, false, false);
    assert!(get_result.is_ok());
    assert!(get_result.unwrap().contains("9000:9000"));
}

#[test]
fn test_set_nested_value() {
    let temp_file = create_temp_compose_file(SAMPLE_COMPOSE);
    let file_path = temp_file.path().to_path_buf();

    // Update nested restart policy
    let result = SetCommand::execute(
        &file_path,
        "services.web.deploy.restart_policy.condition",
        "any",
        true,
    );
    assert!(result.is_ok(), "Set command should succeed");

    // Verify the change
    let files = vec![file_path];
    let get_result = GetCommand::execute(
        &files,
        "services.web.deploy.restart_policy.condition",
        false,
        true,
        false,
        false,
    );
    assert!(get_result.is_ok());
    assert_eq!(get_result.unwrap().trim(), "any");
}

#[test]
fn test_set_create_new_service() {
    let temp_file = create_temp_compose_file(SAMPLE_COMPOSE);
    let file_path = temp_file.path().to_path_buf();

    // Create new service
    let result = SetCommand::execute(&file_path, "services.cache.image", "redis:latest", true);
    assert!(result.is_ok(), "Set command should succeed");

    // Verify the new service
    let files = vec![file_path];
    let get_result = GetCommand::execute(&files, "services.cache.image", false, true, false, false);
    assert!(get_result.is_ok());
    assert_eq!(get_result.unwrap().trim(), "redis:latest");
}

#[test]
fn test_set_json_array_value() {
    let temp_file = create_temp_compose_file(SAMPLE_COMPOSE);
    let file_path = temp_file.path().to_path_buf();

    // Set entire ports array as JSON
    let result = SetCommand::execute(
        &file_path,
        "services.api.ports",
        r#"["3000:3000", "3001:3001"]"#,
        true,
    );
    assert!(result.is_ok(), "Set command should succeed");

    // Verify the change
    let files = vec![file_path];
    let get_result =
        GetCommand::execute(&files, "services.api.ports[1]", false, false, false, false);
    assert!(get_result.is_ok());
    assert!(get_result.unwrap().contains("3001:3001"));
}

#[test]
fn test_set_json_object_value() {
    let temp_file = create_temp_compose_file(SAMPLE_COMPOSE);
    let file_path = temp_file.path().to_path_buf();

    // Set entire deploy section as JSON
    let json_deploy = r#"{"replicas": 2, "restart_policy": {"condition": "unless-stopped"}}"#;
    let result = SetCommand::execute(&file_path, "services.web.deploy", json_deploy, true);
    assert!(result.is_ok(), "Set command should succeed");

    // Verify the change
    let files = vec![file_path];
    let get_result = GetCommand::execute(
        &files,
        "services.web.deploy.replicas",
        false,
        true,
        false,
        false,
    );
    assert!(get_result.is_ok());
    assert_eq!(get_result.unwrap().trim(), "2");
}

#[test]
fn test_set_quoted_string_value() {
    let temp_file = create_temp_compose_file(SAMPLE_COMPOSE);
    let file_path = temp_file.path().to_path_buf();

    // Set value with quotes
    let result = SetCommand::execute(
        &file_path,
        "services.web.environment.DATABASE_URL",
        "\"postgres://prod-server/app\"",
        true,
    );
    assert!(result.is_ok(), "Set command should succeed");

    // Verify the change
    let files = vec![file_path];
    let get_result = GetCommand::execute(
        &files,
        "services.web.environment.DATABASE_URL",
        false,
        true,
        false,
        false,
    );
    assert!(get_result.is_ok());
    assert_eq!(get_result.unwrap().trim(), "postgres://prod-server/app");
}

#[test]
fn test_set_backup_creation() {
    let temp_file = create_temp_compose_file(SAMPLE_COMPOSE);
    let file_path = temp_file.path().to_path_buf();
    let backup_path = file_path.with_extension("yml.bak");

    // Set value with backup enabled (no_backup = false)
    let result = SetCommand::execute(&file_path, "services.web.image", "nginx:alpine", false);
    assert!(result.is_ok(), "Set command should succeed");

    // Check that backup was created
    assert!(backup_path.exists(), "Backup file should exist");

    // Verify backup contains original content
    let backup_content = fs::read_to_string(&backup_path).expect("Should read backup file");
    assert!(
        backup_content.contains("nginx:latest"),
        "Backup should contain original image"
    );

    // Clean up backup file
    let _ = fs::remove_file(backup_path);
}

#[test]
fn test_set_no_backup() {
    let temp_file = create_temp_compose_file(SAMPLE_COMPOSE);
    let file_path = temp_file.path().to_path_buf();
    let backup_path = file_path.with_extension("yml.bak");

    // Set value with backup disabled (no_backup = true)
    let result = SetCommand::execute(&file_path, "services.web.image", "nginx:alpine", true);
    assert!(result.is_ok(), "Set command should succeed");

    // Check that backup was NOT created
    assert!(!backup_path.exists(), "Backup file should not exist");
}

#[test]
fn test_set_nonexistent_file() {
    let file_path = PathBuf::from("/nonexistent/docker-compose.yml");

    let result = SetCommand::execute(&file_path, "services.web.image", "nginx:alpine", true);
    assert!(result.is_err());
    let error = result.unwrap_err();
    assert!(error.to_string().contains("Cannot open file"));
}

#[test]
fn test_set_invalid_path_syntax() {
    let temp_file = create_temp_compose_file(SAMPLE_COMPOSE);
    let file_path = temp_file.path().to_path_buf();

    // Try to set using invalid path syntax (slashes instead of dots)
    let result = SetCommand::execute(&file_path, "services/web/image", "nginx:alpine", true);
    assert!(result.is_err());
    let error = result.unwrap_err();
    assert!(error.to_string().contains("Invalid path syntax"));
}

#[test]
fn test_set_volume_driver() {
    let temp_file = create_temp_compose_file(SAMPLE_COMPOSE);
    let file_path = temp_file.path().to_path_buf();

    // Update volume driver
    let result = SetCommand::execute(&file_path, "volumes.data.driver", "nfs", true);
    assert!(result.is_ok(), "Set command should succeed");

    // Verify the change
    let files = vec![file_path];
    let get_result = GetCommand::execute(&files, "volumes.data.driver", false, true, false, false);
    assert!(get_result.is_ok());
    assert_eq!(get_result.unwrap().trim(), "nfs");
}

#[test]
fn test_set_add_new_volume() {
    let temp_file = create_temp_compose_file(SAMPLE_COMPOSE);
    let file_path = temp_file.path().to_path_buf();

    // Add new volume
    let result = SetCommand::execute(&file_path, "volumes.logs.driver", "local", true);
    assert!(result.is_ok(), "Set command should succeed");

    // Verify the new volume
    let files = vec![file_path];
    let get_result = GetCommand::execute(&files, "volumes.logs.driver", false, true, false, false);
    assert!(get_result.is_ok());
    assert_eq!(get_result.unwrap().trim(), "local");
}

#[test]
fn test_set_complex_environment_string() {
    let temp_file = create_temp_compose_file(SAMPLE_COMPOSE);
    let file_path = temp_file.path().to_path_buf();

    // Set complex environment value with special characters
    let complex_value = "redis://user:password@host:6379/0?timeout=10s";
    let result = SetCommand::execute(
        &file_path,
        "services.web.environment.REDIS_URL",
        complex_value,
        true,
    );
    assert!(result.is_ok(), "Set command should succeed");

    // Verify the change
    let files = vec![file_path];
    let get_result = GetCommand::execute(
        &files,
        "services.web.environment.REDIS_URL",
        false,
        true,
        false,
        false,
    );
    assert!(get_result.is_ok());
    assert_eq!(get_result.unwrap().trim(), complex_value);
}
