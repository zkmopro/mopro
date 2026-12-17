use anyhow::Result;
use dialoguer::theme::ColorfulTheme;
use dialoguer::Confirm;
use mopro_ffi::app_config::constants::{AndroidArch, AndroidPlatform, Arch, IosPlatform, Mode};
use mopro_ffi::app_config::constants::{ReactNativePlatform, WebPlatform};
use std::env;

use mopro_ffi::app_config::android::AndroidBindingsParams;
use mopro_ffi::app_config::build_from_str_arch;
use mopro_ffi::app_config::ios::IosBindingsParams;

use crate::config::read_config;
use crate::config::write_config;
use crate::config::Config;
use crate::constants::Platform;
use crate::init::adapter::{bn254_warning, Adapter};
use crate::print::print_build_success_message;
use crate::style;
use crate::style::blue_bold;
use crate::style::print_green_bold;
use crate::update::update_bindings;
use mode_resolver::resolve_mode;
use target_resolver::TargetSelection;

mod android_noir;
mod mode_resolver;
mod react_native_noir;
mod target_resolver;

pub fn build_project(
    arg_mode: &Option<String>,
    arg_platforms: &Option<Vec<String>>,
    arg_architectures: &Option<Vec<String>>,
    auto_update_flag: Option<bool>,
    quiet: bool,
) -> Result<()> {
    // Detect `Cargo.toml` file before starting build process
    let current_dir = env::current_dir()?;
    let cargo_toml_path = current_dir.join("Cargo.toml");

    if !cargo_toml_path.exists() {
        style::print_yellow(
            "'Cargo.toml' not found. Please check current project directory.".to_string(),
        );
        return Ok(());
    };

    // Detect `Config.toml`
    let config_path = current_dir.join("Config.toml");

    // Check if the config file exists, if not create a default one
    if !config_path.exists() {
        let default_config = Config::default();
        write_config(&config_path, &default_config)?;
    }
    let mut config = read_config(&config_path)?;

    let selected_adapters: Vec<Adapter> = [Adapter::Noir, Adapter::Halo2, Adapter::Gnark]
        .into_iter()
        .filter(|&adapter| config.adapter_contains(adapter))
        .collect();
    if let Some(warning) = bn254_warning(&selected_adapters) {
        style::print_yellow(warning);
    }

    // Mode selection, select `release` or `debug`
    let mode: Mode = resolve_mode(arg_mode, &mut config)?;
    write_config(&config_path, &config)?;

    // Platform selection
    let mut target_selection =
        TargetSelection::resolve_targets(arg_platforms, arg_architectures, &mut config);
    write_config(&config_path, &config)?;

    // Supported adapters and platforms:
    // | Platforms | Circom | Halo2 | Noir |
    // |-----------|--------|-------|------|
    // | iOS       | Yes    | Yes   | Yes  |
    // | Android   | Yes    | Yes   | Yes  |
    // | Web       | No     | Yes   | No   |
    //
    // Note: 'Yes' indicates that the adapter is compatible with the platform.
    let web_selected = target_selection.contains_platform(Platform::Web);

    if web_selected {
        if config.adapter_contains(Adapter::Noir) {
            if prompt_confirmation("Noir doesn't support Web platform, continue anyway?", true)? {
                style::print_yellow("Build will not be done for the Web platform.".to_string());
                target_selection.remove_platform(Platform::Web);
            } else {
                return build_project(
                    &Some(mode.as_str().to_string()),
                    &None,
                    &None,
                    auto_update_flag,
                    quiet,
                );
            }
        }

        if config.adapter_contains(Adapter::Circom) {
            if prompt_confirmation(
                "Circom doesn't support Web platform, continue anyway?",
                true,
            )? {
                style::print_yellow("Build will not be done for the Web platform.".to_string());
                target_selection.remove_platform(Platform::Web);
            } else {
                return build_project(
                    &Some(mode.as_str().to_string()),
                    &None,
                    &None,
                    auto_update_flag,
                    quiet,
                );
            }
        }
    }

    // Noir doesn't support `I686Linux` and `Armv7LinuxAbi`
    if config.adapter_contains(Adapter::Noir) {
        let not_allowed_archs = vec![
            AndroidArch::I686Linux.as_str(),
            AndroidArch::Armv7LinuxAbi.as_str(),
        ];

        for not_allowed_arch in not_allowed_archs {
            if target_selection.contains_architecture(not_allowed_arch) {
                if prompt_confirmation(
                    "Noir doesn't support {not_allowed_arch}, continue anyway?",
                    true,
                )? {
                    style::print_yellow(
                        "Build will not be done for the {not_allowed_arch} architecture."
                            .to_string(),
                    );
                    target_selection.remove_architecture(not_allowed_arch);
                } else {
                    return build_project(
                        &Some(mode.as_str().to_string()),
                        &None,
                        &None,
                        auto_update_flag,
                        quiet,
                    );
                }
            }
        }
    }

    let platforms: Vec<Platform> = target_selection.platforms().collect();

    for selection in target_selection.iter() {
        match selection.platform() {
            Platform::Ios => {
                let arch_strings = selection.architecture_strings();
                let arch_refs: Vec<&String> = arch_strings.iter().collect();
                build_from_str_arch::<IosPlatform>(
                    mode,
                    &current_dir,
                    arch_refs,
                    IosBindingsParams {
                        using_noir: config.adapter_contains(Adapter::Noir),
                    },
                )?;
            }
            Platform::Android => {
                let arch_strings = selection.architecture_strings();
                let arch_refs: Vec<&String> = arch_strings.iter().collect();
                let params = if config.adapter_contains(Adapter::Noir) {
                    android_noir::android_bindings_params(&current_dir, &arch_refs)?
                } else {
                    AndroidBindingsParams::default()
                };
                build_from_str_arch::<AndroidPlatform>(mode, &current_dir, arch_refs, params)?;
            }
            Platform::Flutter => {
                let platform_str = selection.platform().as_str();
                let mut command = std::process::Command::new("cargo");
                command.args([
                    "run",
                    "--bin",
                    platform_str,
                    "--no-default-features",
                    "--features",
                    "flutter",
                ]);
                if mode == Mode::Release {
                    command.arg("--release");
                }

                let status = command.status()?;

                if !status.success() {
                    return Err(anyhow::anyhow!(
                        "Output with status code {}",
                        status.code().unwrap()
                    ));
                }
            }
            Platform::ReactNative => {
                let arch_strings = selection.architecture_strings();
                let arch_refs: Vec<&String> = arch_strings.iter().collect();

                let ios_arch_strings: Vec<String> = arch_strings
                    .iter()
                    .filter(|a| a.contains("ios"))
                    .cloned()
                    .collect();
                let android_arch_strings: Vec<String> = arch_strings
                    .iter()
                    .filter(|a| a.contains("android"))
                    .cloned()
                    .collect();

                let params =
                    if android_arch_strings.is_empty() || !config.adapter_contains(Adapter::Noir) {
                        AndroidBindingsParams::default()
                    } else {
                        let android_arch_refs: Vec<&String> = android_arch_strings.iter().collect();
                        android_noir::android_bindings_params(&current_dir, &android_arch_refs)?
                    };

                if params.arch_overrides.is_empty() {
                    // Noir doesn't need any special handling here: mopro-ffi builds
                    // iOS and Android independently, so both run in one pass.
                    build_from_str_arch::<ReactNativePlatform>(mode, &current_dir, arch_refs, ())?;
                } else {
                    // Android needs the Zig-linked Noir build; iOS (if requested)
                    // still goes through the normal path since Noir only affects
                    // Android linking.
                    let bindings_dir =
                        mopro_ffi::app_config::react_native::setup_bindings_dir(&current_dir)?;
                    mopro_ffi::app_config::react_native::generate_jsi_bindings(&bindings_dir)?;
                    if !ios_arch_strings.is_empty() {
                        let ios_target_string = ios_arch_strings.join(",");
                        mopro_ffi::app_config::react_native::build_for_arch(
                            "ios",
                            mode,
                            &ios_target_string,
                            &bindings_dir,
                        )?;
                    }
                    react_native_noir::build(
                        &current_dir,
                        &bindings_dir,
                        &android_arch_strings,
                        mode,
                        &params,
                    )?;
                    mopro_ffi::app_config::react_native::patch_android_cmake_lists_uniffi_bindgen_resolve(&bindings_dir)?;
                    mopro_ffi::app_config::react_native::set_xcframework_package_files(
                        &bindings_dir,
                    )?;
                }

                if !android_arch_strings.is_empty() {
                    mopro_ffi::app_config::react_native::patch_gradle_properties_architectures(
                        &current_dir,
                        &android_arch_strings,
                    )?;
                }
            }
            Platform::Web => {
                build_from_str_arch::<WebPlatform>(
                    mode,
                    &current_dir,
                    vec![&"wasm32-unknown-unknown".to_string()],
                    (),
                )?;
            }
        }
    }

    if !quiet {
        print_binding_message(&platforms)?;
    }
    handle_auto_update(&config_path, &mut config, auto_update_flag)?;
    print_build_success_message();

    Ok(())
}

fn print_binding_message(platforms: &[Platform]) -> anyhow::Result<()> {
    let current_dir = env::current_dir()?;
    print_green_bold("✨ Bindings Built Successfully! ✨".to_string());
    println!("The Mopro bindings have been successfully generated and are available in the following directories:\n");
    for platform in platforms {
        let text = format!("- {}/{}", current_dir.display(), platform.binding_dir());
        println!("{}", blue_bold(text.to_string()));
    }
    Ok(())
}

fn prompt_confirmation(prompt: &str, default_yes: bool) -> anyhow::Result<bool> {
    let theme = ColorfulTheme::default();
    let mut confirm = Confirm::with_theme(&theme);
    confirm.with_prompt(prompt).default(default_yes);

    if let Some(value) = confirm.interact_opt()? {
        Ok(value)
    } else {
        Ok(default_yes)
    }
}

fn handle_auto_update(
    config_path: &std::path::Path,
    config: &mut Config,
    auto_update_flag: Option<bool>,
) -> Result<()> {
    if let Some(auto_update_flag) = auto_update_flag {
        if auto_update_flag {
            update_bindings(&None, &None, false)?;
        }
        return Ok(());
    }

    if let Some(auto) = config.auto_update {
        if auto {
            update_bindings(&None, &None, false)?;
        }
        return Ok(());
    }

    println!();
    let run_now = Confirm::with_theme(&ColorfulTheme::default())
        .with_prompt("Run `mopro update` now to copy them into your platform projects?")
        .default(true)
        .interact()?;

    if run_now {
        update_bindings(&None, &None, false)?;
    }

    let remember = Confirm::with_theme(&ColorfulTheme::default())
        .with_prompt("Remember this choice for future builds?")
        .default(false)
        .interact()?;

    if remember {
        config.auto_update = Some(run_now);
        write_config(&config_path.to_path_buf(), config)?;
    }

    Ok(())
}
