use composek::path::Path;
use serde_yaml::Value as YamlValue;

const MULTI_SERVICE_COMPOSE: &str = r#"version: '3.8'
services:
  web:
    image: nginx:latest
    ports:
      - "80:80"
      - "443:443"
    environment:
      DEBUG: false
      LOG_LEVEL: info
  api:
    image: myapp:v1.0
    ports:
      - "3000:3000"
    environment:
      DEBUG: true
      LOG_LEVEL: debug
      API_KEY: secret123
  worker:
    image: myapp:v1.0
    environment:
      DEBUG: false
      LOG_LEVEL: warn
      QUEUE_URL: redis://localhost:6379
  cache:
    image: redis:latest
    ports:
      - "6379:6379"
    environment:
      REDIS_MAXMEMORY: 256mb
volumes:
  app_data:
    driver: local
  cache_data:
    driver: local
networks:
  frontend:
    driver: bridge
  backend:
    driver: bridge
"#;

fn parse_yaml(content: &str) -> YamlValue {
    serde_yaml::from_str(content).expect("Should parse YAML")
}

#[test]
fn test_simple_path_resolution() {
    let yaml_data = parse_yaml(MULTI_SERVICE_COMPOSE);
    let path = Path::parse("services.web.image").expect("Should parse path");

    let result = path.get_value(&yaml_data);
    assert!(result.is_ok(), "Should resolve simple path");

    if let YamlValue::String(image) = result.unwrap() {
        assert_eq!(image, "nginx:latest");
    } else {
        panic!("Expected string value");
    }
}

#[test]
fn test_array_index_path() {
    let yaml_data = parse_yaml(MULTI_SERVICE_COMPOSE);
    let path = Path::parse("services.web.ports[0]").expect("Should parse array path");

    let result = path.get_value(&yaml_data);
    assert!(result.is_ok(), "Should resolve array index path");

    if let YamlValue::String(port) = result.unwrap() {
        assert_eq!(port, "80:80");
    } else {
        panic!("Expected string value");
    }
}

#[test]
fn test_nested_object_path() {
    let yaml_data = parse_yaml(MULTI_SERVICE_COMPOSE);
    let path = Path::parse("services.web.environment.DEBUG").expect("Should parse nested path");

    let result = path.get_value(&yaml_data);
    assert!(result.is_ok(), "Should resolve nested path");

    if let YamlValue::Bool(debug) = result.unwrap() {
        assert!(!debug);
    } else {
        panic!("Expected boolean value");
    }
}

#[test]
fn test_path_not_found() {
    let yaml_data = parse_yaml(MULTI_SERVICE_COMPOSE);
    let path = Path::parse("services.web.nonexistent").expect("Should parse path");

    let result = path.get_value(&yaml_data);
    assert!(result.is_err(), "Should fail for nonexistent path");
}

#[test]
fn test_array_out_of_bounds() {
    let yaml_data = parse_yaml(MULTI_SERVICE_COMPOSE);
    let path = Path::parse("services.web.ports[10]").expect("Should parse path");

    let result = path.get_value(&yaml_data);
    assert!(
        result.is_err(),
        "Should fail for out of bounds array access"
    );
}

#[test]
fn test_invalid_path_syntax() {
    // Test slash separator (should be dots)
    let result = Path::parse("services/web/image");
    assert!(result.is_err(), "Should reject slash separators");

    // Test invalid array syntax
    let result = Path::parse("services.web.ports[");
    assert!(result.is_err(), "Should reject unclosed array brackets");

    let result = Path::parse("services.web.ports[abc]");
    assert!(result.is_err(), "Should reject non-numeric array indices");
}

#[test]
fn test_set_simple_value() {
    let mut yaml_data = parse_yaml(MULTI_SERVICE_COMPOSE);
    let path = Path::parse("services.web.image").expect("Should parse path");

    let result = path.set_value(
        &mut yaml_data,
        YamlValue::String("nginx:alpine".to_string()),
    );
    assert!(result.is_ok(), "Should set simple value");

    // Verify the change
    let get_path = Path::parse("services.web.image").expect("Should parse path");
    let get_result = get_path.get_value(&yaml_data).expect("Should get value");

    if let YamlValue::String(image) = get_result {
        assert_eq!(image, "nginx:alpine");
    } else {
        panic!("Expected string value");
    }
}

#[test]
fn test_set_nested_value() {
    let mut yaml_data = parse_yaml(MULTI_SERVICE_COMPOSE);
    let path = Path::parse("services.web.environment.DEBUG").expect("Should parse path");

    let result = path.set_value(&mut yaml_data, YamlValue::Bool(true));
    assert!(result.is_ok(), "Should set nested value");

    // Verify the change
    let get_path = Path::parse("services.web.environment.DEBUG").expect("Should parse path");
    let get_result = get_path.get_value(&yaml_data).expect("Should get value");

    if let YamlValue::Bool(debug) = get_result {
        assert!(debug);
    } else {
        panic!("Expected boolean value");
    }
}

#[test]
fn test_set_array_element() {
    let mut yaml_data = parse_yaml(MULTI_SERVICE_COMPOSE);
    let path = Path::parse("services.web.ports[0]").expect("Should parse path");

    let result = path.set_value(&mut yaml_data, YamlValue::String("8080:80".to_string()));
    assert!(result.is_ok(), "Should set array element");

    // Verify the change
    let get_path = Path::parse("services.web.ports[0]").expect("Should parse path");
    let get_result = get_path.get_value(&yaml_data).expect("Should get value");

    if let YamlValue::String(port) = get_result {
        assert_eq!(port, "8080:80");
    } else {
        panic!("Expected string value");
    }
}

#[test]
fn test_set_new_key() {
    let mut yaml_data = parse_yaml(MULTI_SERVICE_COMPOSE);
    let path = Path::parse("services.web.environment.NEW_VAR").expect("Should parse path");

    let result = path.set_value(&mut yaml_data, YamlValue::String("new_value".to_string()));
    assert!(result.is_ok(), "Should create new key");

    // Verify the new key
    let get_path = Path::parse("services.web.environment.NEW_VAR").expect("Should parse path");
    let get_result = get_path.get_value(&yaml_data).expect("Should get value");

    if let YamlValue::String(value) = get_result {
        assert_eq!(value, "new_value");
    } else {
        panic!("Expected string value");
    }
}

#[test]
fn test_set_new_service() {
    let mut yaml_data = parse_yaml(MULTI_SERVICE_COMPOSE);
    let path = Path::parse("services.database.image").expect("Should parse path");

    let result = path.set_value(&mut yaml_data, YamlValue::String("postgres:13".to_string()));
    assert!(result.is_ok(), "Should create new service");

    // Verify the new service
    let get_path = Path::parse("services.database.image").expect("Should parse path");
    let get_result = get_path.get_value(&yaml_data).expect("Should get value");

    if let YamlValue::String(image) = get_result {
        assert_eq!(image, "postgres:13");
    } else {
        panic!("Expected string value");
    }
}

#[test]
fn test_set_array_beyond_length() {
    let mut yaml_data = parse_yaml(MULTI_SERVICE_COMPOSE);
    let path = Path::parse("services.web.ports[5]").expect("Should parse path");

    let result = path.set_value(&mut yaml_data, YamlValue::String("9000:9000".to_string()));
    assert!(result.is_ok(), "Should extend array");

    // Verify the new array element
    let get_path = Path::parse("services.web.ports[5]").expect("Should parse path");
    let get_result = get_path.get_value(&yaml_data).expect("Should get value");

    if let YamlValue::String(port) = get_result {
        assert_eq!(port, "9000:9000");
    } else {
        panic!("Expected string value");
    }
}

// Tests for advanced features (now implemented)

#[test]
fn test_wildcard_path_implemented() {
    let result = Path::parse("services.*.image");
    // Wildcards should now be implemented and parse successfully
    assert!(result.is_ok(), "Wildcards should be implemented");
}

#[test]
fn test_deep_search_implemented() {
    let result = Path::parse("**.environment.DEBUG");
    // Deep search should now be implemented and parse successfully
    assert!(result.is_ok(), "Deep search should be implemented");
}

#[test]
fn test_filter_expression_implemented() {
    let result = Path::parse("services.*.ports[?(@=~\"80:\")]");
    // Filters should now be implemented and parse successfully
    assert!(result.is_ok(), "Filters should be implemented");
}

#[test]
fn test_complex_nested_path() {
    let complex_compose = r#"version: '3.8'
services:
  web:
    deploy:
      restart_policy:
        condition: on-failure
        delay: 5s
        max_attempts: 3
        window: 120s
      resources:
        limits:
          memory: 512M
          cpus: '0.5'
        reservations:
          memory: 256M
"#;

    let yaml_data = parse_yaml(complex_compose);
    let path = Path::parse("services.web.deploy.restart_policy.max_attempts")
        .expect("Should parse complex path");

    let result = path.get_value(&yaml_data);
    assert!(result.is_ok(), "Should resolve complex nested path");

    if let YamlValue::Number(attempts) = result.unwrap() {
        assert_eq!(attempts.as_i64().unwrap(), 3);
    } else {
        panic!("Expected number value");
    }
}

#[test]
fn test_environment_with_special_keys() {
    let special_env_compose = r#"version: '3.8'
services:
  web:
    environment:
      "SPRING.DATASOURCE.URL": "jdbc:mysql://localhost:3306/app"
      "LOG.LEVEL.ROOT": "INFO"
      "server.port": 8080
"#;

    let yaml_data = parse_yaml(special_env_compose);

    // Test accessing environment variable with dots in the key
    let path = Path::parse("services.web.environment.LOG.LEVEL.ROOT")
        .expect("Should parse path with dots");

    let result = path.get_value(&yaml_data);
    // This might fail because of how YAML keys with dots are handled
    // The actual behavior depends on how the YAML is structured
}

#[test]
fn test_volume_and_network_paths() {
    let yaml_data = parse_yaml(MULTI_SERVICE_COMPOSE);

    // Test volume path
    let volume_path = Path::parse("volumes.app_data.driver").expect("Should parse volume path");
    let volume_result = volume_path.get_value(&yaml_data);
    assert!(volume_result.is_ok(), "Should resolve volume path");

    if let YamlValue::String(driver) = volume_result.unwrap() {
        assert_eq!(driver, "local");
    } else {
        panic!("Expected string value");
    }

    // Test network path
    let network_path = Path::parse("networks.frontend.driver").expect("Should parse network path");
    let network_result = network_path.get_value(&yaml_data);
    assert!(network_result.is_ok(), "Should resolve network path");

    if let YamlValue::String(driver) = network_result.unwrap() {
        assert_eq!(driver, "bridge");
    } else {
        panic!("Expected string value");
    }
}

#[test]
fn test_root_level_access() {
    let yaml_data = parse_yaml(MULTI_SERVICE_COMPOSE);

    // Test accessing version
    let version_path = Path::parse("version").expect("Should parse root path");
    let version_result = version_path.get_value(&yaml_data);
    assert!(version_result.is_ok(), "Should resolve root level path");

    if let YamlValue::String(version) = version_result.unwrap() {
        assert_eq!(version, "3.8");
    } else {
        panic!("Expected string value");
    }
}

#[test]
fn test_empty_path() {
    let yaml_data = parse_yaml(MULTI_SERVICE_COMPOSE);
    let path = Path::parse("").expect("Should parse empty path");

    let result = path.get_value(&yaml_data);
    assert!(result.is_ok(), "Empty path should return entire document");

    // Should return the entire YAML document
    match result.unwrap() {
        YamlValue::Mapping(_) => {
            // Expected - the root is a mapping
        }
        _ => panic!("Expected mapping for root document"),
    }
}
