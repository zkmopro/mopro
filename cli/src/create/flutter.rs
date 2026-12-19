use anyhow::{Context, Error};
use mopro_ffi::app_config::project_name_from_toml;
use std::{fs, path::PathBuf};

use super::Create;
use crate::constants::Platform;
use crate::create::utils::{
    check_bindings, copy_keys, download_and_extract_template, match_app_to_registered_demo_key,
    BN254_KEY,
};
use crate::print::print_footer_message;
use crate::style::print_green_bold;

pub struct Flutter;

impl Create for Flutter {
    const NAME: &'static str = "flutter";

    fn create(project_dir: PathBuf) -> Result<(), Error> {
        // Check both bindings
        let _ = check_bindings(&project_dir, Platform::Flutter)?;

        let target_dir = project_dir.join(Self::NAME);
        if target_dir.exists() {
            return Err(Error::msg(format!(
                "The directory {} already exists. Please remove it and try again.",
                target_dir.display()
            )));
        }

        download_and_extract_template(
            "https://github.com/zkmopro/flutter-app/archive/refs/heads/frb.zip",
            &project_dir,
            Self::NAME,
        )?;

        let flutter_dir = project_dir.join("flutter-app-frb");
        fs::rename(flutter_dir, &target_dir)?;

        // update podspecs
        let podspec_path = target_dir.join("pubspec.yaml");
        let podspec_content = fs::read_to_string(podspec_path.clone())?;
        let updated_content = podspec_content.replace(
            "path: ./mopro_flutter_bindings",
            "path: ../mopro_flutter_bindings",
        );
        fs::write(&podspec_path, updated_content)?;

        // remove mopro_flutter_bindings in flutter to avoid confusion
        fs::remove_dir_all(target_dir.join("mopro_flutter_bindings"))?;

        // Update library name
        let project_name = project_name_from_toml(&project_dir)?;
        let main_path = target_dir.join("lib/main.dart");
        let main_content = fs::read_to_string(&main_path)?;
        let updated_content = rename_bindings_import(&main_content, &project_name)
            .context("lib/main.dart has no mopro_flutter_bindings third_party import; the Flutter template changed")?;
        fs::write(&main_path, updated_content)?;

        let test_path = target_dir.join("integration_test/plugin_integration_test.dart");
        if test_path.exists() {
            let test_content = fs::read_to_string(&test_path)?;
            if let Some(updated) = rename_bindings_import(&test_content, &project_name) {
                fs::write(&test_path, updated)?;
            }
        }

        // Keys
        let assets_dir = target_dir.join("assets");
        if assets_dir.exists() {
            fs::remove_dir_all(&assets_dir)?;
        }
        fs::create_dir(&assets_dir)?;
        copy_keys(assets_dir)?;
        let pubspec_path = target_dir.join("pubspec.yaml");
        let mut app_files = vec![main_path.as_path(), pubspec_path.as_path()];
        if test_path.exists() {
            app_files.push(&test_path);
        }
        match_app_to_registered_demo_key(&project_dir, &app_files, BN254_KEY)?;

        Self::print_message();
        Ok(())
    }

    fn print_message() {
        print_green_bold("Flutter template created successfully!".to_string());
        println!();
        print_green_bold("Next steps:".to_string());
        println!();
        print_green_bold(
            "  Refer to the README.md in the `flutter` folder for instructions on running the app."
                .to_string(),
        );
        print_footer_message();
    }
}

const BINDINGS_IMPORT_PREFIX: &str = "package:mopro_flutter_bindings/src/rust/third_party/";

/// Points every `third_party/<name>.dart` bindings import at `project_name`.
/// Returns `None` when the file has no such import.
fn rename_bindings_import(dart: &str, project_name: &str) -> Option<String> {
    let mut out = String::with_capacity(dart.len());
    let mut rest = dart;
    let mut found = false;
    while let Some(start) = rest.find(BINDINGS_IMPORT_PREFIX) {
        let name_start = start + BINDINGS_IMPORT_PREFIX.len();
        let Some(name_len) = rest[name_start..].find(".dart") else {
            break;
        };
        found = true;
        out.push_str(&rest[..name_start]);
        out.push_str(project_name);
        rest = &rest[name_start + name_len..];
    }
    out.push_str(rest);
    found.then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renames_the_import_whatever_its_current_name() {
        for old in ["test_e2e", "mopro_example_app"] {
            let src = format!("import '{BINDINGS_IMPORT_PREFIX}{old}.dart';\nvoid main() {{}}");
            assert_eq!(
                rename_bindings_import(&src, "demo").unwrap(),
                format!("import '{BINDINGS_IMPORT_PREFIX}demo.dart';\nvoid main() {{}}")
            );
        }
        assert!(
            rename_bindings_import("import 'package:flutter/material.dart';", "demo").is_none()
        );
    }
}
