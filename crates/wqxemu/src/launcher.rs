//! GUI launcher used when `wqx-emu` is started without command-line arguments.
//!
//! Any argument (including `--help`, `--version`, an application path, or a
//! headless flag) keeps the existing CLI path untouched. Only the bare
//! executable opens the shared [`emu_shell`] window, which validates the
//! firmware directory, collects the model and optional application, and spawns
//! this same executable with explicit CLI arguments.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use clap::CommandFactory;
use emu_shell::{
    ArgCategory, ArgSpec, FirmwareState, LaunchRequest, LauncherSpec, ModelOption, SystemDirMode,
};
use wqxemu_core::{MachineModel, RomFiles};

const MODELS: &[(&str, &str)] = &[
    ("nc1020", "NC1020"),
    ("pc1000", "PC1000"),
    ("cc800", "CC800"),
    ("nc2000", "NC2000"),
    ("nc3000", "NC3000"),
];

/// Open the launcher window.
pub fn run() -> anyhow::Result<()> {
    let system_dir = default_system_dir();
    emu_shell::run(launcher_spec(system_dir)).map_err(anyhow::Error::msg)
}

/// Default firmware directory for the GUI: beside the executable first (the
/// Windows double-click case has an unrelated working directory), then the
/// CLI's relative `system` when it happens to exist.
fn default_system_dir() -> PathBuf {
    let exe_system = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join("system")))
        .unwrap_or_else(|| PathBuf::from("system"));
    if exe_system.is_dir() {
        return exe_system;
    }
    let cwd_system = PathBuf::from("system");
    if cwd_system.is_dir() {
        return cwd_system;
    }
    exe_system
}

fn launcher_spec(default_system_dir: PathBuf) -> LauncherSpec {
    let models = MODELS
        .iter()
        .map(|(id, label)| ModelOption {
            id: (*id).to_string(),
            label: (*label).to_string(),
            requires_firmware: true,
            note: "需要固件".to_string(),
        })
        .collect();
    LauncherSpec {
        app_id: "wqxemu",
        window_title: "WQXEmu 启动器".to_string(),
        heading: "WQXEmu 启动器".to_string(),
        intro: "选择机型、固件目录和可选应用文件后启动。命令行用法保持不变：wqx-emu --help。"
            .to_string(),
        models,
        default_model: Some("nc1020".to_string()),
        system_dir_mode: SystemDirMode::Required,
        default_system_dir,
        system_dir_label: "固件目录".to_string(),
        firmware_hint: "固件放在 <固件目录>/wqxemu/<机型>/ 下：nc1020 需要 obj_lu.bin 和 \
                        nc1020.fls，pc1000 需要 pc1000.rom 和 pc1000.nor，cc800 需要 obj.bin 和 \
                        cc800.fls，nc2000 需要 nc2000.nor、nc2000.nand 和 nc2000.nand0，\
                        nc3000 需要 nc3000.nor 和 nc3000.nand（nc3000.nand0 可选）。\
                        也可以把固件目录直接拖进窗口。"
            .to_string(),
        game_label: "应用文件（可留空）".to_string(),
        game_extensions: vec!["bin".to_string(), "bas".to_string(), "lav".to_string()],
        allow_launch_without_game: true,
        game_accepts_directory: false,
        args: cli_arg_specs(),
        firmware_check: firmware_state,
        build_args,
    }
}

struct ArgMeta {
    help: &'static str,
    value_hint: Option<&'static str>,
    category: ArgCategory,
}

fn arg_meta(long: &str) -> Option<ArgMeta> {
    let (help, value_hint, category) = match long {
        "name" => (
            "导入应用时使用的设备文件名（需同时选择应用）",
            Some("文件名"),
            ArgCategory::Interactive,
        ),
        "replace" => (
            "替换 --list-apps 显示的同名应用（NC2000/NC3000 需要）",
            Some("文件名"),
            ArgCategory::Interactive,
        ),
        "list-apps" => (
            "列出当前设备会话中已安装的应用文件名后退出",
            None,
            ArgCategory::Batch,
        ),
        "system-dir" => ("由上方「固件目录」设置", Some("目录"), ArgCategory::Managed),
        "state-file" => (
            "持久化会话文件的加载/保存路径（不会改动 ROM/Flash 转储）",
            Some("路径"),
            ArgCategory::Interactive,
        ),
        "model" => ("由上方「机型」选择设置", Some("机型"), ArgCategory::Managed),
        "scale" => (
            "设备外壳缩放倍数（4 = 600 像素高）",
            Some("倍数"),
            ArgCategory::Interactive,
        ),
        "lcd-only" => ("仅以所选缩放显示 LCD 区域", None, ArgCategory::Interactive),
        "dump-skin" => (
            "导出设备外壳位图为 PNG 并退出",
            Some("路径"),
            ArgCategory::Batch,
        ),
        "screenshot" => (
            "运行指定帧数后截图并退出（保存为 PNG）",
            Some("路径"),
            ArgCategory::Batch,
        ),
        "screenshot-frames" => (
            "截图前运行的帧数（仅配合 --screenshot）",
            Some("帧数"),
            ArgCategory::Batch,
        ),
        _ => return None,
    };
    Some(ArgMeta {
        help,
        value_hint,
        category,
    })
}

/// Build the launcher's option list from the real CLI definition so the
/// picker, autocomplete and validation never drift from `wqx-emu --help`.
fn cli_arg_specs() -> Vec<ArgSpec> {
    let command = crate::Args::command();
    let mut specs = Vec::new();
    for arg in command.get_arguments() {
        let id = arg.get_id().as_str();
        if arg.is_positional() || arg.is_hide_set() || matches!(id, "help" | "version") {
            continue;
        }
        let Some(long) = arg.get_long() else {
            continue;
        };
        let meta = arg_meta(long);
        let takes_value = arg.get_action().takes_values();
        let category = meta
            .as_ref()
            .map(|meta| meta.category)
            .unwrap_or(ArgCategory::Interactive);
        let value_name = if takes_value {
            Some(
                meta.as_ref()
                    .and_then(|meta| meta.value_hint)
                    .map(str::to_string)
                    .or_else(|| {
                        arg.get_value_names()
                            .and_then(|names| names.first())
                            .map(|name| name.to_string())
                    })
                    .unwrap_or_else(|| id.to_ascii_uppercase()),
            )
        } else {
            None
        };
        let choices = arg
            .get_possible_values()
            .into_iter()
            .filter(|value| !value.is_hide_set())
            .map(|value| value.get_name().to_string())
            .collect();
        let default = arg
            .get_default_values()
            .first()
            .map(|value| value.to_string_lossy().into_owned())
            .filter(|value| !value.is_empty());
        let help = meta
            .as_ref()
            .map(|meta| meta.help.to_string())
            .or_else(|| arg.get_help().map(|help| help.to_string()))
            .unwrap_or_default();
        let multiple = matches!(
            arg.get_action(),
            clap::ArgAction::Append | clap::ArgAction::Count
        );
        specs.push(ArgSpec {
            long: long.to_string(),
            short: arg.get_short(),
            takes_value,
            value_name,
            choices,
            default,
            multiple,
            help,
            category,
        });
    }
    specs
}

fn firmware_state(model_id: &str, system_dir: &Path) -> FirmwareState {
    let Some(model) = MachineModel::from_name(model_id) else {
        return FirmwareState::Missing(format!("未知机型：{model_id}"));
    };
    match RomFiles::for_model(system_dir, model) {
        Ok(_) => FirmwareState::Ready,
        Err(error) => FirmwareState::Missing(error.to_string()),
    }
}

fn build_args(request: &LaunchRequest) -> Vec<OsString> {
    let mut args = Vec::new();
    if !request.firmware_only {
        if let Some(game) = &request.game_file {
            args.push(game.as_os_str().to_os_string());
        }
    }
    if let Some(model_id) = &request.model {
        args.push(OsString::from("--model"));
        args.push(OsString::from(model_id));
    }
    args.push(OsString::from("--system-dir"));
    args.push(request.system_dir.as_os_str().to_os_string());
    args
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "wqxemu-launcher-{name}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn build_args_maps_request_to_existing_cli() {
        let request = LaunchRequest {
            model: Some("nc1020".into()),
            system_dir: PathBuf::from("D:/emu/system"),
            game_file: Some(PathBuf::from("D:/apps/demo.bin")),
            firmware_only: false,
        };
        assert_eq!(
            build_args(&request),
            vec![
                OsString::from("D:/apps/demo.bin"),
                OsString::from("--model"),
                OsString::from("nc1020"),
                OsString::from("--system-dir"),
                OsString::from("D:/emu/system"),
            ]
        );
    }

    #[test]
    fn firmware_only_ignores_selected_application() {
        let request = LaunchRequest {
            model: Some("nc1020".into()),
            system_dir: PathBuf::from("system"),
            game_file: Some(PathBuf::from("demo.bin")),
            firmware_only: true,
        };
        let args = build_args(&request);
        assert!(!args.iter().any(|arg| arg == "demo.bin"));
        assert_eq!(args[0], OsString::from("--model"));
    }

    #[test]
    fn launcher_lists_five_models_with_nc1020_default() {
        let spec = launcher_spec(PathBuf::from("system"));
        assert_eq!(spec.models.len(), 5);
        assert_eq!(spec.default_model.as_deref(), Some("nc1020"));
        assert_eq!(spec.system_dir_mode, SystemDirMode::Required);
        assert!(spec.allow_launch_without_game);
        assert!(!spec.game_accepts_directory);
        let ids: Vec<&str> = spec.models.iter().map(|model| model.id.as_str()).collect();
        assert_eq!(ids, ["nc1020", "pc1000", "cc800", "nc2000", "nc3000"]);
        assert!(spec.models.iter().all(|model| model.requires_firmware));
    }

    #[test]
    fn missing_firmware_directory_is_reported() {
        let root = temp_dir("missing");
        let state = firmware_state("nc1020", &root);
        match state {
            FirmwareState::Missing(detail) => {
                assert!(detail.contains("wqxemu"), "{detail}");
                assert!(detail.contains("nc1020"), "{detail}");
            }
            other => panic!("expected missing firmware, got {other:?}"),
        }
        assert_eq!(
            firmware_state("unknown", &root),
            FirmwareState::Missing("未知机型：unknown".to_string())
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn incomplete_firmware_directory_lists_missing_files() {
        let root = temp_dir("incomplete");
        let dir = root.join("wqxemu").join("nc1020");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("obj_lu.bin"), b"").unwrap();
        match firmware_state("nc1020", &root) {
            FirmwareState::Missing(detail) => {
                assert!(detail.contains("nc1020.fls"), "{detail}");
            }
            other => panic!("expected incomplete firmware, got {other:?}"),
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn complete_firmware_directory_is_ready() {
        let root = temp_dir("ready");
        let dir = root.join("wqxemu").join("nc1020");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("obj_lu.bin"), b"").unwrap();
        fs::write(dir.join("nc1020.fls"), b"").unwrap();
        assert_eq!(firmware_state("nc1020", &root), FirmwareState::Ready);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn arg_specs_cover_every_cli_option() {
        let specs = cli_arg_specs();
        let mut cli_longs: Vec<String> = crate::Args::command()
            .get_arguments()
            .filter(|arg| !arg.is_positional() && !arg.is_hide_set())
            .filter_map(|arg| arg.get_long().map(str::to_string))
            .filter(|long| long != "help" && long != "version")
            .collect();
        cli_longs.sort();
        let mut spec_longs: Vec<String> = specs.iter().map(|spec| spec.long.clone()).collect();
        spec_longs.sort();
        assert_eq!(spec_longs, cli_longs);

        let model = specs
            .iter()
            .find(|spec| spec.long == "model")
            .expect("--model missing");
        assert_eq!(model.category, ArgCategory::Managed);
        assert_eq!(model.default.as_deref(), Some("nc1020"));
        assert_eq!(model.value_name.as_deref(), Some("机型"));

        let system_dir = specs
            .iter()
            .find(|spec| spec.long == "system-dir")
            .expect("--system-dir missing");
        assert_eq!(system_dir.category, ArgCategory::Managed);
        assert_eq!(system_dir.default.as_deref(), Some("system"));

        let list_apps = specs
            .iter()
            .find(|spec| spec.long == "list-apps")
            .expect("--list-apps missing");
        assert_eq!(list_apps.category, ArgCategory::Batch);

        let dump_skin = specs
            .iter()
            .find(|spec| spec.long == "dump-skin")
            .expect("--dump-skin missing");
        assert_eq!(dump_skin.category, ArgCategory::Batch);

        let screenshot = specs
            .iter()
            .find(|spec| spec.long == "screenshot")
            .expect("--screenshot missing");
        assert_eq!(screenshot.short, Some('S'));
        assert_eq!(screenshot.category, ArgCategory::Batch);

        let screenshot_frames = specs
            .iter()
            .find(|spec| spec.long == "screenshot-frames")
            .expect("--screenshot-frames missing");
        assert_eq!(screenshot_frames.category, ArgCategory::Batch);
        assert_eq!(screenshot_frames.default.as_deref(), Some("30"));

        let scale = specs
            .iter()
            .find(|spec| spec.long == "scale")
            .expect("--scale missing");
        assert_eq!(scale.short, Some('s'));
        assert_eq!(scale.default.as_deref(), Some("4"));
        assert_eq!(scale.category, ArgCategory::Interactive);

        let state_file = specs
            .iter()
            .find(|spec| spec.long == "state-file")
            .expect("--state-file missing");
        assert_eq!(state_file.category, ArgCategory::Interactive);
        assert!(state_file.help.contains("持久化"), "{}", state_file.help);

        let lcd_only = specs
            .iter()
            .find(|spec| spec.long == "lcd-only")
            .expect("--lcd-only missing");
        assert_eq!(lcd_only.category, ArgCategory::Interactive);
        assert!(!lcd_only.takes_value);
    }
}
