// Copyright 2025 RISC Zero, Inc.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

// This is based on cargo-wasix: https://github.com/wasix-org/cargo-wasix

use std::collections::HashSet;

use anyhow::{Context, Result};
use bonsai_sdk::{blocking::Client, API_KEY_ENVVAR, API_URL_ENVVAR};
use cargo_metadata::{Metadata, Package};
use clap::Args;
use glob::Pattern;
use risc0_zkvm::VERSION;

#[derive(Debug, Clone, Default, Args, PartialEq, Eq)]
#[group(multiple = false)]
pub struct ClientEnvs {
    /// API URL for Bonsai.
    #[arg(long)]
    pub api_url: Option<String>,

    /// API key for Bonsai.
    #[arg(long)]
    pub api_key: Option<String>,
}

pub(crate) fn get_client(client_envs: &ClientEnvs) -> Result<Client> {
    let (api_url, api_key) = get_client_envs(client_envs)?;

    Client::from_parts(api_url, api_key, VERSION).context("Failed to create Bonsai client")
}

pub(crate) fn get_client_envs(client_envs: &ClientEnvs) -> Result<(String, String)> {
    let api_url = if let Some(ref api_url) = client_envs.api_url {
        api_url.to_string()
    } else {
        std::env::var(API_URL_ENVVAR).context(format!(
            "Either `--api-url` or `{API_URL_ENVVAR}` env var must be set",
        ))?
    };

    let api_key = if let Some(ref api_key) = client_envs.api_key {
        api_key.to_string()
    } else {
        std::env::var(API_KEY_ENVVAR).context(format!(
            "Either `--api-key` or `{API_KEY_ENVVAR}` env var must be set",
        ))?
    };

    Ok((api_url, api_key))
}

fn compile_patterns(specs: &[String], flag: &str) -> Result<Vec<Pattern>> {
    specs
        .iter()
        .map(|spec| {
            Pattern::new(spec).with_context(|| format!("Invalid `{flag}` pattern `{spec}`"))
        })
        .collect()
}

/// Select workspace packages matching `clap_cargo::Workspace` flags, supporting
/// Cargo-style glob patterns (`*`, `?`, `[]`) in `-p`/`--package` and `--exclude`.
///
/// `clap_cargo::Workspace::partition_packages` only performs exact string matching.
pub(crate) fn select_packages<'m>(
    workspace: &clap_cargo::Workspace,
    meta: &'m Metadata,
) -> Result<Vec<&'m Package>> {
    let exclude_patterns = compile_patterns(&workspace.exclude, "--exclude")?;
    let package_patterns = compile_patterns(&workspace.package, "--package")?;

    let workspace_members: HashSet<_> = meta.workspace_members.iter().collect();
    let workspace_default_members: HashSet<_> = meta.workspace_default_members.iter().collect();

    let is_excluded = |name: &str| exclude_patterns.iter().any(|p| p.matches(name));

    let selected = meta
        .packages
        .iter()
        .filter(|pkg| {
            if is_excluded(&pkg.name) {
                return false;
            }

            if workspace.workspace || workspace.all {
                workspace_members.contains(&pkg.id)
            } else if !package_patterns.is_empty() {
                workspace_members.contains(&pkg.id)
                    && package_patterns.iter().any(|p| p.matches(&pkg.name))
            } else if !exclude_patterns.is_empty() {
                workspace_members.contains(&pkg.id)
            } else {
                workspace_default_members.contains(&pkg.id)
            }
        })
        .collect();

    Ok(selected)
}

#[cfg(test)]
mod tests {
    use clap::Parser;
    use serde_json::json;

    use super::*;

    #[derive(Parser)]
    struct TestArgs {
        #[command(flatten)]
        workspace: clap_cargo::Workspace,
    }

    fn test_metadata() -> Metadata {
        let names = [
            "host",
            "foo-program",
            "bar-program",
            "guest-alpha",
            "guest-beta",
        ];
        let packages: Vec<_> = names
            .iter()
            .map(|name| {
                json!({
                    "name": name,
                    "version": "0.1.0",
                    "id": format!("path+file:///ws/{name}#{name}@0.1.0"),
                    "dependencies": [],
                    "targets": [{
                        "kind": ["bin"],
                        "crate_types": ["bin"],
                        "name": name,
                        "src_path": format!("/ws/{name}/src/main.rs"),
                        "edition": "2021",
                        "doc": true,
                        "doctest": false,
                        "test": true
                    }],
                    "features": {},
                    "manifest_path": format!("/ws/{name}/Cargo.toml"),
                    "edition": "2021"
                })
            })
            .collect();
        let member_ids: Vec<_> = names
            .iter()
            .map(|name| format!("path+file:///ws/{name}#{name}@0.1.0"))
            .collect();
        let default_ids = vec![member_ids[0].clone()];

        serde_json::from_value(json!({
            "packages": packages,
            "workspace_members": member_ids,
            "workspace_default_members": default_ids,
            "resolve": null,
            "target_directory": "/ws/target",
            "version": 1,
            "workspace_root": "/ws",
            "metadata": null
        }))
        .expect("valid metadata")
    }

    fn selected_names(args: &[&str]) -> Result<Vec<String>> {
        let parsed = TestArgs::try_parse_from(std::iter::once("test").chain(args.iter().copied()))
            .expect("valid args");
        let meta = test_metadata();
        Ok(select_packages(&parsed.workspace, &meta)?
            .into_iter()
            .map(|p| p.name.clone())
            .collect())
    }

    #[test]
    fn select_packages_glob_patterns() {
        assert_eq!(
            selected_names(&["-p", "*program"]).unwrap(),
            vec!["foo-program", "bar-program"]
        );
        assert_eq!(
            selected_names(&["-p", "guest-*", "--exclude", "*-beta"]).unwrap(),
            vec!["guest-alpha"]
        );
        assert_eq!(
            selected_names(&["--package", "???-program"]).unwrap(),
            vec!["foo-program", "bar-program"]
        );
        assert_eq!(
            selected_names(&["--package", "[fb]*-program"]).unwrap(),
            vec!["foo-program", "bar-program"]
        );
        assert_eq!(
            selected_names(&["--package", "host"]).unwrap(),
            vec!["host"]
        );
        assert_eq!(selected_names(&[]).unwrap(), vec!["host"]);
        assert_eq!(
            selected_names(&["--workspace", "--exclude", "*program"]).unwrap(),
            vec!["host", "guest-alpha", "guest-beta"]
        );
        assert!(selected_names(&["-p", "[invalid"]).is_err());
    }
}
