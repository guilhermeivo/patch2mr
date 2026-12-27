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

#![doc = include_str!(concat!(env!("OUT_DIR"), "/README"))]

mod common;
mod contribution;
mod git;
mod schema;
mod dataset;
mod product;

use maintainers::{
    FilterListOptions,
    MaintainersSaver,
    JsonSaver,
    maintainers_dir,
};

use crate::dataset::lkml5ws;
use crate::git::history::file_versions;

use std::path::{Path, PathBuf};
use std::fs;
use std::io::ErrorKind;

use glob::glob;
use git2::build::RepoBuilder;
use git2::Repository;
use serde::{Serialize, Deserialize};

pub type BoxError = Box<dyn std::error::Error + Send + Sync>;

macro_rules! verbose {
    ($flag:expr, $($arg:tt)*) => {
        if $flag {
            println!($($arg)*);
        }
    };
}

use clap::{ArgAction, Parser};

#[derive(Serialize, Deserialize, Debug, Default, PartialEq)]
pub enum TreeRole {
    /// Linus's tree
    Mainline,

    /// fixes for the current cycle (fixes, for-current...)
    Current,

    /// development of the next loop (for-next, *-next...)
    Next,

    /// linux-next and the like
    Integration,

    Stable,

    #[default]
    Unknown,
}
impl maintainers::Role for TreeRole {}

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Glob to search email lists
    /// 
    /// Examples: "*", "nova-gpu", "linux-iio"
    #[arg(short, long, default_value_t = "*".to_string())]
    list: String,

    /// Enable verbose output
    #[arg(long, action = ArgAction::SetTrue, default_value_t = false)]
    verbose: bool,

    /// Enable debug logging and extra diagnostic details
    #[arg(long, action = ArgAction::SetTrue, default_value_t = false)]
    debug: bool,

    /// Output directory for generated artifacts and local bare repositories
    #[arg(short, long, default_value = "dist")]
    dist: PathBuf,

    /// Path to the LKML dataset directory
    #[arg(long, default_value = "/LKML5Ws/")]
    dataset: PathBuf,
}

fn list_name_parser(path_list: &Path) -> Option<&str> {
    path_list
        .parent()
        .and_then(|p| p.to_str())
        .and_then(|s| s.split_once("list="))
        .map(|(_, name)| name.trim())
}

fn init_dist_dir(dir: &Path) -> Result<&Path, Box<dyn std::error::Error>> {
    std::fs::create_dir_all(&dir)?;
    fs::write(dir.join(".gitignore"), "# Created by self;\n\
        *\n\
        ")?;

    // Keep this upstream.git directory to prevent potential issues and avoid
    // having to clone the repository remotely, which could take some time
    // depending on the size of the tree.
    let upstream = dir.join("upstream.git");
    std::fs::create_dir_all(&upstream)?;

    let repo = dir.join("repo.git");
    match fs::remove_dir_all(&repo) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }?;
    std::fs::create_dir_all(&repo)?;
    RepoBuilder::new()
        .bare(true)
        .clone(&upstream.to_string_lossy(), &repo)?;
    
    Ok(dir)
}

fn main() -> Result<(), BoxError> {
    let args = Args::parse();

    let dist_dir = init_dist_dir(&args.dist)
        .map_err(|err| err.to_string())?;

    let dataset_dir = &args.dataset;

    verbose!(args.verbose, "Using distribution directory: {}", dist_dir.display());
    verbose!(args.verbose, "Using dataset directory: {}", dataset_dir.display());

    // searches for and selects the lists that are compatible with the
    // repository
    let mut maintainers_table = match maintainers::try_read::<&Path, TreeRole>(
        dist_dir
    ).map_err(|err| err.to_string())? {
        Some(table) => {
            verbose!(args.verbose, "Loading already-generated maintainer files...");
            table
        }
        None => {
            verbose!(args.verbose, "Generating maintainer files for reuse...");

            let path = &args.dist.join("upstream.git");

            // TODO: analyze the Next/Trees file, adding more information to
            // maintainers.json
            // git tag -l 'next-*'
            // git cat-file -p "$tag:Next/Trees" | tail -n +4

            let table = match Repository::open(&path) {
                Ok(repo) => {
                    let versions = file_versions(&repo, maintainers_dir())?;
                    let blobs = versions.iter().map(|v| v.blob).collect();

                    let mut table = maintainers::process_blobs(&repo, blobs)
                        .map_err(|err| err.to_string())?;

                    // NOTE: heuristic: assumes a mailing list keeps the same
                    // `local_part`, even if its domain changes over time
                    // (e.g., server/infrastructure migration). Collect the
                    // newest domain for each `local_part` across all
                    // maintainers.
                    table.normalize_entries(
                        |m| &mut m.mailing_list,
                        |l| (l.addr.local_part.clone(), &mut l.addr.domain),
                    );
                    
                    // NOTE: heuristic: assumes an SCM repository keeps the same
                    // path after the host (e.g., `pub/scm/...`), even if its
                    // scheme (`git://` -> `https://`) or domain changes over time.
                    // Collect the newest URL for each repository path across all
                    // maintainers.
                    table.normalize_entries(
                        |m| &mut m.scm,
                        |s| (format!("{}#{}", s.uri.path, s.uri.fragment), &mut s.uri),
                    );

                    table
                },
                Err(_) => {
                    maintainers::process_path(path)
                        .map_err(|err| err.to_string())?
                },
            };

            let json_options = JsonSaver { output: dist_dir, pretty: false };
            table.save_with(&json_options).map_err(|err| err.to_string())?;

            table
        }
    };

    if args.debug {
        let maintainers_options = MaintainersSaver { output: dist_dir };
        maintainers_table.save_with(&maintainers_options)
            .map_err(|err| err.to_string())?;
    }

    // NOTE: For instance, the names in the MAINTAINERS file do not always match
    // those on lore.kernel.org, and its entries are often broken. Notably, the
    // linux-next Git tree includes a Next/Trees file that maps names to Git
    // URIs; while its naming also differs, the entries are much more
    // consistent.
    // Example: linux-kernel (MAINTAINERS), lkml (lore), origin (Next/Trees)
    let glob_path = lkml5ws::glob_format_lists(&dataset_dir, &args.list);
    let mut paths: Vec<String> = glob(&glob_path.to_string_lossy())?
        .filter_map(|p| list_name_parser(&p.ok()?).map(str::to_owned))
        .collect();
    let stats = maintainers::filter_by_list!(
        maintainers_table, &mut paths, FilterListOptions {
            extends: false
        }
    );

    verbose!(args.verbose, "{}", stats);
    verbose!(args.verbose, "Selected {} mailing lists.", paths.len());

    Ok(())
}
