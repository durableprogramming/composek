use crate::{ComposekError, Result};
use regex::Regex;
use serde_yaml::Value as YamlValue;

#[derive(Debug, Clone)]
pub enum PathSegment {
    Key(String),
    Index(usize),
    Wildcard,
    DeepSearch(String), // ** followed by key name
    Filter(FilterExpression),
}

#[derive(Debug, Clone)]
pub struct FilterExpression {
    pub condition: String,
}

#[derive(Debug, Clone)]
pub enum FilterOperator {
    Equals,
    NotEquals,
    Contains,
    Regex,
    Exists,
    And,
    Or,
}

#[derive(Debug, Clone)]
pub struct Path {
    pub segments: Vec<PathSegment>,
    pub original: String,
}

impl Path {
    fn smart_split_path(path: &str) -> Result<Vec<String>> {
        let mut parts = Vec::new();
        let mut current_part = String::new();
        let mut bracket_depth = 0;
        let chars: Vec<char> = path.chars().collect();

        for &ch in &chars {
            match ch {
                '[' => {
                    bracket_depth += 1;
                    current_part.push(ch);
                }
                ']' => {
                    bracket_depth -= 1;
                    current_part.push(ch);
                    if bracket_depth < 0 {
                        return Err(ComposekError::InvalidPathSyntax {
                            example: "services.web.ports[0]".to_string(),
                        });
                    }
                }
                '.' => {
                    if bracket_depth == 0 {
                        if !current_part.is_empty() {
                            parts.push(current_part.clone());
                            current_part.clear();
                        }
                    } else {
                        current_part.push(ch);
                    }
                }
                _ => {
                    current_part.push(ch);
                }
            }
        }

        if bracket_depth != 0 {
            return Err(ComposekError::InvalidPathSyntax {
                example: "services.web.ports[0]".to_string(),
            });
        }

        if !current_part.is_empty() {
            parts.push(current_part);
        }

        Ok(parts)
    }

    pub fn parse(path: &str) -> Result<Self> {
        if path.contains('/') {
            return Err(ComposekError::InvalidPathSyntax {
                example: "services.web.image".to_string(),
            });
        }

        let mut segments = Vec::new();
        let parts = Self::smart_split_path(path)?;

        for part in parts {
            if part.is_empty() {
                continue;
            }

            if part == "*" {
                segments.push(PathSegment::Wildcard);
            } else if part.starts_with("**") {
                // Deep search - extract the key name after **
                if part.len() > 2 && part.chars().nth(2) == Some('.') {
                    let key = &part[3..];
                    segments.push(PathSegment::DeepSearch(key.to_string()));
                } else if part == "**" {
                    segments.push(PathSegment::DeepSearch("".to_string()));
                } else {
                    return Err(ComposekError::InvalidPathSyntax {
                        example: "**.DEBUG or ** for deep search".to_string(),
                    });
                }
            } else if part.contains('[') {
                if !part.ends_with(']') {
                    return Err(ComposekError::InvalidPathSyntax {
                        example: "services.web.ports[0]".to_string(),
                    });
                }

                let (key, bracket_content) = part.split_once('[').unwrap();
                let index_str = &bracket_content[..bracket_content.len() - 1];

                // Handle special case where key is "*" with filter
                if key == "*" && index_str.starts_with("?(@") {
                    // This is a wildcard with filter: *[?(@...)]
                    segments.push(PathSegment::Wildcard);

                    if !index_str.ends_with(")") {
                        return Err(ComposekError::InvalidPathSyntax {
                            example: r#"services.*[?(@.ports && @.ports[0] =~ "80:")]"#.to_string(),
                        });
                    }

                    let filter_condition = if index_str.ends_with(")") {
                        &index_str[2..index_str.len() - 1] // Remove ?( and final )
                    } else {
                        &index_str[2..] // Just remove ?(
                    };

                    if filter_condition.is_empty() {
                        return Err(ComposekError::General {
                            message: "Invalid filter syntax - empty condition".to_string(),
                        });
                    }

                    segments.push(PathSegment::Filter(FilterExpression {
                        condition: filter_condition.to_string(),
                    }));
                } else {
                    // Normal key with bracket content
                    if !key.is_empty() {
                        segments.push(PathSegment::Key(key.to_string()));
                    }

                    if index_str.starts_with("?(@") {
                        // Filter expression
                        if !index_str.ends_with(")") {
                            return Err(ComposekError::InvalidPathSyntax {
                                example: r#"services.*[?(@.ports && @.ports[0] =~ "80:")]"#
                                    .to_string(),
                            });
                        }

                        let filter_condition = &index_str[2..index_str.len() - 1]; // Remove ?(...

                        if filter_condition.is_empty() {
                            return Err(ComposekError::General {
                                message: "Invalid filter syntax - empty condition".to_string(),
                            });
                        }

                        segments.push(PathSegment::Filter(FilterExpression {
                            condition: filter_condition.to_string(),
                        }));
                    } else {
                        let index: usize =
                            index_str
                                .parse()
                                .map_err(|_| ComposekError::InvalidPathSyntax {
                                    example: "services.web.ports[0]".to_string(),
                                })?;
                        segments.push(PathSegment::Index(index));
                    }
                }
            } else {
                segments.push(PathSegment::Key(part.to_string()));
            }
        }

        Ok(Path {
            segments,
            original: path.to_string(),
        })
    }

    pub fn get_value(&self, root: &YamlValue) -> Result<YamlValue> {
        self.get_value_recursive(root, &self.segments, 0)
    }

    fn get_value_recursive(
        &self,
        current: &YamlValue,
        segments: &[PathSegment],
        index: usize,
    ) -> Result<YamlValue> {
        if index >= segments.len() {
            return Ok(current.clone());
        }

        let segment = &segments[index];

        match segment {
            PathSegment::Key(key) => match current {
                YamlValue::Mapping(map) => {
                    let next_value = map.get(YamlValue::String(key.clone())).ok_or_else(|| {
                        ComposekError::PathNotFound {
                            path: self.original.clone(),
                        }
                    })?;
                    self.get_value_recursive(next_value, segments, index + 1)
                }
                _ => Err(ComposekError::PathNotFound {
                    path: self.original.clone(),
                }),
            },
            PathSegment::Index(idx) => match current {
                YamlValue::Sequence(seq) => {
                    let next_value = seq.get(*idx).ok_or_else(|| ComposekError::PathNotFound {
                        path: self.original.clone(),
                    })?;
                    self.get_value_recursive(next_value, segments, index + 1)
                }
                _ => Err(ComposekError::PathNotFound {
                    path: self.original.clone(),
                }),
            },
            PathSegment::Wildcard => self.handle_wildcard(current, segments, index),
            PathSegment::DeepSearch(target_key) => {
                self.handle_deep_search(current, target_key, segments, index)
            }
            PathSegment::Filter(filter) => self.handle_filter(current, filter, segments, index),
        }
    }

    fn handle_wildcard(
        &self,
        current: &YamlValue,
        segments: &[PathSegment],
        index: usize,
    ) -> Result<YamlValue> {
        let mut results = Vec::new();

        match current {
            YamlValue::Mapping(map) => {
                for (_, value) in map {
                    if index + 1 < segments.len() {
                        // More segments to process after wildcard
                        match self.get_value_recursive(value, segments, index + 1) {
                            Ok(result) => {
                                // Handle both single values and sequences from nested operations
                                match result {
                                    YamlValue::Sequence(mut seq) => results.append(&mut seq),
                                    single_value => results.push(single_value),
                                }
                            }
                            Err(_) => {
                                // Skip values that don't match the remaining path
                                continue;
                            }
                        }
                    } else {
                        // Wildcard is the last segment
                        results.push(value.clone());
                    }
                }
            }
            YamlValue::Sequence(seq) => {
                for value in seq {
                    if index + 1 < segments.len() {
                        match self.get_value_recursive(value, segments, index + 1) {
                            Ok(result) => match result {
                                YamlValue::Sequence(mut seq) => results.append(&mut seq),
                                single_value => results.push(single_value),
                            },
                            Err(_) => continue,
                        }
                    } else {
                        results.push(value.clone());
                    }
                }
            }
            _ => {
                return Err(ComposekError::General {
                    message: "Cannot apply wildcard to non-collection value".to_string(),
                });
            }
        }

        Ok(YamlValue::Sequence(results))
    }

    fn handle_deep_search(
        &self,
        current: &YamlValue,
        target_key: &str,
        segments: &[PathSegment],
        index: usize,
    ) -> Result<YamlValue> {
        let mut results = Vec::new();
        Self::deep_search_recursive(current, target_key, &mut results);

        if index + 1 < segments.len() {
            // More segments after deep search
            let mut final_results = Vec::new();
            for result in results {
                match self.get_value_recursive(&result, segments, index + 1) {
                    Ok(value) => match value {
                        YamlValue::Sequence(mut seq) => final_results.append(&mut seq),
                        single_value => final_results.push(single_value),
                    },
                    Err(_) => continue,
                }
            }
            Ok(YamlValue::Sequence(final_results))
        } else {
            Ok(YamlValue::Sequence(results))
        }
    }

    fn deep_search_recursive(
        value: &YamlValue,
        target_key: &str,
        results: &mut Vec<YamlValue>,
    ) {
        match value {
            YamlValue::Mapping(map) => {
                for (key, val) in map {
                    if let YamlValue::String(key_str) = key {
                        if target_key.is_empty() || key_str == target_key {
                            results.push(val.clone());
                        }
                    }
                    // Recursively search in nested structures
                    Self::deep_search_recursive(val, target_key, results);
                }
            }
            YamlValue::Sequence(seq) => {
                for item in seq {
                    Self::deep_search_recursive(item, target_key, results);
                }
            }
            _ => {
                // Primitive values don't contain nested structures
            }
        }
    }

    fn handle_filter(
        &self,
        current: &YamlValue,
        filter: &FilterExpression,
        segments: &[PathSegment],
        index: usize,
    ) -> Result<YamlValue> {
        let mut results = Vec::new();

        match current {
            YamlValue::Mapping(_) => {
                // For a single mapping, evaluate filter on the entire mapping
                if self.evaluate_filter(current, &filter.condition)? {
                    if index + 1 < segments.len() {
                        if let Ok(result) = self.get_value_recursive(current, segments, index + 1) { results.push(result) }
                    } else {
                        results.push(current.clone());
                    }
                }
            }
            YamlValue::Sequence(seq) => {
                for value in seq {
                    if self.evaluate_filter(value, &filter.condition)? {
                        if index + 1 < segments.len() {
                            match self.get_value_recursive(value, segments, index + 1) {
                                Ok(result) => results.push(result),
                                Err(_) => continue,
                            }
                        } else {
                            results.push(value.clone());
                        }
                    }
                }
            }
            _ => {
                return Err(ComposekError::General {
                    message: "Cannot apply filter to non-collection value".to_string(),
                });
            }
        }

        Ok(YamlValue::Sequence(results))
    }

    fn evaluate_filter(&self, value: &YamlValue, condition: &str) -> Result<bool> {
        // This is a simplified filter evaluator
        // In a full implementation, this would be a proper parser

        if condition.contains(" && ") {
            let parts: Vec<&str> = condition.split(" && ").collect();
            for part in parts {
                if !self.evaluate_simple_condition(value, part.trim())? {
                    return Ok(false);
                }
            }
            return Ok(true);
        }

        if condition.contains(" || ") {
            let parts: Vec<&str> = condition.split(" || ").collect();
            for part in parts {
                if self.evaluate_simple_condition(value, part.trim())? {
                    return Ok(true);
                }
            }
            return Ok(false);
        }

        self.evaluate_simple_condition(value, condition)
    }

    fn evaluate_simple_condition(&self, value: &YamlValue, condition: &str) -> Result<bool> {
        // Handle regex matching: @.field =~ "pattern"
        if condition.contains(" =~ ") {
            let parts: Vec<&str> = condition.split(" =~ ").collect();
            if parts.len() != 2 {
                return Err(ComposekError::General {
                    message: "Invalid regex filter syntax".to_string(),
                });
            }

            let field_path = parts[0].trim();
            let pattern = parts[1].trim().trim_matches('"');

            let field_value = self.get_field_value(value, field_path)?;

            if let YamlValue::String(field_str) = field_value {
                let regex = Regex::new(pattern).map_err(|_| ComposekError::General {
                    message: format!("Invalid regex pattern: {pattern}"),
                })?;
                return Ok(regex.is_match(&field_str));
            }

            return Ok(false);
        }

        // Handle equality: @.field == value
        if condition.contains(" == ") {
            let parts: Vec<&str> = condition.split(" == ").collect();
            if parts.len() != 2 {
                return Err(ComposekError::General {
                    message: "Invalid equality filter syntax".to_string(),
                });
            }

            let field_path = parts[0].trim();
            let expected_value = parts[1].trim();

            let field_value = self.get_field_value(value, field_path)?;

            return Ok(self.values_equal(&field_value, expected_value));
        }

        // Handle existence check: @.field
        if condition.starts_with('@') {
            let field_path = condition.trim();
            match self.get_field_value(value, field_path) {
                Ok(_) => Ok(true),
                Err(_) => Ok(false),
            }
        } else {
            Err(ComposekError::General {
                message: format!("Unsupported filter condition: {condition}"),
            })
        }
    }

    fn get_field_value(&self, value: &YamlValue, field_path: &str) -> Result<YamlValue> {
        if !field_path.starts_with('@') {
            return Err(ComposekError::General {
                message: "Field path must start with @".to_string(),
            });
        }

        let path_str = &field_path[1..]; // Remove @
        if path_str.is_empty() {
            return Ok(value.clone());
        }

        if let Some(path_str) = path_str.strip_prefix('.') {
            // Remove leading dot
            let field_path = Path::parse(path_str)?;
            field_path.get_value(value)
        } else {
            Err(ComposekError::General {
                message: "Invalid field path syntax".to_string(),
            })
        }
    }

    fn values_equal(&self, yaml_value: &YamlValue, expected: &str) -> bool {
        match yaml_value {
            YamlValue::String(s) => s == expected.trim_matches('"'),
            YamlValue::Bool(b) => {
                if expected == "true" {
                    *b
                } else if expected == "false" {
                    !*b
                } else {
                    false
                }
            }
            YamlValue::Number(n) => {
                if let Ok(expected_num) = expected.parse::<i64>() {
                    n.as_i64() == Some(expected_num)
                } else if let Ok(expected_num) = expected.parse::<f64>() {
                    n.as_f64() == Some(expected_num)
                } else {
                    false
                }
            }
            _ => false,
        }
    }

    pub fn set_value(&self, root: &mut YamlValue, value: YamlValue) -> Result<()> {
        if self.segments.is_empty() {
            *root = value;
            return Ok(());
        }

        let mut current = root;
        let last_index = self.segments.len() - 1;

        for (i, segment) in self.segments.iter().enumerate() {
            let is_last = i == last_index;

            match segment {
                PathSegment::Key(key) => {
                    if current.is_null() {
                        *current = YamlValue::Mapping(serde_yaml::Mapping::new());
                    }

                    match current {
                        YamlValue::Mapping(map) => {
                            let yaml_key = YamlValue::String(key.clone());

                            if is_last {
                                map.insert(yaml_key, value.clone());
                                return Ok(());
                            } else {
                                if !map.contains_key(&yaml_key) {
                                    map.insert(yaml_key.clone(), YamlValue::Null);
                                }
                                current = map.get_mut(&yaml_key).unwrap();
                            }
                        }
                        _ => {
                            return Err(ComposekError::InvalidValueType {
                                field: key.clone(),
                                expected: "mapping".to_string(),
                                actual: get_yaml_type(current),
                                example: format!("services.{key}.key"),
                            });
                        }
                    }
                }
                PathSegment::Index(index) => match current {
                    YamlValue::Sequence(seq) => {
                        if is_last {
                            if *index >= seq.len() {
                                seq.resize(*index + 1, YamlValue::Null);
                            }
                            seq[*index] = value.clone();
                            return Ok(());
                        } else {
                            if *index >= seq.len() {
                                seq.resize(*index + 1, YamlValue::Null);
                            }
                            current = &mut seq[*index];
                        }
                    }
                    _ => {
                        return Err(ComposekError::InvalidValueType {
                            field: format!("[{index}]"),
                            expected: "sequence".to_string(),
                            actual: get_yaml_type(current),
                            example: "ports[0]".to_string(),
                        });
                    }
                },
                PathSegment::Wildcard | PathSegment::Filter(_) | PathSegment::DeepSearch(_) => {
                    return Err(ComposekError::General {
                        message: "Cannot set values using wildcards, filters, or deep search"
                            .to_string(),
                    });
                }
            }
        }

        Ok(())
    }
}

fn get_yaml_type(value: &YamlValue) -> String {
    match value {
        YamlValue::Null => "null".to_string(),
        YamlValue::Bool(_) => "boolean".to_string(),
        YamlValue::Number(_) => "number".to_string(),
        YamlValue::String(_) => "string".to_string(),
        YamlValue::Sequence(_) => "array".to_string(),
        YamlValue::Mapping(_) => "mapping".to_string(),
        YamlValue::Tagged(_) => "tagged".to_string(),
    }
}

pub fn parse_value(value_str: &str) -> YamlValue {
    // Try parsing as YAML first
    if let Ok(yaml_value) = serde_yaml::from_str::<YamlValue>(value_str) {
        return yaml_value;
    }

    // If that fails, treat as string
    YamlValue::String(value_str.to_string())
}
