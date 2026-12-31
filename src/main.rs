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
//!
#![doc = include_str!("../TODO")]

mod common;
mod contribution;
mod dataset;
mod git;
mod manifest;
mod product;
mod schema;

use maintainers::{
    FilterListOptions,
    JsonSaver,
    MaintainersSaver,
    MaintainersTable,
    TreeRef,
    maintainers_dir,
};
use rfc::Uri;

use crate::contribution::patch_series::{PatchSeriesIndex, index_patch_series};
use crate::contribution::revision::{Revision, Revisions};
use crate::contribution::{Collection, Contribution, ContributionState, patch};
use crate::dataset::lkml5ws;
use crate::dataset::lkml5ws::read_bodies;
use crate::git::history::file_versions;
use crate::manifest::ManifestMetadata;
use crate::product::Exporter;
use crate::product::console::{ConsoleExporter, ConsoleStyle};

use std::collections::HashMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use git2::build::RepoBuilder;
use git2::{Oid, Repository};
use glob::glob;
use serde::{Deserialize, Serialize};

use rayon::prelude::*;

pub type BoxError = Box<dyn std::error::Error + Send + Sync>;

const CHUNK: usize = 20_000;

macro_rules! verbose {
    ($flag:expr, $($arg:tt)*) => {
        if $flag {
            println!($($arg)*);
        }
    };
}

use clap::{ArgAction, Parser};

#[derive(Serialize, Deserialize, Debug, Default, PartialEq, Clone)]
pub enum LinuxTreeRole {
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
impl maintainers::Role for LinuxTreeRole {}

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

fn collect_needed_bodies(
    chunk: &[Revision],
    patches_index: &PatchSeriesIndex,
    collection: &patch::Collection,
) -> Vec<(u32, u32)> {
    let mut need = Vec::new();
    for s in chunk {
        let series_vn = &patches_index.series[s.last().unwrap().as_usize()];
        for patch_index in series_vn.patches.iter() {
            let patch = &collection.emails[patch_index.as_usize()];

            need.push((patch.file, patch.row));
        }
    }
    need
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
    fs::write(
        dir.join(".gitignore"),
        "# Created by self;\n\
        *\n\
        ",
    )?;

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

fn linux_update_tree_refs(
    path: &Path,
    table: &mut MaintainersTable<LinuxTreeRole>,
) -> Result<(), Box<dyn std::error::Error>> {
    let linux_get_role = |name: &str, branch: &str| {
        if name == "origin" {
            return LinuxTreeRole::Mainline;
        }
        if name == "linux-next" {
            return LinuxTreeRole::Integration;
        }
        if name.contains("next") || branch.contains("next") {
            return LinuxTreeRole::Next;
        }
        if name.contains("stable") || branch.contains("stable") {
            return LinuxTreeRole::Stable;
        }
        if name.contains("current")
            || name.contains("fixes")
            || branch.contains("current")
            || branch.contains("fixes")
        {
            return LinuxTreeRole::Current;
        }
        LinuxTreeRole::Unknown
    };

    let repo = Repository::open(&path)?;
    let mut tags = repo
        .tag_names(Some("next-*"))?
        .iter()
        .flatten()
        .filter_map(|name| {
            let name = name.unwrap();
            let reference = repo
                .find_reference(&format!("refs/tags/{}", name))
                .ok()?;
            let object = reference.peel(git2::ObjectType::Commit).ok()?;
            let commit = object.as_commit()?;
    
            Some((name.to_string(), commit.time().seconds()))
        })
        .collect::<Vec<(String, i64)>>();
    
    tags.sort_by(|a, b| b.1.cmp(&a.1));
    for (tag, _) in tags.iter() {
        let obj = repo
            .revparse_single(format!("{}:Next/Trees", tag).as_ref())?;
        let blob = obj.as_blob().unwrap();
        let content = std::str::from_utf8(blob.content()).unwrap();

        for (name, scm) in content
            .lines()
            .skip(4)
            .filter_map(|l| l.split_once('\t'))
            .map(|(name, scm)| (name.trim(), scm.trim()))
        {
            let uri = Uri::new(scm);
            let branch = &uri.fragment;
            let role = linux_get_role(name, branch);

            table.0.values_mut().for_each(|value| {
                let path_exists = value
                    .scm
                    .iter()
                    .any(|s| s.uri.path == uri.path);
        
                if !path_exists {
                    return;
                }

                let mut found = false;

                for s in value.scm.iter_mut() {
                    if s.uri.path != uri.path {
                        continue;
                    }

                    let same_branch = s.branch == Some(branch.clone());
                    let same_role = s.role == role;

                    if same_branch && same_role {
                        found = true;
                        break;
                    }
                    if (!same_branch && s.branch.is_some())
                        && (!same_role && s.role == LinuxTreeRole::default())
                    {
                        continue;
                    }

                    if !same_branch && s.branch.is_none() {
                        s.branch = Some(branch.clone());
                        s.uri.fragment = branch.clone();
                        found = true;
                    }

                    if !same_role && s.role == LinuxTreeRole::default() {
                        s.role = role.clone();
                        found = true;
                    }

                    if found {
                        break;
                    }
                }

                if !found {
                    let mut uri = uri.clone();
                    uri.fragment = branch.clone();
                    value.scm.push(TreeRef {
                        uri: uri,
                        branch: Some(branch.clone()),
                        role: role.clone(),
                    });
                }
            });
        }
    }

    Ok(())
}

fn main() -> Result<(), BoxError> {
    let args = Args::parse();

    let dist_dir = init_dist_dir(&args.dist).map_err(|err| err.to_string())?;

    let dataset_dir = &args.dataset;

    verbose!(
        args.verbose,
        "Using distribution directory: {}",
        dist_dir.display()
    );
    verbose!(
        args.verbose,
        "Using dataset directory: {}",
        dataset_dir.display()
    );

    let path = &args.dist.join("upstream.git");

    // searches for and selects the lists that are compatible with the
    // repository
    let mut maintainers_table = match maintainers::try_read::<
        &Path,
        LinuxTreeRole,
    >(dist_dir).map_err(|err| err.to_string())? {
        Some(table) => {
            verbose!(
                args.verbose,
                "Loading already-generated maintainer files..."
            );
            table
        }
        None => {
            verbose!(args.verbose, "Generating maintainer files for reuse...");

            let mut table = match Repository::open(&path) {
                Ok(repo) => {
                    let versions = file_versions(&repo, maintainers_dir())?;
                    let mut blobs = versions
                        .iter()
                        .map(|v| v.blob)
                        .collect::<Vec<Oid>>();

                    if args.debug {
                        blobs.drain(..blobs.len().saturating_sub(1));
                    }

                    maintainers::process_blobs(&repo, blobs)
                        .map_err(|err| err.to_string())?
                }
                Err(_) => maintainers::process_path(path)
                    .map_err(|err| err.to_string())?,
            };

            // NOTE: heuristic: assumes a mailing list keeps the same
            // `local_part`, even if its domain changes over time
            // (e.g., server/infrastructure migration). Collect the
            // newest domain for each `local_part` across all
            // maintainers.
            table.normalize_entries(
                |m| &mut m.mailing_list,
                |l| (l.addr.local_part.clone(), &mut l.addr.domain),
            );
            table.deduplicate_entries(
                |m| &mut m.mailing_list,
                |l| l.addr.local_part.clone(),
            );

            linux_update_tree_refs(path, &mut table)
                .map_err(|err| err.to_string())?;

            // NOTE: heuristic: assumes an SCM repository keeps the same
            // path after the host (e.g., `pub/scm/...`), even if its
            // scheme (`git://` -> `https://`) or domain changes over time.
            // Collect the newest URL for each repository path across all
            // maintainers.
            table.normalize_entries(
                |m| &mut m.scm,
                |s| (s.uri.path.clone(), &mut s.uri.authority),
            );
            table.normalize_entries(
                |m| &mut m.scm,
                |s| (s.uri.path.clone(), &mut s.uri.scheme),
            );
            table.deduplicate_entries(|m| &mut m.scm, |s| s.uri.to_string());

            let json_options = JsonSaver {
                output: dist_dir,
                pretty: false,
            };
            table
                .save_with(&json_options)
                .map_err(|err| err.to_string())?;

            table
        }
    };

    if args.debug {
        let maintainers_options = MaintainersSaver { output: dist_dir };
        maintainers_table
            .save_with(&maintainers_options)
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
        maintainers_table,
        &mut paths,
        FilterListOptions { extends: false }
    );

    verbose!(args.verbose, "{}", stats);

    // processing the set of LKML5Ws contributions
    let emails_per_lists = paths
        .par_iter() // multithreading
        .enumerate()
        .map(|(i, path)| {
            lkml5ws::load_dataset(
                &lkml5ws::glob_format_lists(&dataset_dir, path),
                i as u32,
            )
        })
        .collect::<Result<Vec<_>, _>>()?;

    verbose!(
        args.verbose,
        "Dataset(s) loaded from {} mailing lists.",
        emails_per_lists
            .iter()
            .filter(|emails| !emails.is_empty())
            .count()
    );

    let collection: patch::Collection = patch::build_collection(
        emails_per_lists
    ).map_err(|err| err.to_string())?;

    verbose!(args.verbose, "\tCollected {} email(s).", collection.emails.len());

    let mut users_index: HashMap<String, u32> = HashMap::new();
    for x in &collection.emails {
        for s in std::iter::once(&x.from).chain(x.approvals.iter()) {
            let n = users_index.len() as u32 + 1;
            users_index.entry(s.addr_spec.to_string()).or_insert(n);
        }
    }

    let mut patches_index = index_patch_series(&collection.emails);
    let revisions = Revisions::new(&collection.emails, &patches_index);

    verbose!(
        args.verbose,
        "\tIndexed {} patch series.",
        patches_index.series.len()
    );
    verbose!(args.verbose, "\tFound {} revision(s).", revisions.len());

    verbose!(args.verbose, "Initializing exporter(s)...");

    let mut console = ConsoleExporter::new(ConsoleStyle::Lore);
    console.init().map_err(|err| err.to_string())?;

    verbose!(
        args.verbose,
        "Processing {} revision chunks...",
        (revisions.len() / CHUNK) + 1
    );

    for (ci, chunk) in revisions.chunks(CHUNK).enumerate() {
        if (revisions.len() / CHUNK) + 1 != 1 {
            verbose!(
                args.verbose,
                "Processing chunk {}/{}...",
                ci + 1,
                (revisions.len() / CHUNK) + 1
            );
        }

        let need = collect_needed_bodies(chunk, &patches_index, &collection);

        let paths_formated: Vec<PathBuf> = paths
            .iter()
            .map(|p| lkml5ws::glob_format_lists(&dataset_dir, p))
            .collect();

        let bodies = read_bodies(&paths_formated, need)?;

        let results = chunk
            .par_iter() // multithreading
            .enumerate()
            .map(|(k, s)| -> Result<_, BoxError> {
                let iid = ci * CHUNK + k + 1;
                let collection = Collection::new(
                    &collection.emails,
                    &patches_index.series,
                    s,
                    &bodies,
                );
                let contribution = Contribution::new(&collection);
                let mut state = ContributionState::default();

                console.export(iid, &contribution, &mut state)
                    .unwrap_or_else(|err| {
                        panic!("Failed to export contribution #{iid} (console): {err}");
                    });

                Ok((iid, state))
            })
            .collect::<Result<Vec<_>, _>>()?;

        for (_, state) in results {
            for (idx, oid) in state.base_commit {
                patches_index.series[idx.as_usize()].set_base_commit(Some(oid));
            }
            for (idx, oid) in state.head_commit {
                patches_index.series[idx.as_usize()].set_head_commit(Some(oid));
            }
        }
    }

    verbose!(args.verbose, "Finalizing exporter(s)...");

    console.finalize().map_err(|err| err.to_string())?;

    verbose!(args.verbose, "Validating generated JSON files...");

    let schemas = schema::get_validators(schema::schema_dir())
        .expect("Failed to list schemas.");

    for (relative_path, validator) in schemas {
        let mut absolute_path = PathBuf::from(dist_dir);
        absolute_path.push("gitlab");
        absolute_path.push(&relative_path);
        let absolute_path = absolute_path.as_path();
        match schema::get_json(absolute_path) {
            Ok(json_list) => {
                schema::validate_json(json_list, validator);
            }
            Err(_) => {}
        }
    }

    let repo = Repository::open(&path)?;
    let metadata = ManifestMetadata::new(&repo).add_lists(paths);

    metadata.save(&args.dist).map_err(|err| err.to_string())?;

    verbose!(args.verbose, "Processing completed successfully.");

    Ok(())
}
