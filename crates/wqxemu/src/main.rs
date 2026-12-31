// WQXEmu - Standalone desktop frontend for Wenquxing emulators.
//
// This is a simple desktop application that runs the emulator in a
// window with keyboard input support. The target model is selected with
// `--model` and its firmware is read from the fixed system directory layout.

use anyhow::{Context, Result};
use clap::Parser;
use minifb::{Key, Window, WindowOptions};

use std::path::{Path, PathBuf};

use wqxemu_core::application;
#[cfg(test)]
use wqxemu_core::key_id_for_host_key;
use wqxemu_core::save::{read_persistent_state_file, write_persistent_state_file};
use wqxemu_core::{
    Emulator, FrontendInputState, HostKey, MachineModel, RetroPadButton, RomFiles, LCD_HEIGHT,
    LCD_WIDTH,
};

use wqxemu_ui::{DeviceSkin, SkinInput, DEFAULT_DEVICE_SCALE};

mod gamepad;

/// WQXEmu - Wenquxing Emulator
#[derive(Parser)]
#[command(name = "wqxemu", version, about)]
struct Args {
    /// Install an application and boot the device.
    #[arg(value_name = "APP", conflicts_with_all = ["list_apps", "dump_skin"])]
    application: Option<PathBuf>,

    /// Device filename to use for the imported application.
    #[arg(long, requires = "application")]
    name: Option<String>,

    /// Replace the exact installed filename shown by --list-apps.
    #[arg(long, requires = "application")]
    replace: Option<String>,

    /// List installed application filenames in the current device session.
    #[arg(long, conflicts_with_all = ["dump_skin", "screenshot"])]
    list_apps: bool,

    /// Directory that contains the wqxemu/<model>/ firmware folders
    #[arg(long, value_name = "DIR", default_value = "system")]
    system_dir: PathBuf,

    /// Load this persistent session if it exists and atomically update it on exit
    #[arg(
        long,
        value_name = "PATH",
        help = "Load/save a persistent session without modifying ROM or Flash dump files"
    )]
    state_file: Option<PathBuf>,

    /// Hardware model: nc1020, pc1000, cc800, nc2000, nc2600c, nc3000, tc1000, tc1000s, tc808, tc800, tc806, cc100, cc180, cc300, cc360, nc360, pc1000a, pc110, pc120, pc200, pc220, pc260, pc270, pc500, pc530, pc560, pc700, gp150, gp160, pc505, pc506, pc1010, pc1300 or pc2300
    #[arg(long, default_value = "nc1020")]
    model: String,

    /// Scale factor for the device skin (4 = 600 pixels high)
    #[arg(
        short = 's',
        long,
        default_value_t = DEFAULT_DEVICE_SCALE,
        help = "Device skin scale factor (4 = 600 pixels high)"
    )]
    scale: u32,

    /// Display the LCD at the selected scale
    #[arg(long)]
    lcd_only: bool,

    /// Export the device skin bitmap to a PNG file and exit
    #[arg(long = "dump-skin", value_name = "PATH")]
    dump_skin: Option<String>,

    /// Take a screenshot after N frames and exit (saves as PNG)
    #[arg(short = 'S', long = "screenshot", value_name = "PATH")]
    screenshot: Option<String>,

    /// Number of frames to run before taking the screenshot (default: 30)
    #[arg(long = "screenshot-frames", default_value = "30")]
    screenshot_frames: u32,

    /// Show the "该机型尚未支持" notice on preview models
    #[arg(long, value_name = "on|off", default_value = "on", value_parser = ["on", "off"])]
    preview_notice: String,
}

fn minifb_host_key(key: Key) -> Option<HostKey> {
    let host_key = match key {
        Key::A => HostKey::Letter('A'),
        Key::B => HostKey::Letter('B'),
        Key::C => HostKey::Letter('C'),
        Key::D => HostKey::Letter('D'),
        Key::E => HostKey::Letter('E'),
        Key::F => HostKey::Letter('F'),
        Key::G => HostKey::Letter('G'),
        Key::H => HostKey::Letter('H'),
        Key::I => HostKey::Letter('I'),
        Key::J => HostKey::Letter('J'),
        Key::K => HostKey::Letter('K'),
        Key::L => HostKey::Letter('L'),
        Key::M => HostKey::Letter('M'),
        Key::N => HostKey::Letter('N'),
        Key::O => HostKey::Letter('O'),
        Key::P => HostKey::Letter('P'),
        Key::Q => HostKey::Letter('Q'),
        Key::R => HostKey::Letter('R'),
        Key::S => HostKey::Letter('S'),
        Key::T => HostKey::Letter('T'),
        Key::U => HostKey::Letter('U'),
        Key::V => HostKey::Letter('V'),
        Key::W => HostKey::Letter('W'),
        Key::X => HostKey::Letter('X'),
        Key::Y => HostKey::Letter('Y'),
        Key::Z => HostKey::Letter('Z'),
        Key::Key0 => HostKey::Digit(0),
        Key::Key1 => HostKey::Digit(1),
        Key::Key2 => HostKey::Digit(2),
        Key::Key3 => HostKey::Digit(3),
        Key::Key4 => HostKey::Digit(4),
        Key::Key5 => HostKey::Digit(5),
        Key::Key6 => HostKey::Digit(6),
        Key::Key7 => HostKey::Digit(7),
        Key::Key8 => HostKey::Digit(8),
        Key::Key9 => HostKey::Digit(9),
        Key::F1 => HostKey::Function(1),
        Key::F2 => HostKey::Function(2),
        Key::F3 => HostKey::Function(3),
        Key::F4 => HostKey::Function(4),
        Key::F5 => HostKey::Function(5),
        Key::F6 => HostKey::Function(6),
        Key::F7 => HostKey::Function(7),
        Key::F8 => HostKey::Function(8),
        Key::F9 => HostKey::Function(9),
        Key::F10 => HostKey::Function(10),
        Key::F11 => HostKey::Function(11),
        Key::F12 => HostKey::Function(12),
        Key::Enter => HostKey::Return,
        Key::Escape => HostKey::Escape,
        Key::Space => HostKey::Space,
        Key::Backspace => HostKey::Backspace,
        Key::Delete => HostKey::Delete,
        Key::Up => HostKey::Up,
        Key::Down => HostKey::Down,
        Key::Left => HostKey::Left,
        Key::Right => HostKey::Right,
        Key::PageUp => HostKey::PageUp,
        Key::PageDown => HostKey::PageDown,
        Key::Period => HostKey::Period,
        Key::Comma => HostKey::Comma,
        Key::Slash => HostKey::Slash,
        Key::LeftBracket => HostKey::LeftBracket,
        Key::RightBracket => HostKey::RightBracket,
        Key::Backslash => HostKey::Backslash,
        Key::Equal => HostKey::Equals,
        _ => return None,
    };
    Some(host_key)
}

#[cfg(test)]
fn map_key(model: MachineModel, key: Key) -> Option<u8> {
    key_id_for_host_key(model, minifb_host_key(key)?)
}

/// Map a resized window coordinate through the aspect-ratio letterbox.
fn window_to_skin_pos(
    mouse: (f32, f32),
    window_size: (usize, usize),
    skin_size: (usize, usize),
) -> Option<(usize, usize)> {
    let (window_width, window_height) = (window_size.0 as f32, window_size.1 as f32);
    let (skin_width, skin_height) = (skin_size.0 as f32, skin_size.1 as f32);
    if window_width <= 0.0 || window_height <= 0.0 {
        return None;
    }

    let scale = (window_width / skin_width).min(window_height / skin_height);
    let drawn_width = skin_width * scale;
    let drawn_height = skin_height * scale;
    let offset_x = (window_width - drawn_width) / 2.0;
    let offset_y = (window_height - drawn_height) / 2.0;
    if mouse.0 < offset_x
        || mouse.0 >= offset_x + drawn_width
        || mouse.1 < offset_y
        || mouse.1 >= offset_y + drawn_height
    {
        return None;
    }

    Some((
        ((mouse.0 - offset_x) / scale) as usize,
        ((mouse.1 - offset_y) / scale) as usize,
    ))
}

fn load_persistent_state_if_present(emu: &mut Emulator, path: Option<&Path>) -> Result<bool> {
    if let Some(path) = path.filter(|path| path.exists()) {
        let state = read_persistent_state_file(path)?;
        emu.load_persistent_state(&state)
            .with_context(|| format!("Failed to load persistent state: {}", path.display()))?;
        log::info!("Persistent state loaded from {}", path.display());
        return Ok(true);
    }
    Ok(false)
}

fn save_persistent_state_if_requested(emu: &Emulator, path: Option<&Path>) -> Result<()> {
    if let Some(path) = path {
        let state = emu.save_persistent_state()?;
        write_persistent_state_file(path, &state)?;
        log::info!("Persistent state saved to {}", path.display());
    }
    Ok(())
}

fn normalized_output_path(path: &Path) -> Result<PathBuf> {
    if path.exists() {
        return std::fs::canonicalize(path)
            .with_context(|| format!("Failed to resolve path: {}", path.display()));
    }
    let file_name = path
        .file_name()
        .context("State file path must include a file name")?;
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let parent = std::fs::canonicalize(parent)
        .with_context(|| format!("Failed to resolve directory: {}", parent.display()))?;
    Ok(parent.join(file_name))
}

fn validate_state_file_path(path: Option<&Path>, files: &RomFiles) -> Result<()> {
    let Some(path) = path else {
        return Ok(());
    };
    let state_path = normalized_output_path(path)?;
    for source in [&files.rom, &files.nor, &files.nand, &files.nand0]
        .into_iter()
        .flatten()
    {
        if normalized_output_path(source)? == state_path {
            anyhow::bail!(
                "State file must not overwrite a ROM or Flash dump: {}",
                path.display()
            );
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    env_logger::init();

    let args = Args::parse();

    // Resolve the firmware set for the selected model
    let model = MachineModel::from_name(&args.model).ok_or_else(|| {
        anyhow::anyhow!(
            "unknown model '{}': expected nc1020, pc1000, cc800, nc2000, nc2600c, nc3000, tc1000, tc1000s, tc808, tc800, tc806, cc100, cc180, cc300, cc360, nc360, pc1000a, pc110, pc120, pc200, pc220, pc260, pc270, pc500, pc530, pc560, pc700, gp150, gp160, pc505, pc506, pc1010, pc1300 or pc2300",
            args.model
        )
    })?;
    let files = RomFiles::for_model(&args.system_dir, model)
        .with_context(|| format!("Failed to load {} firmware", model.name()))?;
    log::info!("Selected model: {}", model.name());

    // If skin dump mode, export the skin bitmap and exit without emulating.
    if let Some(ref path) = args.dump_skin {
        let skin = DeviceSkin::code(model, args.scale)?;
        skin.save_png(path)?;
        log::info!("Device skin saved to {}", path);
        return Ok(());
    }

    validate_state_file_path(args.state_file.as_deref(), &files)?;

    // Create emulator
    let mut emu = Emulator::new(model, &files)?;
    emu.reset();
    load_persistent_state_if_present(&mut emu, args.state_file.as_deref())?;

    if args.list_apps {
        for name in emu.installed_applications()? {
            println!("{name}");
        }
        return Ok(());
    }

    if let Some(path) = &args.application {
        let name = args
            .name
            .as_deref()
            .or_else(|| path.file_name()?.to_str())
            .context("Provide an ASCII device filename with --name")?;
        let format = |path: &Path| {
            path.extension()
                .and_then(|ext| ext.to_str())
                .and_then(application::Format::from_extension)
        };
        if let Some(source @ (application::Format::Bas | application::Format::Lav)) = format(path) {
            anyhow::ensure!(
                format(Path::new(name)) == Some(source),
                "The device filename must keep the source application's extension"
            );
        }
        let payload = application::read_program(path)?;
        emu.install_application(name, &payload, args.replace.as_deref())
            .with_context(|| format!("Install {} on {}", path.display(), model.name()))?;
        log::info!("Installed {name}. Open it from the device application menu.");
    }

    log::info!("Emulator initialized, PC=0x{:04X}", emu.pc());

    // If screenshot mode, run N frames and save screenshot to the
    // user-provided path, then exit.
    if let Some(ref screenshot_path) = args.screenshot {
        log::info!(
            "Running {} frames before taking screenshot...",
            args.screenshot_frames
        );
        for _ in 0..args.screenshot_frames {
            emu.run_frame();
        }
        let pixels = emu.framebuffer();
        let pixels = if model.is_preview() && args.preview_notice == "off" {
            vec![0xFFFF_FFFF; LCD_WIDTH * LCD_HEIGHT]
        } else {
            pixels
        };
        save_screenshot(&pixels, screenshot_path)?;
        log::info!("Screenshot saved to {}", screenshot_path);
        save_persistent_state_if_requested(&emu, args.state_file.as_deref())?;
        return Ok(());
    }

    let mut skin = (!args.lcd_only)
        .then(|| DeviceSkin::code(model, args.scale))
        .transpose()?;
    if let Some(skin) = &mut skin {
        skin.set_notice_enabled(args.preview_notice == "on");
    }
    let preview_lcd_blank = (model.is_preview() && args.preview_notice == "off")
        .then(|| vec![0xFFFF_FFFF; LCD_WIDTH * LCD_HEIGHT]);
    let (window_width, window_height) = if let Some(skin) = &skin {
        (skin.width(), skin.height())
    } else {
        anyhow::ensure!(args.scale > 0, "LCD scale must be greater than zero");
        let scale = args.scale as usize;
        (
            LCD_WIDTH.checked_mul(scale).context("LCD width overflow")?,
            LCD_HEIGHT
                .checked_mul(scale)
                .context("LCD height overflow")?,
        )
    };

    let mut window = Window::new(
        &format!("WQXEmu - {}", model.name().to_uppercase()),
        window_width,
        window_height,
        WindowOptions {
            resize: true,
            scale_mode: minifb::ScaleMode::AspectRatioStretch,
            ..WindowOptions::default()
        },
    )
    .expect("Failed to create window");

    window.set_target_fps(emu.frame_rate() as usize);

    // Main event loop
    let mut buffer = Vec::new();
    let mut input_state = FrontendInputState::default();
    let mut mouse_input: Option<SkinInput> = None;
    let mut gamepads = gamepad::open();
    let mut show_device = !args.lcd_only;
    let mut l3_down = false;
    let mut wait_for_mouse_release = false;

    while window.is_open() {
        // Sample current levels without waiting for minifb to report key edges.
        input_state.set_keyboard_keys(window.get_keys().into_iter().filter_map(minifb_host_key));

        let controller = gamepads.as_mut().and_then(gamepad::poll);
        let active = window.is_active();
        let pressed =
            |button| controller.is_some_and(|pad| pad.is_pressed(gamepad::button(button)));
        let next_l3_down = pressed(RetroPadButton::L3);
        input_state.set_retropad(|button| active && pressed(button));

        let mouse_down = window.get_mouse_down(minifb::MouseButton::Left);
        if active && next_l3_down && !l3_down {
            show_device = !show_device;
            if show_device && skin.is_none() {
                let mut created = DeviceSkin::code(model, args.scale)?;
                created.set_notice_enabled(args.preview_notice == "on");
                skin = Some(created);
            }
            wait_for_mouse_release = mouse_down;
        }
        l3_down = next_l3_down;
        wait_for_mouse_release &= mouse_down;
        let visible_skin = skin.as_ref().filter(|_| show_device);

        // Mouse: click the virtual keypad.
        let next_input = visible_skin.and_then(|skin| {
            if !mouse_down || wait_for_mouse_release {
                return None;
            }
            let mouse = window.get_unscaled_mouse_pos(minifb::MouseMode::Discard)?;
            let (x, y) =
                window_to_skin_pos(mouse, window.get_size(), (skin.width(), skin.height()))?;
            skin.hit_test(x, y)
        });
        if mouse_input != next_input {
            if next_input == Some(SkinInput::Reset) {
                emu.reset();
                input_state.reset_applied();
            }
            mouse_input = next_input;
        }
        if let Some(SkinInput::Key(key_id)) = mouse_input {
            input_state.set_pointer_key(Some(key_id));
        } else {
            input_state.set_pointer_key(None);
        }
        input_state.sync(model, |key_id, down| emu.set_key(key_id, down));

        // Run one frame
        emu.run_frame();

        // Get framebuffer and render. For preview models with the notice
        // disabled, show the unpowered LCD glass instead of the notice frame.
        let pixels = emu.framebuffer();
        let lcd_pixels = preview_lcd_blank.as_deref().unwrap_or(&pixels);

        let (frame, width, height) = if let Some(skin) = visible_skin {
            skin.render_into(lcd_pixels, input_state.pressed(), &mut buffer);
            (buffer.as_slice(), skin.width(), skin.height())
        } else {
            (lcd_pixels, LCD_WIDTH, LCD_HEIGHT)
        };

        window
            .update_with_buffer(frame, width, height)
            .expect("Failed to update window");
    }

    save_persistent_state_if_requested(&emu, args.state_file.as_deref())?;

    Ok(())
}

/// Save framebuffer as PNG screenshot
fn save_screenshot(pixels: &[u32], path: &str) -> Result<()> {
    use image::{ImageBuffer, Rgba};

    let width = LCD_WIDTH as u32;
    let height = LCD_HEIGHT as u32;

    let img = ImageBuffer::from_fn(width, height, |x, y| {
        let idx = (y * width + x) as usize;
        let pixel = pixels[idx];
        let r = ((pixel >> 16) & 0xFF) as u8;
        let g = ((pixel >> 8) & 0xFF) as u8;
        let b = (pixel & 0xFF) as u8;
        let a = ((pixel >> 24) & 0xFF) as u8;
        Rgba([r, g, b, a])
    });

    img.save(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{map_key, validate_state_file_path, window_to_skin_pos, Args};
    use clap::Parser;
    use minifb::Key;
    use std::path::{Path, PathBuf};
    use wqxemu_core::save::{read_persistent_state_file, write_persistent_state_file};
    use wqxemu_core::{key_ids, MachineModel, RomFiles};

    #[test]
    fn system_dir_and_model_have_fixed_defaults() {
        let args = Args::try_parse_from(["wqxemu"]).unwrap();
        assert_eq!(args.system_dir, PathBuf::from("system"));
        assert_eq!(args.model, "nc1020");

        let args =
            Args::try_parse_from(["wqxemu", "--system-dir", "tmp/system", "--model", "nc3000"])
                .unwrap();
        assert_eq!(args.system_dir, PathBuf::from("tmp/system"));
        assert_eq!(args.model, "nc3000");
    }

    #[test]
    fn firmware_file_options_are_rejected() {
        assert!(
            Args::try_parse_from(["wqxemu", "--system-dir", "roms", "--rom", "system.bin"])
                .is_err()
        );
        assert!(
            Args::try_parse_from(["wqxemu", "--system-dir", "roms", "--nor", "flash.nor"]).is_err()
        );
        assert!(
            Args::try_parse_from(["wqxemu", "--system-dir", "roms", "--nand", "flash.nand"])
                .is_err()
        );
        assert!(
            Args::try_parse_from(["wqxemu", "--system-dir", "roms", "--nand0", "flash.nand0"])
                .is_err()
        );
    }

    #[test]
    fn replacement_requires_an_application_and_listing_is_read_only() {
        assert!(Args::try_parse_from(["wqxemu", "--replace", "OLD.BIN"]).is_err());
        assert!(Args::try_parse_from(["wqxemu", "--list-apps", "APP.BIN"]).is_err());
        let args = Args::try_parse_from(["wqxemu", "APP.BIN", "--replace", "OLD.BIN"]).unwrap();
        assert_eq!(args.application.as_deref(), Some(Path::new("APP.BIN")));
        assert_eq!(args.replace.as_deref(), Some("OLD.BIN"));
    }

    #[test]
    fn persistent_state_file_is_opt_in_and_accepts_any_path() {
        let default_args = Args::try_parse_from(["wqxemu"]).unwrap();
        assert!(default_args.state_file.is_none());

        let enabled_args = Args::try_parse_from(["wqxemu", "--state-file", "device.wqxs"]).unwrap();
        assert_eq!(enabled_args.state_file, Some(PathBuf::from("device.wqxs")));
    }

    #[test]
    fn dump_skin_takes_an_output_path() {
        let args = Args::try_parse_from(["wqxemu", "--dump-skin", "skin.png"]).unwrap();
        assert_eq!(args.dump_skin.as_deref(), Some("skin.png"));

        let default_args = Args::try_parse_from(["wqxemu"]).unwrap();
        assert!(default_args.dump_skin.is_none());
    }

    /// The code skin is the only device renderer, so the former skin-source
    /// switch must no longer be accepted.
    #[test]
    fn skin_selection_option_is_gone() {
        assert!(Args::try_parse_from(["wqxemu", "--skin", "code"]).is_err());
        assert!(Args::try_parse_from(["wqxemu", "--skin", "image"]).is_err());
    }

    #[test]
    fn persistent_state_file_must_not_alias_a_source_dump() {
        let files = RomFiles::new(None, Some(PathBuf::from("device.nor")), None, None);
        assert!(validate_state_file_path(Some(Path::new("device.wqxs")), &files).is_ok());
        assert!(validate_state_file_path(Some(Path::new("device.nor")), &files).is_err());
    }

    #[test]
    fn persistent_state_file_is_compressed_and_atomically_replaced() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("device.wqxs");

        write_persistent_state_file(&path, b"first state").unwrap();
        write_persistent_state_file(&path, b"replacement state").unwrap();

        assert_eq!(
            read_persistent_state_file(&path).unwrap(),
            b"replacement state"
        );
    }

    #[test]
    fn resized_window_coordinates_follow_the_letterboxed_skin() {
        assert_eq!(
            window_to_skin_pos((400.0, 300.0), (800, 600), (400, 600)),
            Some((200, 300))
        );
        assert_eq!(
            window_to_skin_pos((100.0, 300.0), (800, 600), (400, 600)),
            None
        );
    }

    #[test]
    fn nc1020_pc_keyboard_uses_reference_matrix_ids() {
        assert_eq!(map_key(MachineModel::Nc1020, Key::F5), Some(key_ids::F5));
        assert_eq!(map_key(MachineModel::Nc1020, Key::F9), Some(key_ids::F9));
        assert_eq!(map_key(MachineModel::Nc1020, Key::Q), Some(0x20));
        assert_eq!(map_key(MachineModel::Nc1020, Key::A), Some(0x28));
        assert_eq!(map_key(MachineModel::Nc1020, Key::Space), Some(0x3E));
        assert_eq!(map_key(MachineModel::Nc1020, Key::Key1), Some(0x34));
        assert_eq!(map_key(MachineModel::Nc1020, Key::LeftBracket), Some(0x38));
        assert_eq!(map_key(MachineModel::Nc1020, Key::RightBracket), Some(0x39));
        assert_eq!(map_key(MachineModel::Nc1020, Key::Backslash), Some(0x3a));
        assert_eq!(map_key(MachineModel::Nc1020, Key::Period), Some(0x3d));
    }
}
