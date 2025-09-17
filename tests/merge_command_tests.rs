use composek::commands::MergeCommand;
use std::fs;
use tempfile::{tempdir, NamedTempFile};

const BASE_COMPOSE: &str = r#"version: '3.8'
services:
  web:
    image: nginx:latest
    ports:
      - "80:80"
    environment:
      DEBUG: false
      LOG_LEVEL: info
  api:
    image: myapp:v1.0
    environment:
      API_KEY: dev123
volumes:
  data:
    driver: local
"#;

const OVERRIDE_COMPOSE: &str = r#"version: '3.8'
services:
  web:
    image: nginx:alpine
    environment:
      DEBUG: true
      NEW_VAR: production
  cache:
    image: redis:latest
    ports:
      - "6379:6379"
volumes:
  logs:
    driver: nfs
"#;

const PRODUCTION_COMPOSE: &str = r#"version: '3.8'
services:
  web:
    deploy:
      replicas: 3
    environment:
      LOG_LEVEL: warn
  api:
    deploy:
      replicas: 2
    environment:
      API_KEY: prod456
networks:
  production:
    driver: overlay
"#;

fn create_temp_compose_file(content: &str) -> NamedTempFile {
    let file = NamedTempFile::new().expect("Failed to create temp file");
    fs::write(file.path(), content).expect("Failed to write to temp file");
    file
}

#[test]
fn test_merge_two_files_to_stdout() {
    let base_file = create_temp_compose_file(BASE_COMPOSE);
    let override_file = create_temp_compose_file(OVERRIDE_COMPOSE);
    let files = vec![
        base_file.path().to_path_buf(),
        override_file.path().to_path_buf(),
    ];

    // Capture stdout for this test would require more complex setup
    // For now, just verify the command executes without error
    let result = MergeCommand::execute(&files, None);
    assert!(result.is_ok(), "Merge command should succeed");
}

#[test]
fn test_merge_two_files_to_output_file() {
    let base_file = create_temp_compose_file(BASE_COMPOSE);
    let override_file = create_temp_compose_file(OVERRIDE_COMPOSE);
    let temp_dir = tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("merged.yml");

    let files = vec![
        base_file.path().to_path_buf(),
        override_file.path().to_path_buf(),
    ];

    let result = MergeCommand::execute(&files, Some(&output_path));
    assert!(result.is_ok(), "Merge command should succeed");

    // Verify output file was created
    assert!(output_path.exists(), "Output file should exist");

    // Verify merged content
    let merged_content = fs::read_to_string(&output_path).expect("Should read merged file");

    // Should contain base content
    assert!(
        merged_content.contains("myapp:v1.0"),
        "Should contain API service from base"
    );
    assert!(
        merged_content.contains("driver: local"),
        "Should contain data volume from base"
    );

    // Should contain override content
    assert!(
        merged_content.contains("nginx:alpine"),
        "Should contain overridden web image"
    );
    assert!(
        merged_content.contains("redis:latest"),
        "Should contain new cache service"
    );
    assert!(
        merged_content.contains("driver: nfs"),
        "Should contain new logs volume"
    );

    // Should show merged environment
    assert!(
        merged_content.contains("DEBUG: true"),
        "Should have overridden DEBUG value"
    );
    assert!(
        merged_content.contains("NEW_VAR: production"),
        "Should have new environment variable"
    );
}

#[test]
fn test_merge_three_files() {
    let base_file = create_temp_compose_file(BASE_COMPOSE);
    let override_file = create_temp_compose_file(OVERRIDE_COMPOSE);
    let prod_file = create_temp_compose_file(PRODUCTION_COMPOSE);
    let temp_dir = tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("merged.yml");

    let files = vec![
        base_file.path().to_path_buf(),
        override_file.path().to_path_buf(),
        prod_file.path().to_path_buf(),
    ];

    let result = MergeCommand::execute(&files, Some(&output_path));
    assert!(result.is_ok(), "Merge command should succeed");

    let merged_content = fs::read_to_string(&output_path).expect("Should read merged file");

    // Should have final override values
    assert!(
        merged_content.contains("replicas: 3"),
        "Should have web replicas from prod"
    );
    assert!(
        merged_content.contains("replicas: 2"),
        "Should have api replicas from prod"
    );
    assert!(
        merged_content.contains("LOG_LEVEL: warn"),
        "Should have final LOG_LEVEL override"
    );
    assert!(
        merged_content.contains("API_KEY: prod456"),
        "Should have prod API key"
    );

    // Should contain all services
    assert!(
        merged_content.contains("redis:latest"),
        "Should contain cache service"
    );
    assert!(
        merged_content.contains("production:"),
        "Should contain production network"
    );
}

#[test]
fn test_merge_empty_files_list() {
    let files = vec![];

    let result = MergeCommand::execute(&files, None);
    // This should handle the empty case gracefully
    // The actual behavior depends on the implementation
    // For now, just ensure it doesn't panic
}

#[test]
fn test_merge_single_file() {
    let base_file = create_temp_compose_file(BASE_COMPOSE);
    let temp_dir = tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("merged.yml");

    let files = vec![base_file.path().to_path_buf()];

    let result = MergeCommand::execute(&files, Some(&output_path));
    assert!(result.is_ok(), "Merge command should succeed");

    let merged_content = fs::read_to_string(&output_path).expect("Should read merged file");
    let original_content = fs::read_to_string(base_file.path()).expect("Should read original file");

    // Content should be essentially the same (accounting for YAML formatting)
    assert!(
        merged_content.contains("nginx:latest"),
        "Should contain original content"
    );
    assert!(
        merged_content.contains("myapp:v1.0"),
        "Should contain original content"
    );
}

#[test]
fn test_merge_nonexistent_file() {
    use std::path::PathBuf;

    let base_file = create_temp_compose_file(BASE_COMPOSE);
    let files = vec![
        base_file.path().to_path_buf(),
        PathBuf::from("/nonexistent/docker-compose.yml"),
    ];

    let result = MergeCommand::execute(&files, None);
    assert!(result.is_err());
    let error = result.unwrap_err();
    assert!(error.to_string().contains("Cannot open file"));
}

#[test]
fn test_merge_array_concatenation() {
    let base_with_ports = r#"version: '3.8'
services:
  web:
    ports:
      - "80:80"
      - "443:443"
"#;

    let override_with_more_ports = r#"version: '3.8'
services:
  web:
    ports:
      - "8080:8080"
      - "8443:8443"
"#;

    let base_file = create_temp_compose_file(base_with_ports);
    let override_file = create_temp_compose_file(override_with_more_ports);
    let temp_dir = tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("merged.yml");

    let files = vec![
        base_file.path().to_path_buf(),
        override_file.path().to_path_buf(),
    ];

    let result = MergeCommand::execute(&files, Some(&output_path));
    assert!(result.is_ok(), "Merge command should succeed");

    let merged_content = fs::read_to_string(&output_path).expect("Should read merged file");

    // Arrays should be concatenated
    assert!(
        merged_content.contains("80:80"),
        "Should contain base ports"
    );
    assert!(
        merged_content.contains("8080:8080"),
        "Should contain override ports"
    );
}

#[test]
fn test_merge_deep_nested_structures() {
    let base_nested = r#"version: '3.8'
services:
  web:
    deploy:
      restart_policy:
        condition: on-failure
        delay: 5s
      resources:
        limits:
          memory: 512M
"#;

    let override_nested = r#"version: '3.8'
services:
  web:
    deploy:
      restart_policy:
        condition: unless-stopped
        max_attempts: 3
      resources:
        limits:
          cpus: '0.5'
        reservations:
          memory: 256M
"#;

    let base_file = create_temp_compose_file(base_nested);
    let override_file = create_temp_compose_file(override_nested);
    let temp_dir = tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("merged.yml");

    let files = vec![
        base_file.path().to_path_buf(),
        override_file.path().to_path_buf(),
    ];

    let result = MergeCommand::execute(&files, Some(&output_path));
    assert!(result.is_ok(), "Merge command should succeed");

    let merged_content = fs::read_to_string(&output_path).expect("Should read merged file");

    // Should have merged nested structures
    assert!(
        merged_content.contains("condition: unless-stopped"),
        "Should have overridden condition"
    );
    assert!(
        merged_content.contains("delay: 5s"),
        "Should retain delay from base"
    );
    assert!(
        merged_content.contains("max_attempts: 3"),
        "Should have new max_attempts"
    );
    assert!(
        merged_content.contains("memory: 512M"),
        "Should have memory limit from base"
    );
    assert!(
        merged_content.contains("cpus: '0.5'"),
        "Should have new cpu limit"
    );
    assert!(
        merged_content.contains("reservations:"),
        "Should have new reservations section"
    );
}

#[test]
fn test_merge_preserve_yaml_structure() {
    let base_file = create_temp_compose_file(BASE_COMPOSE);
    let override_file = create_temp_compose_file(OVERRIDE_COMPOSE);
    let temp_dir = tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("merged.yml");

    let files = vec![
        base_file.path().to_path_buf(),
        override_file.path().to_path_buf(),
    ];

    let result = MergeCommand::execute(&files, Some(&output_path));
    assert!(result.is_ok(), "Merge command should succeed");

    let merged_content = fs::read_to_string(&output_path).expect("Should read merged file");

    // Verify it's valid YAML
    let _parsed: serde_yaml::Value =
        serde_yaml::from_str(&merged_content).expect("Merged content should be valid YAML");

    // Should maintain compose file structure
    assert!(
        merged_content.starts_with("version:"),
        "Should start with version"
    );
    assert!(
        merged_content.contains("services:"),
        "Should contain services section"
    );
    assert!(
        merged_content.contains("volumes:"),
        "Should contain volumes section"
    );
}
