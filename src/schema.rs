// Copyright (C) 2026  Guilherme Ivo bozi
//
// This program is free software: you can redistribute it and/or modify it under
// the terms of the GNU General Public License as published by the Free Software
// Foundation, either version 3 of the License, or (at your option) any later
// version.
//
// This program is distributed in the hope that it will be useful, but WITHOUT
// ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS
// FOR A PARTICULAR PURPOSE.  See the GNU General Public License for more
// details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.

use std::collections::HashMap;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use jsonschema::Validator;
use serde_json;

const EXTENSION_SCHEMA_FILE: &str = ".schema.json";
const SCHEMA_VERSION: &str = "0.2.4";

pub fn schema_dir() -> PathBuf {
    PathBuf::from("schemas").join(format!("gitlab-{SCHEMA_VERSION}-schema"))
}

fn get_schemas_path<P: AsRef<Path>>(
    path: P,
) -> Result<Vec<PathBuf>, Box<dyn std::error::Error>> {
    let mut files = Vec::new();

    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let entry_path = entry.path();

        if entry_path.is_dir() {
            files.extend(get_schemas_path(&entry_path)?);
        } else {
            let is_dot_schema = entry_path
                .file_name()
                .and_then(|n| n.to_str())
                .map_or(false, |n| n.starts_with(EXTENSION_SCHEMA_FILE));

            if !is_dot_schema {
                files.push(entry_path);
            }
        }
    }

    Ok(files)
}

pub fn get_schemas<P: AsRef<Path>>(
    schema_path: P,
) -> Result<HashMap<String, serde_json::Value>, Box<dyn std::error::Error>> {
    let mut schemas: HashMap<String, serde_json::Value> = HashMap::new();

    let paths = get_schemas_path(&schema_path)?;

    for path in &paths {
        let schema_contents = fs::read_to_string(&path)?;
        let schema_json: serde_json::Value = serde_json::from_str(
            &schema_contents
        )?;

        let filename = schema_json["title"]
            .as_str()
            .ok_or("A 'title' attribute is required in the JSON schema.")?;

        let relative_dir = path.parent().unwrap_or_else(|| Path::new(""));
        let relative_dir = relative_dir
            .strip_prefix(&schema_path)
            .unwrap_or(relative_dir);
        let relative_dir = relative_dir
            .join(&filename)
            .to_str()
            .ok_or("Schema path contains invalid UTF-8")?
            .to_string();

        schemas.insert(relative_dir, schema_json);
    }

    Ok(schemas)
}

pub fn get_validators<P: AsRef<Path>>(
    schema_path: P,
) -> Result<HashMap<String, Validator>, Box<dyn std::error::Error>> {
    let schemas = get_schemas(schema_path)?;
    schemas
        .into_iter()
        .map(|(relative_dir, schema_json)| {
            let validator = jsonschema::validator_for(&schema_json)?;
            Ok((relative_dir, validator))
        })
        .collect()
}

pub fn get_json(
    path: &Path,
) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {
    let contents = fs::read_to_string(&path)?;

    let extension = path.extension().and_then(OsStr::to_str).unwrap_or("");
    let json_list: Vec<serde_json::Value> = match extension {
        "json" => {
            vec![serde_json::from_str(&contents).unwrap_or_else(|e| {
                panic!("Invalid JSON at {:?}: {}", path, e)
            })]
        }
        "ndjson" => {
            let mut v = Vec::new();
            for contents_item in contents.split("\n") {
                if contents_item.is_empty() {
                    continue;
                }
                v.push(serde_json::from_str(&contents_item).unwrap_or_else(
                    |e| panic!("Invalid JSON at {:?}: {}", path, e),
                ));
            }
            v
        }
        &_ => vec![],
    };

    Ok(json_list)
}

pub fn validate_json(json_list: Vec<serde_json::Value>, validator: Validator) {
    for json in json_list.iter() {
        if json.is_null() {
            continue;
        }

        let errors: Vec<String> = validator
            .iter_errors(&json)
            .map(|e| format!("  - {} (path: '{}')", e, e.instance_path()))
            .collect();

        assert!(
            errors.is_empty(),
            "Validation failed:\n{}",
            errors.join("\n")
        );
    }
}

pub fn generate_defaults(
    schema: &serde_json::Value,
) -> Option<serde_json::Value> {
    if let Some(default) = schema.get("default") {
        return Some(default.clone());
    }

    match schema.get("type").and_then(serde_json::Value::as_str) {
        Some("object") => {
            let mut result = serde_json::Map::new();

            if let Some(properties) = schema
                .get("properties")
                .and_then(serde_json::Value::as_object)
            {
                for (key, property_schema) in properties {
                    match generate_defaults(property_schema) {
                        Some(value) => {
                            result.insert(key.clone(), value);
                        }
                        None => {}
                    }
                }
            }

            Some(serde_json::Value::Object(result))
        }
        Some("array") => Some(serde_json::Value::Array(vec![])),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE_PATH: &str = "tests/fixtures/gitlab_export";

    #[test]
    fn should_test_gitlab_export_examples() {
        if !PathBuf::from(FIXTURE_PATH).exists() {
            eprintln!("Skipping test: fixture directory does not exist.");
            return;
        }
            
        let schemas = get_validators(schema_dir())
            .expect("Failed to list schemas.");

        for (relative_path, validator) in schemas {
            let mut absolute_path = PathBuf::from(FIXTURE_PATH);
            absolute_path.push(&relative_path);
            let absolute_path = absolute_path.as_path();
            let json_list = get_json(absolute_path)
                .expect("Failed to get json list.");

            validate_json(json_list, validator);
        }
    }
}
