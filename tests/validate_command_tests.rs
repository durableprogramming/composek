use composek::commands::ValidateCommand;
use std::fs;
use tempfile::NamedTempFile;

const VALID_COMPOSE: &str = r#"version: '3.8'
services:
  web:
    image: nginx:latest
    ports:
      - "80:80"
    environment:
      DEBUG: false
  api:
    image: myapp:v1.0
    environment:
      API_KEY: secret123
volumes:
  data:
    driver: local
networks:
  default:
    driver: bridge
"#;

const VALID_COMPOSE_NO_VERSION: &str = r#"services:
  web:
    image: nginx:latest
    ports:
      - "80:80"
  api:
    image: myapp:v1.0
"#;

const INVALID_COMPOSE_NO_SERVICES: &str = r#"version: '3.8'
volumes:
  data:
    driver: local
"#;

const INVALID_COMPOSE_WRONG_STRUCTURE: &str = r#"version: '3.8'
services: "this should be a mapping"
"#;

const INVALID_COMPOSE_BAD_SERVICE: &str = r#"version: '3.8'
services:
  web: "this should be a mapping"
  api:
    image: myapp:v1.0
"#;

const INVALID_COMPOSE_EMPTY_IMAGE: &str = r#"version: '3.8'
services:
  web:
    image: ""
    ports:
      - "80:80"
"#;

const INVALID_COMPOSE_BAD_PORTS: &str = r#"version: '3.8'
services:
  web:
    image: nginx:latest
    ports: "should be array"
"#;

const INVALID_COMPOSE_BAD_ENVIRONMENT: &str = r#"version: '3.8'
services:
  web:
    image: nginx:latest
    environment: 123
"#;

const UNSUPPORTED_VERSION_COMPOSE: &str = r#"version: '4.0'
services:
  web:
    image: nginx:latest
"#;

const INVALID_YAML: &str = r#"version: '3.8'
services:
  web:
    image: nginx:latest
    ports:
      - "80:80"
    - invalid yaml structure
"#;

fn create_temp_compose_file(content: &str) -> NamedTempFile {
    let file = NamedTempFile::new().expect("Failed to create temp file");
    fs::write(file.path(), content).expect("Failed to write to temp file");
    file
}

#[test]
fn test_validate_valid_compose_file() {
    let temp_file = create_temp_compose_file(VALID_COMPOSE);
    let files = vec![temp_file.path().to_path_buf()];

    let result = ValidateCommand::execute(&files, false);
    assert!(result.is_ok(), "Validation should succeed");
    assert!(result.unwrap(), "File should be valid");
}

#[test]
fn test_validate_valid_compose_without_version() {
    let temp_file = create_temp_compose_file(VALID_COMPOSE_NO_VERSION);
    let files = vec![temp_file.path().to_path_buf()];

    // Basic validation should pass (no version required)
    let result = ValidateCommand::execute(&files, false);
    assert!(result.is_ok(), "Basic validation should succeed");
    assert!(
        result.unwrap(),
        "File should be valid for basic validation"
    );
}

#[test]
fn test_validate_strict_mode_requires_version() {
    let temp_file = create_temp_compose_file(VALID_COMPOSE_NO_VERSION);
    let files = vec![temp_file.path().to_path_buf()];

    // Strict validation should fail (version required)
    let result = ValidateCommand::execute(&files, true);
    assert!(result.is_ok(), "Command should execute");
    assert!(
        !result.unwrap(),
        "File should be invalid in strict mode without version"
    );
}

#[test]
fn test_validate_strict_mode_valid_version() {
    let temp_file = create_temp_compose_file(VALID_COMPOSE);
    let files = vec![temp_file.path().to_path_buf()];

    let result = ValidateCommand::execute(&files, true);
    assert!(result.is_ok(), "Strict validation should succeed");
    assert!(result.unwrap(), "File should be valid in strict mode");
}

#[test]
fn test_validate_missing_services_section() {
    let temp_file = create_temp_compose_file(INVALID_COMPOSE_NO_SERVICES);
    let files = vec![temp_file.path().to_path_buf()];

    let result = ValidateCommand::execute(&files, false);
    assert!(result.is_ok(), "Command should execute");
    assert!(
        !result.unwrap(),
        "File should be invalid without services"
    );
}

#[test]
fn test_validate_services_wrong_type() {
    let temp_file = create_temp_compose_file(INVALID_COMPOSE_WRONG_STRUCTURE);
    let files = vec![temp_file.path().to_path_buf()];

    let result = ValidateCommand::execute(&files, false);
    assert!(result.is_ok(), "Command should execute");
    assert!(
        !result.unwrap(),
        "File should be invalid with wrong services type"
    );
}

#[test]
fn test_validate_service_wrong_type() {
    let temp_file = create_temp_compose_file(INVALID_COMPOSE_BAD_SERVICE);
    let files = vec![temp_file.path().to_path_buf()];

    let result = ValidateCommand::execute(&files, false);
    assert!(result.is_ok(), "Command should execute");
    assert!(
        !result.unwrap(),
        "File should be invalid with wrong service type"
    );
}

#[test]
fn test_validate_empty_image() {
    let temp_file = create_temp_compose_file(INVALID_COMPOSE_EMPTY_IMAGE);
    let files = vec![temp_file.path().to_path_buf()];

    let result = ValidateCommand::execute(&files, false);
    assert!(result.is_ok(), "Command should execute");
    assert!(
        !result.unwrap(),
        "File should be invalid with empty image"
    );
}

#[test]
fn test_validate_ports_wrong_type() {
    let temp_file = create_temp_compose_file(INVALID_COMPOSE_BAD_PORTS);
    let files = vec![temp_file.path().to_path_buf()];

    let result = ValidateCommand::execute(&files, false);
    assert!(result.is_ok(), "Command should execute");
    assert!(
        !result.unwrap(),
        "File should be invalid with wrong ports type"
    );
}

#[test]
fn test_validate_environment_wrong_type() {
    let temp_file = create_temp_compose_file(INVALID_COMPOSE_BAD_ENVIRONMENT);
    let files = vec![temp_file.path().to_path_buf()];

    let result = ValidateCommand::execute(&files, false);
    assert!(result.is_ok(), "Command should execute");
    assert!(
        !result.unwrap(),
        "File should be invalid with wrong environment type"
    );
}

#[test]
fn test_validate_unsupported_version() {
    let temp_file = create_temp_compose_file(UNSUPPORTED_VERSION_COMPOSE);
    let files = vec![temp_file.path().to_path_buf()];

    // Basic validation might pass, but strict should fail
    let result = ValidateCommand::execute(&files, true);
    assert!(result.is_ok(), "Command should execute");
    assert!(
        !result.unwrap(),
        "File should be invalid with unsupported version"
    );
}

#[test]
fn test_validate_invalid_yaml() {
    let temp_file = create_temp_compose_file(INVALID_YAML);
    let files = vec![temp_file.path().to_path_buf()];

    let result = ValidateCommand::execute(&files, false);
    assert!(result.is_err(), "Should fail to parse invalid YAML");
}

#[test]
fn test_validate_nonexistent_file() {
    use std::path::PathBuf;

    let files = vec![PathBuf::from("/nonexistent/docker-compose.yml")];

    let result = ValidateCommand::execute(&files, false);
    assert!(result.is_err(), "Should fail for nonexistent file");
    let error = result.unwrap_err();
    assert!(error.to_string().contains("Cannot open file"));
}

#[test]
fn test_validate_multiple_files_all_valid() {
    let temp_file1 = create_temp_compose_file(VALID_COMPOSE);
    let temp_file2 = create_temp_compose_file(VALID_COMPOSE_NO_VERSION);
    let files = vec![
        temp_file1.path().to_path_buf(),
        temp_file2.path().to_path_buf(),
    ];

    let result = ValidateCommand::execute(&files, false);
    assert!(result.is_ok(), "Validation should succeed");
    assert!(result.unwrap(), "All files should be valid");
}

#[test]
fn test_validate_multiple_files_some_invalid() {
    let temp_file1 = create_temp_compose_file(VALID_COMPOSE);
    let temp_file2 = create_temp_compose_file(INVALID_COMPOSE_NO_SERVICES);
    let files = vec![
        temp_file1.path().to_path_buf(),
        temp_file2.path().to_path_buf(),
    ];

    let result = ValidateCommand::execute(&files, false);
    assert!(result.is_ok(), "Command should execute");
    assert!(
        !result.unwrap(),
        "Should report invalid when any file is invalid"
    );
}

#[test]
fn test_validate_complex_valid_compose() {
    let complex_compose = r#"version: '3.8'
services:
  web:
    image: nginx:latest
    ports:
      - "80:80"
      - target: 443
        published: 443
        protocol: tcp
    environment:
      - DEBUG=true
      - LOG_LEVEL=info
    depends_on:
      - api
    deploy:
      replicas: 3
      restart_policy:
        condition: on-failure
      resources:
        limits:
          memory: 512M
        reservations:
          memory: 256M
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost/health"]
      interval: 30s
      timeout: 10s
      retries: 3
  api:
    image: myapp:v1.0
    environment:
      DATABASE_URL: postgres://db/myapp
    volumes:
      - data:/var/lib/app
    networks:
      - backend
volumes:
  data:
    driver: local
    driver_opts:
      type: none
      device: /opt/app-data
      o: bind
networks:
  backend:
    driver: bridge
    ipam:
      config:
        - subnet: 172.20.0.0/16
configs:
  app_config:
    file: ./config/app.conf
secrets:
  db_password:
    file: ./secrets/db_password.txt
"#;

    let temp_file = create_temp_compose_file(complex_compose);
    let files = vec![temp_file.path().to_path_buf()];

    let result = ValidateCommand::execute(&files, true);
    assert!(result.is_ok(), "Complex compose should validate");
    assert!(result.unwrap(), "Complex compose should be valid");
}

#[test]
fn test_validate_environment_as_array() {
    let env_array_compose = r#"version: '3.8'
services:
  web:
    image: nginx:latest
    environment:
      - DEBUG=true
      - LOG_LEVEL=info
      - API_KEY=secret123
"#;

    let temp_file = create_temp_compose_file(env_array_compose);
    let files = vec![temp_file.path().to_path_buf()];

    let result = ValidateCommand::execute(&files, false);
    assert!(result.is_ok(), "Environment as array should validate");
    assert!(
        result.unwrap(),
        "Environment as array should be valid"
    );
}

#[test]
fn test_validate_environment_as_mapping() {
    let env_mapping_compose = r#"version: '3.8'
services:
  web:
    image: nginx:latest
    environment:
      DEBUG: true
      LOG_LEVEL: info
      API_KEY: secret123
"#;

    let temp_file = create_temp_compose_file(env_mapping_compose);
    let files = vec![temp_file.path().to_path_buf()];

    let result = ValidateCommand::execute(&files, false);
    assert!(result.is_ok(), "Environment as mapping should validate");
    assert!(
        result.unwrap(),
        "Environment as mapping should be valid"
    );
}
