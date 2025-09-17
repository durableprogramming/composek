use composek::commands::GetCommand;
use composek::path::Path;
use serde_yaml::Value as YamlValue;
use std::fs;
use tempfile::NamedTempFile;

const COMPLEX_MULTI_SERVICE_COMPOSE: &str = r#"version: '3.8'
services:
  web-frontend:
    image: nginx:latest
    ports:
      - "80:80"
      - "443:443"
    environment:
      DEBUG: false
      LOG_LEVEL: info
      PORT: "80"
    labels:
      - "com.example.description=Web server"
      - "com.example.environment=production"
    networks:
      - frontend
  web-backend:
    image: nodejs:16
    ports:
      - "3000:3000"
    environment:
      DEBUG: true
      LOG_LEVEL: debug
      PORT: "3000"
    labels:
      - "com.example.description=API server"
      - "com.example.environment=production"
    networks:
      - backend
  api-gateway:
    image: nginx:alpine
    ports:
      - "8080:8080"
    environment:
      DEBUG: false
      LOG_LEVEL: warn
      PORT: "8080"
    labels:
      - "com.example.description=Gateway"
      - "com.example.environment=staging"
    networks:
      - frontend
      - backend
  worker-queue:
    image: python:3.9
    environment:
      DEBUG: false
      LOG_LEVEL: error
      QUEUE_URL: redis://cache:6379
    labels:
      - "com.example.description=Background worker"
      - "com.example.environment=production"
    networks:
      - backend
  cache-redis:
    image: redis:latest
    ports:
      - "6379:6379"
    environment:
      REDIS_MAXMEMORY: 256mb
    labels:
      - "com.example.description=Cache layer"
      - "com.example.environment=production"
    networks:
      - backend
volumes:
  web-data:
    driver: local
  api-data:
    driver: nfs
  cache-data:
    driver: local
networks:
  frontend:
    driver: bridge
  backend:
    driver: bridge
"#;

fn create_temp_compose_file(content: &str) -> NamedTempFile {
    let file = NamedTempFile::new().expect("Failed to create temp file");
    fs::write(file.path(), content).expect("Failed to write to temp file");
    file
}

fn parse_yaml(content: &str) -> YamlValue {
    serde_yaml::from_str(content).expect("Should parse YAML")
}

// Tests for wildcard functionality
#[test]
fn test_wildcard_all_service_images() {
    let yaml_data = parse_yaml(COMPLEX_MULTI_SERVICE_COMPOSE);
    let path = Path::parse("services.*.image").expect("Should parse wildcard path");

    let result = path.get_value(&yaml_data);
    assert!(result.is_ok(), "Should resolve wildcard path");

    let images = result.unwrap();
    match images {
        YamlValue::Sequence(seq) => {
            assert_eq!(seq.len(), 5, "Should find all 5 service images");

            // Convert to strings for easier checking
            let image_strings: Vec<String> = seq
                .iter()
                .map(|v| v.as_str().unwrap().to_string())
                .collect();

            assert!(image_strings.contains(&"nginx:latest".to_string()));
            assert!(image_strings.contains(&"nodejs:16".to_string()));
            assert!(image_strings.contains(&"nginx:alpine".to_string()));
            assert!(image_strings.contains(&"python:3.9".to_string()));
            assert!(image_strings.contains(&"redis:latest".to_string()));
        }
        _ => panic!("Expected sequence of images"),
    }
}

#[test]
fn test_wildcard_all_service_debug_env() {
    let yaml_data = parse_yaml(COMPLEX_MULTI_SERVICE_COMPOSE);
    let path = Path::parse("services.*.environment.DEBUG").expect("Should parse wildcard path");

    let result = path.get_value(&yaml_data);
    assert!(result.is_ok(), "Should resolve wildcard environment path");

    let debug_values = result.unwrap();
    match debug_values {
        YamlValue::Sequence(seq) => {
            assert_eq!(seq.len(), 4, "Should find 4 services with DEBUG env var");

            // Should have 1 true and 3 false values
            let true_count = seq.iter().filter(|v| v.as_bool() == Some(true)).count();
            let false_count = seq.iter().filter(|v| v.as_bool() == Some(false)).count();
            assert_eq!(true_count, 1);
            assert_eq!(false_count, 3);
        }
        _ => panic!("Expected sequence of debug values"),
    }
}

#[test]
fn test_wildcard_all_volume_drivers() {
    let yaml_data = parse_yaml(COMPLEX_MULTI_SERVICE_COMPOSE);
    let path = Path::parse("volumes.*.driver").expect("Should parse wildcard path");

    let result = path.get_value(&yaml_data);
    assert!(result.is_ok(), "Should resolve wildcard volume path");

    let drivers = result.unwrap();
    match drivers {
        YamlValue::Sequence(seq) => {
            assert_eq!(seq.len(), 3, "Should find all 3 volume drivers");

            let driver_strings: Vec<String> = seq
                .iter()
                .map(|v| v.as_str().unwrap().to_string())
                .collect();

            assert_eq!(driver_strings.iter().filter(|&d| d == "local").count(), 2);
            assert_eq!(driver_strings.iter().filter(|&d| d == "nfs").count(), 1);
        }
        _ => panic!("Expected sequence of drivers"),
    }
}

#[test]
fn test_wildcard_ports_array_access() {
    let yaml_data = parse_yaml(COMPLEX_MULTI_SERVICE_COMPOSE);
    let path = Path::parse("services.*.ports[0]").expect("Should parse wildcard array path");

    let result = path.get_value(&yaml_data);
    assert!(result.is_ok(), "Should resolve wildcard array path");

    let first_ports = result.unwrap();
    match first_ports {
        YamlValue::Sequence(seq) => {
            // Should get first port from each service that has ports
            assert!(
                seq.len() >= 3,
                "Should find first ports from services with ports"
            );
        }
        _ => panic!("Expected sequence of first ports"),
    }
}

#[test]
fn test_wildcard_nonexistent_field() {
    let yaml_data = parse_yaml(COMPLEX_MULTI_SERVICE_COMPOSE);
    let path = Path::parse("services.*.nonexistent").expect("Should parse wildcard path");

    let result = path.get_value(&yaml_data);
    assert!(
        result.is_ok(),
        "Should handle wildcard for nonexistent field"
    );

    // Should return empty sequence for nonexistent fields
    match result.unwrap() {
        YamlValue::Sequence(seq) => {
            assert_eq!(
                seq.len(),
                0,
                "Should return empty sequence for nonexistent field"
            );
        }
        _ => panic!("Expected empty sequence"),
    }
}

// Tests for filter expressions
#[test]
fn test_filter_services_with_port_80() {
    let yaml_data = parse_yaml(COMPLEX_MULTI_SERVICE_COMPOSE);
    let path = Path::parse(r#"services.*[?(@.ports && @.ports[0] =~ "80:")]"#)
        .expect("Should parse filter path");

    let result = path.get_value(&yaml_data);
    assert!(result.is_ok(), "Should resolve filter expression");

    let filtered_services = result.unwrap();
    match filtered_services {
        YamlValue::Sequence(seq) => {
            // Should find services that have ports containing "80:"
            assert!(
                !seq.is_empty(),
                "Should find at least one service with port 80"
            );

            // Verify the results contain services with port 80
            for service in seq.iter() {
                if let YamlValue::Mapping(service_map) = service {
                    if let Some(YamlValue::Sequence(ports)) =
                        service_map.get(YamlValue::String("ports".to_string()))
                    {
                        let has_port_80 = ports.iter().any(|port| {
                            if let YamlValue::String(port_str) = port {
                                port_str.contains("80:")
                            } else {
                                false
                            }
                        });
                        assert!(has_port_80, "Filtered service should have port 80");
                    }
                }
            }
        }
        _ => panic!("Expected sequence of filtered services"),
    }
}

#[test]
fn test_filter_services_with_debug_true() {
    let yaml_data = parse_yaml(COMPLEX_MULTI_SERVICE_COMPOSE);
    let path = Path::parse(r#"services.*[?(@.environment.DEBUG == true)]"#)
        .expect("Should parse filter path");

    let result = path.get_value(&yaml_data);
    assert!(result.is_ok(), "Should resolve filter expression");

    let filtered_services = result.unwrap();
    match filtered_services {
        YamlValue::Sequence(seq) => {
            assert_eq!(
                seq.len(),
                1,
                "Should find exactly one service with DEBUG=true"
            );

            // Verify the service has DEBUG=true
            if let YamlValue::Mapping(service_map) = &seq[0] {
                if let Some(YamlValue::Mapping(env_map)) =
                    service_map.get(YamlValue::String("environment".to_string()))
                {
                    if let Some(YamlValue::Bool(debug)) =
                        env_map.get(YamlValue::String("DEBUG".to_string()))
                    {
                        assert!(*debug, "Filtered service should have DEBUG=true");
                    }
                }
            }
        }
        _ => panic!("Expected sequence of filtered services"),
    }
}

#[test]
fn test_filter_services_by_image_pattern() {
    let yaml_data = parse_yaml(COMPLEX_MULTI_SERVICE_COMPOSE);
    let path =
        Path::parse(r#"services.*[?(@.image =~ "nginx")]"#).expect("Should parse filter path");

    let result = path.get_value(&yaml_data);
    assert!(result.is_ok(), "Should resolve regex filter");

    let filtered_services = result.unwrap();
    match filtered_services {
        YamlValue::Sequence(seq) => {
            assert_eq!(seq.len(), 2, "Should find two services with nginx images");

            // Verify all results have nginx in the image name
            for service in seq.iter() {
                if let YamlValue::Mapping(service_map) = service {
                    if let Some(YamlValue::String(image)) =
                        service_map.get(YamlValue::String("image".to_string()))
                    {
                        assert!(
                            image.contains("nginx"),
                            "Filtered service should have nginx image"
                        );
                    }
                }
            }
        }
        _ => panic!("Expected sequence of filtered services"),
    }
}

#[test]
fn test_filter_services_by_label() {
    let yaml_data = parse_yaml(COMPLEX_MULTI_SERVICE_COMPOSE);
    let path = Path::parse(r#"services.*[?(@.labels && @.labels[0] =~ "Web")]"#)
        .expect("Should parse filter path");

    let result = path.get_value(&yaml_data);
    assert!(result.is_ok(), "Should resolve label filter");

    let filtered_services = result.unwrap();
    match filtered_services {
        YamlValue::Sequence(seq) => {
            assert_eq!(
                seq.len(),
                1,
                "Should find one service with Web in first label"
            );
        }
        _ => panic!("Expected sequence of filtered services"),
    }
}

#[test]
fn test_filter_complex_expression() {
    let yaml_data = parse_yaml(COMPLEX_MULTI_SERVICE_COMPOSE);
    let path = Path::parse(
        r#"services.*[?(@.ports && @.environment.DEBUG == false && @.image =~ "nginx")]"#,
    )
    .expect("Should parse complex filter path");

    let result = path.get_value(&yaml_data);
    assert!(result.is_ok(), "Should resolve complex filter expression");

    let filtered_services = result.unwrap();
    match filtered_services {
        YamlValue::Sequence(seq) => {
            // Should find services that have ports AND DEBUG=false AND nginx image
            assert!(
                !seq.is_empty(),
                "Should find at least one service matching complex filter"
            );

            for service in seq.iter() {
                if let YamlValue::Mapping(service_map) = service {
                    // Verify has ports
                    assert!(service_map.contains_key(YamlValue::String("ports".to_string())));

                    // Verify DEBUG=false
                    if let Some(YamlValue::Mapping(env)) =
                        service_map.get(YamlValue::String("environment".to_string()))
                    {
                        if let Some(YamlValue::Bool(debug)) =
                            env.get(YamlValue::String("DEBUG".to_string()))
                        {
                            assert!(!(*debug));
                        }
                    }

                    // Verify nginx image
                    if let Some(YamlValue::String(image)) =
                        service_map.get(YamlValue::String("image".to_string()))
                    {
                        assert!(image.contains("nginx"));
                    }
                }
            }
        }
        _ => panic!("Expected sequence of filtered services"),
    }
}

// Tests for deep search (**)
#[test]
fn test_deep_search_debug_anywhere() {
    let yaml_data = parse_yaml(COMPLEX_MULTI_SERVICE_COMPOSE);
    let path = Path::parse("**.DEBUG").expect("Should parse deep search path");

    let result = path.get_value(&yaml_data);
    assert!(result.is_ok(), "Should resolve deep search");

    let debug_values = result.unwrap();
    match debug_values {
        YamlValue::Sequence(seq) => {
            assert_eq!(
                seq.len(),
                4,
                "Should find all DEBUG values anywhere in document"
            );

            // Should have 1 true and 3 false values
            let true_count = seq.iter().filter(|v| v.as_bool() == Some(true)).count();
            let false_count = seq.iter().filter(|v| v.as_bool() == Some(false)).count();
            assert_eq!(true_count, 1);
            assert_eq!(false_count, 3);
        }
        _ => panic!("Expected sequence of DEBUG values"),
    }
}

#[test]
fn test_deep_search_driver_anywhere() {
    let yaml_data = parse_yaml(COMPLEX_MULTI_SERVICE_COMPOSE);
    let path = Path::parse("**.driver").expect("Should parse deep search path");

    let result = path.get_value(&yaml_data);
    assert!(result.is_ok(), "Should resolve deep search for driver");

    let drivers = result.unwrap();
    match drivers {
        YamlValue::Sequence(seq) => {
            assert_eq!(
                seq.len(),
                5,
                "Should find all driver values (3 volumes + 2 networks)"
            );

            let driver_strings: Vec<String> = seq
                .iter()
                .map(|v| v.as_str().unwrap().to_string())
                .collect();

            assert_eq!(driver_strings.iter().filter(|&d| d == "bridge").count(), 2);
            assert_eq!(driver_strings.iter().filter(|&d| d == "local").count(), 2);
            assert_eq!(driver_strings.iter().filter(|&d| d == "nfs").count(), 1);
        }
        _ => panic!("Expected sequence of driver values"),
    }
}

#[test]
fn test_deep_search_port_anywhere() {
    let yaml_data = parse_yaml(COMPLEX_MULTI_SERVICE_COMPOSE);
    let path = Path::parse("**.PORT").expect("Should parse deep search path");

    let result = path.get_value(&yaml_data);
    assert!(result.is_ok(), "Should resolve deep search for PORT");

    let ports = result.unwrap();
    match ports {
        YamlValue::Sequence(seq) => {
            assert_eq!(seq.len(), 3, "Should find all PORT environment variables");

            let port_strings: Vec<String> = seq
                .iter()
                .map(|v| v.as_str().unwrap().to_string())
                .collect();

            assert!(port_strings.contains(&"80".to_string()));
            assert!(port_strings.contains(&"3000".to_string()));
            assert!(port_strings.contains(&"8080".to_string()));
        }
        _ => panic!("Expected sequence of PORT values"),
    }
}

// Tests combining wildcards and deep search
#[test]
fn test_wildcard_then_deep_search() {
    let yaml_data = parse_yaml(COMPLEX_MULTI_SERVICE_COMPOSE);
    let path =
        Path::parse("services.*.**.DEBUG").expect("Should parse combined wildcard and deep search");

    let result = path.get_value(&yaml_data);
    assert!(
        result.is_ok(),
        "Should resolve combined wildcard and deep search"
    );

    // Should find DEBUG values within all services
    let debug_values = result.unwrap();
    match debug_values {
        YamlValue::Sequence(seq) => {
            assert_eq!(seq.len(), 4, "Should find all DEBUG values in services");
        }
        _ => panic!("Expected sequence of DEBUG values"),
    }
}

// Tests for CLI integration with advanced paths
#[test]
fn test_cli_wildcard_get_all_images() {
    let temp_file = create_temp_compose_file(COMPLEX_MULTI_SERVICE_COMPOSE);
    let files = vec![temp_file.path().to_path_buf()];

    let result = GetCommand::execute(&files, "services.*.image", false, false, false, false);
    assert!(result.is_ok(), "CLI should handle wildcard paths");

    let output = result.unwrap();
    // Should contain all service images
    assert!(output.contains("nginx:latest"));
    assert!(output.contains("nodejs:16"));
    assert!(output.contains("nginx:alpine"));
    assert!(output.contains("python:3.9"));
    assert!(output.contains("redis:latest"));
}

#[test]
fn test_cli_filter_services_with_debug_true() {
    let temp_file = create_temp_compose_file(COMPLEX_MULTI_SERVICE_COMPOSE);
    let files = vec![temp_file.path().to_path_buf()];

    let result = GetCommand::execute(
        &files,
        r#"services.*[?(@.environment.DEBUG == true)]"#,
        false,
        false,
        false,
        false,
    );
    assert!(result.is_ok(), "CLI should handle filter expressions");

    let output = result.unwrap();
    // Should only contain services with DEBUG=true
    assert!(output.contains("nodejs:16")); // The web-backend service has DEBUG=true
}

#[test]
fn test_cli_deep_search_debug() {
    let temp_file = create_temp_compose_file(COMPLEX_MULTI_SERVICE_COMPOSE);
    let files = vec![temp_file.path().to_path_buf()];

    let result = GetCommand::execute(&files, "**.DEBUG", false, false, false, false);
    assert!(result.is_ok(), "CLI should handle deep search paths");

    let output = result.unwrap();
    // Should contain all DEBUG values
    assert!(output.contains("true"));
    assert!(output.contains("false"));
}

// Error handling tests
#[test]
fn test_invalid_filter_syntax() {
    let result = Path::parse(r#"services.*[?(@.invalid syntax]"#);
    assert!(result.is_err(), "Should reject invalid filter syntax");

    let error = result.unwrap_err();
    // The error should be about invalid syntax - either path or filter
    assert!(error.to_string().contains("Invalid") && error.to_string().contains("syntax"));
}

#[test]
fn test_complex_nested_wildcard_access() {
    let yaml_data = parse_yaml(COMPLEX_MULTI_SERVICE_COMPOSE);
    let path = Path::parse("services.*.networks.*").expect("Should parse nested wildcard");

    let result = path.get_value(&yaml_data);
    assert!(result.is_ok(), "Should handle nested wildcards");
}

// Performance test with large number of services
#[test]
fn test_wildcard_performance_many_services() {
    let mut large_compose = String::from("version: '3.8'\nservices:\n");

    // Generate 100 services
    for i in 0..100 {
        large_compose.push_str(&format!(
            "  service-{i}:\n    image: nginx:{i}\n    environment:\n      DEBUG: {}\n",
            i % 2 == 0 // Alternate true/false for DEBUG
        ));
    }

    let yaml_data = parse_yaml(&large_compose);
    let path = Path::parse("services.*.image").expect("Should parse wildcard path");

    let start = std::time::Instant::now();
    let result = path.get_value(&yaml_data);
    let duration = start.elapsed();

    assert!(result.is_ok(), "Should handle large number of services");
    assert!(
        duration.as_millis() < 100,
        "Should be performant for large datasets"
    );

    match result.unwrap() {
        YamlValue::Sequence(seq) => {
            assert_eq!(seq.len(), 100, "Should find all 100 service images");
        }
        _ => panic!("Expected sequence of images"),
    }
}
