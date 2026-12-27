use maintainers::{Role, process_path};

use serde::{Deserialize, Serialize};

use std::path::PathBuf;

#[derive(Serialize, Deserialize, Debug, Default, PartialEq)]
enum ProjectRole {
    #[default]
    Development,
    Integration,
    Maintenance,
}

impl Role for ProjectRole {}

const BASE_PATH: &str = env!("CARGO_MANIFEST_DIR");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = PathBuf::from(BASE_PATH)
        .join("tests/fixtures");

    if !path.is_dir() {
        return Err(
            format!("Directory does not exist: {}", path.display()).into()
        );
    }

    let table = process_path::<_, ProjectRole>(path)?;

    println!("{table:#?}");

    Ok(())
}
