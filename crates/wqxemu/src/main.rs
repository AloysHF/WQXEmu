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

use wqxemu_ui::{DeviceSkin, SkinInput, DEFAULT_DEVICE_SCALE, MODELS, STANDARD_CANVAS_HEIGHT};

mod gamepad;

/// WQXEmu - Wenquxing Emulator
#[derive(Parser)]
#[command(name = "wqxemu", version, about)]
struct Args {
    /// Install an application and boot the device.
    #[arg(value_name = "APP", conflicts_with_all = ["list_apps", "dump_skin", "shell_only"])]
    application: Option<PathBuf>,

    /// Device filename to use for the imported application.
    #[arg(long, requires = "application")]
    name: Option<String>,

    /// Replace the exact installed filename shown by --list-apps.
    #[arg(long, requires = "application")]
    replace: Option<String>,

    /// List installed application filenames in the current device session.
    #[arg(long, conflicts_with_all = ["dump_skin", "screenshot", "shell_only"])]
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

    /// Hardware model: nc1020, pc1000, cc800, nc2000, nc2600c, nc3000, tc1000, tc1000s, tc808, tc800, tc806, cc100, cc180, cc300, cc360, cc880, nc360, pc1000a, pc110, pc120, pc200, pc220, pc260, pc270, pc500, pc530, pc560, pc700, gp150, gp160, pc505, pc506, pc1010, pc1300 or pc2300
    #[arg(long, default_value = "nc1020")]
    model: String,

    /// Integer scale factor for the window, screenshots and --lcd-only output
    #[arg(
        short = 's',
        long,
        default_value_t = DEFAULT_DEVICE_SCALE,
        help = "Integer scale factor for the window, screenshots and --lcd-only output (4 = 600 pixels high)"
    )]
    scale: u32,

    /// Show only the screen at the selected scale: the LCD panel, or the
    /// "该机型尚未支持" notice drawn as the screen for preview models
    #[arg(long, conflicts_with = "shell_only")]
    lcd_only: bool,

    /// Show only the device shell with a blank screen; skips firmware and emulation
    #[arg(long)]
    shell_only: bool,

    /// Export the blank device skin bitmap to a PNG file and exit (equivalent
    /// to --shell-only --screenshot; no firmware required). Without a PATH,
    /// export every model's standardised 1200px-high comparison canvas into
    /// tmp/work/render/<MODEL>.png
    #[arg(
        long = "dump-skin",
        value_name = "PATH",
        num_args = 0..=1,
        conflicts_with_all = ["lcd_only", "shell_only", "screenshot"]
    )]
    dump_skin: Option<Option<String>>,

    /// Take a screenshot after N frames and exit (saves as PNG)
    #[arg(short = 'S', long = "screenshot", value_name = "PATH")]
    screenshot: Option<String>,

    /// Number of frames to run before taking the screenshot (default: 30)
    #[arg(long = "screenshot-frames", default_value = "30")]
    screenshot_frames: u32,
}

/// What the frontend draws and saves. The three states are mutually exclusive:
/// the default whole-device view, `--lcd-only`, and `--shell-only`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DisplayMode {
    /// Whole device: live LCD on firmware models, the preview notice on
    /// preview models.
    Default,
    /// Screen only at `--scale`: the LCD panel, or the preview notice drawn
    /// as the screen for preview models.
    LcdOnly,
    /// Whole device with a blank glass; no firmware or emulation runs.
    ShellOnly,
}

impl DisplayMode {
    fn from_args(args: &Args) -> Self {
        if args.shell_only || args.dump_skin.is_some() {
            Self::ShellOnly
        } else if args.lcd_only {
            Self::LcdOnly
        } else {
            Self::Default
        }
    }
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

    // Resolve the selected model.
    let model = MachineModel::from_name(&args.model).ok_or_else(|| {
        anyhow::anyhow!(
            "unknown model '{}': expected nc1020, pc1000, cc800, nc2000, nc2600c, nc3000, tc1000, tc1000s, tc808, tc800, tc806, cc100, cc180, cc300, cc360, cc880, nc360, pc1000a, pc110, pc120, pc200, pc220, pc260, pc270, pc500, pc530, pc560, pc700, gp150, gp160, pc505, pc506, pc1010, pc1300 or pc2300",
            args.model
        )
    })?;
    log::info!("Selected model: {}", model.name());
    let mode = DisplayMode::from_args(&args);

    // Shell-only mode never touches firmware or emulation, for any model.
    // Emulation-only options (--state-file, --screenshot-frames) are ignored.
    if mode == DisplayMode::ShellOnly {
        anyhow::ensure!(
            args.application.is_none() && !args.list_apps,
            "--shell-only shows the device shell and cannot install or list applications"
        );
        if let Some(target) = &args.dump_skin {
            if let Some(path) = target {
                anyhow::ensure!(args.scale > 0, "Device scale must be greater than zero");
                let skin = DeviceSkin::code(model, args.scale)?;
                skin.save_png(path)?;
                log::info!("Blank shell saved to {}", path);
            } else {
                let directory = Path::new("tmp/work/render");
                std::fs::create_dir_all(directory)?;
                for model in MODELS {
                    let skin = DeviceSkin::standard(model, STANDARD_CANVAS_HEIGHT)?;
                    let path = directory.join(format!("{}.png", model.name().to_uppercase()));
                    skin.save_standard_png(
                        path.to_str().context("standard canvas path is not UTF-8")?,
                        STANDARD_CANVAS_HEIGHT,
                    )?;
                    log::info!("Standard canvas saved to {}", path.display());
                }
            }
            return Ok(());
        }
        anyhow::ensure!(args.scale > 0, "Device scale must be greater than zero");
        let skin = DeviceSkin::code(model, args.scale)?;
        if let Some(path) = args.screenshot.as_deref() {
            skin.save_png(path)?;
            log::info!("Blank shell saved to {}", path);
            return Ok(());
        }
        return run_shell_only_window(model, skin);
    }

    let files = RomFiles::for_model(&args.system_dir, model)
        .with_context(|| format!("Failed to load {} firmware", model.name()))?;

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

    // If screenshot mode, run N frames and save what the window shows for the
    // selected display mode, then exit.
    if let Some(ref screenshot_path) = args.screenshot {
        log::info!(
            "Running {} frames before taking screenshot...",
            args.screenshot_frames
        );
        for _ in 0..args.screenshot_frames {
            emu.run_frame();
        }
        let lcd = emu.framebuffer();
        save_mode_screenshot(screenshot_path, model, mode, args.scale, &lcd)?;
        log::info!("Screenshot saved to {}", screenshot_path);
        save_persistent_state_if_requested(&emu, args.state_file.as_deref())?;
        return Ok(());
    }

    let mut skin = (mode == DisplayMode::Default)
        .then(|| DeviceSkin::code(model, args.scale))
        .transpose()?;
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
    let mut show_device = mode == DisplayMode::Default;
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
                skin = Some(DeviceSkin::code(model, args.scale)?);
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

        // Get framebuffer and render. Preview models emit the notice frame,
        // which fills the screen slot both in the whole-device view and in
        // `--lcd-only`.
        let lcd = emu.framebuffer();

        let (frame, width, height) = if let Some(skin) = visible_skin {
            if model.is_preview() {
                skin.render_preview(input_state.pressed(), &mut buffer);
            } else {
                skin.render_to_surface(&lcd, input_state.pressed(), &mut buffer);
            }
            (buffer.as_slice(), skin.width(), skin.height())
        } else {
            (lcd.as_slice(), LCD_WIDTH, LCD_HEIGHT)
        };

        window
            .update_with_buffer(frame, width, height)
            .expect("Failed to update window");
    }

    save_persistent_state_if_requested(&emu, args.state_file.as_deref())?;

    Ok(())
}

/// Save what the window shows for the selected display mode as a PNG.
/// The whole-device modes save the skin at `--scale`; `--lcd-only` saves the
/// screen (LCD panel or preview notice) at `panel × scale`.
fn save_mode_screenshot(
    path: &str,
    model: MachineModel,
    mode: DisplayMode,
    scale: u32,
    lcd: &[u32],
) -> Result<()> {
    match mode {
        DisplayMode::LcdOnly => save_scaled_png(path, lcd, LCD_WIDTH, LCD_HEIGHT, scale),
        DisplayMode::Default => {
            let skin = DeviceSkin::code(model, scale)?;
            let mut pixels = Vec::new();
            if model.is_preview() {
                skin.render_preview(&[false; 64], &mut pixels);
            } else {
                skin.render_into(lcd, &[false; 64], &mut pixels);
            }
            save_pixels(path, skin.width(), skin.height(), &pixels)
        }
        DisplayMode::ShellOnly => {
            unreachable!("shell-only screenshots are handled before emulation")
        }
    }
}

/// Nearest-neighbour integer upscale of a panel-resolution RGB image.
fn save_scaled_png(
    path: &str,
    pixels: &[u32],
    width: usize,
    height: usize,
    scale: u32,
) -> Result<()> {
    anyhow::ensure!(scale > 0, "scale must be greater than zero");
    let scale = scale as usize;
    let (out_width, out_height) = (
        width
            .checked_mul(scale)
            .context("screenshot width overflow")?,
        height
            .checked_mul(scale)
            .context("screenshot height overflow")?,
    );
    let mut scaled = Vec::with_capacity(out_width * out_height);
    for src_y in 0..height {
        for _ in 0..scale {
            for src_x in 0..width {
                let pixel = pixels[src_y * width + src_x];
                for _ in 0..scale {
                    scaled.push(pixel);
                }
            }
        }
    }
    save_pixels(path, out_width, out_height, &scaled)
}

/// Save an XRGB8888 buffer as an RGB PNG.
fn save_pixels(path: &str, width: usize, height: usize, pixels: &[u32]) -> Result<()> {
    use image::{ImageBuffer, Rgb};

    let img = ImageBuffer::from_fn(width as u32, height as u32, |x, y| {
        let pixel = pixels[y as usize * width + x as usize];
        Rgb([
            ((pixel >> 16) & 0xFF) as u8,
            ((pixel >> 8) & 0xFF) as u8,
            (pixel & 0xFF) as u8,
        ])
    });

    img.save(path)?;
    Ok(())
}

/// Interactive blank-shell window: no firmware, emulation or L3 view toggle,
/// but pressed keys still highlight on the virtual keypad.
fn run_shell_only_window(model: MachineModel, skin: DeviceSkin) -> Result<()> {
    let mut window = Window::new(
        &format!("WQXEmu - {} (shell only)", model.name().to_uppercase()),
        skin.width(),
        skin.height(),
        WindowOptions {
            resize: true,
            scale_mode: minifb::ScaleMode::AspectRatioStretch,
            ..WindowOptions::default()
        },
    )
    .expect("Failed to create window");
    window.set_target_fps(30);

    let mut buffer = Vec::new();
    let mut input_state = FrontendInputState::default();
    let mut mouse_input: Option<SkinInput> = None;
    let mut gamepads = gamepad::open();

    while window.is_open() {
        input_state.set_keyboard_keys(window.get_keys().into_iter().filter_map(minifb_host_key));
        let controller = gamepads.as_mut().and_then(gamepad::poll);
        let active = window.is_active();
        let pressed =
            |button| controller.is_some_and(|pad| pad.is_pressed(gamepad::button(button)));
        input_state.set_retropad(|button| active && pressed(button));

        let mouse_down = window.get_mouse_down(minifb::MouseButton::Left);
        let next_input = if active && mouse_down {
            window
                .get_unscaled_mouse_pos(minifb::MouseMode::Discard)
                .and_then(|mouse| {
                    let (x, y) = window_to_skin_pos(
                        mouse,
                        window.get_size(),
                        (skin.width(), skin.height()),
                    )?;
                    skin.hit_test(x, y)
                })
        } else {
            None
        };
        if mouse_input != next_input {
            mouse_input = next_input;
        }
        if let Some(SkinInput::Key(key_id)) = mouse_input {
            input_state.set_pointer_key(Some(key_id));
        } else {
            input_state.set_pointer_key(None);
        }
        input_state.sync(model, |_, _| {});

        skin.render_shell_to_surface(input_state.pressed(), &mut buffer);
        window
            .update_with_buffer(&buffer, skin.width(), skin.height())
            .expect("Failed to update window");
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        map_key, save_scaled_png, validate_state_file_path, window_to_skin_pos, Args, DisplayMode,
    };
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
    fn dump_skin_takes_an_optional_output_path() {
        let args = Args::try_parse_from(["wqxemu", "--dump-skin", "skin.png"]).unwrap();
        assert_eq!(
            args.dump_skin.as_ref().and_then(|path| path.as_deref()),
            Some("skin.png")
        );
        assert_eq!(DisplayMode::from_args(&args), DisplayMode::ShellOnly);

        let all = Args::try_parse_from(["wqxemu", "--dump-skin"]).unwrap();
        assert_eq!(all.dump_skin, Some(None));
        assert_eq!(DisplayMode::from_args(&all), DisplayMode::ShellOnly);

        let default_args = Args::try_parse_from(["wqxemu"]).unwrap();
        assert!(default_args.dump_skin.is_none());
        assert_eq!(DisplayMode::from_args(&default_args), DisplayMode::Default);
    }

    #[test]
    fn preview_notice_option_is_gone() {
        assert!(Args::try_parse_from(["wqxemu", "--preview-notice", "off"]).is_err());
        assert!(Args::try_parse_from(["wqxemu", "--preview-notice", "on"]).is_err());
    }

    #[test]
    fn display_modes_are_mutually_exclusive() {
        assert!(Args::try_parse_from(["wqxemu", "--lcd-only", "--shell-only"]).is_err());
        assert!(Args::try_parse_from(["wqxemu", "--dump-skin", "s.png", "--shell-only"]).is_err());
        assert!(Args::try_parse_from(["wqxemu", "--dump-skin", "--shell-only"]).is_err());
        assert!(Args::try_parse_from(["wqxemu", "--dump-skin", "s.png", "--lcd-only"]).is_err());
        assert!(Args::try_parse_from(["wqxemu", "--dump-skin", "--lcd-only"]).is_err());
        assert!(
            Args::try_parse_from(["wqxemu", "--dump-skin", "s.png", "--screenshot", "a.png"])
                .is_err()
        );
        assert!(Args::try_parse_from(["wqxemu", "--dump-skin", "--screenshot", "a.png"]).is_err());

        let lcd = Args::try_parse_from(["wqxemu", "--lcd-only"]).unwrap();
        assert_eq!(DisplayMode::from_args(&lcd), DisplayMode::LcdOnly);

        let shell = Args::try_parse_from(["wqxemu", "--shell-only"]).unwrap();
        assert_eq!(DisplayMode::from_args(&shell), DisplayMode::ShellOnly);

        let shell_shot =
            Args::try_parse_from(["wqxemu", "--shell-only", "--screenshot", "s.png"]).unwrap();
        assert_eq!(DisplayMode::from_args(&shell_shot), DisplayMode::ShellOnly);
    }

    #[test]
    fn shell_only_rejects_application_and_list_apps() {
        assert!(Args::try_parse_from(["wqxemu", "APP.BIN", "--shell-only"]).is_err());
        assert!(Args::try_parse_from(["wqxemu", "--list-apps", "--shell-only"]).is_err());
    }

    #[test]
    fn lcd_only_screenshot_uses_nearest_neighbour_integer_upscale() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("lcd.png");
        let lcd = vec![0xFF000000u32; wqxemu_core::LCD_WIDTH * wqxemu_core::LCD_HEIGHT];
        save_scaled_png(
            path.to_str().unwrap(),
            &lcd,
            wqxemu_core::LCD_WIDTH,
            wqxemu_core::LCD_HEIGHT,
            2,
        )
        .unwrap();
        let img = image::open(&path).unwrap();
        assert_eq!(
            (img.width(), img.height()),
            (
                (wqxemu_core::LCD_WIDTH * 2) as u32,
                (wqxemu_core::LCD_HEIGHT * 2) as u32
            )
        );
        assert_eq!(
            img.to_rgb8().into_raw(),
            vec![0u8; (img.width() * img.height() * 3) as usize]
        );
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
