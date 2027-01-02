// WQXEmu libretro core - RetroArch integration for Wenquxing emulators.
//
// This crate implements the libretro C API, allowing WQXEmu to be loaded
// as a core in RetroArch. It wraps the platform-independent wqxemu-core
// emulator and bridges it to the libretro callbacks.

#![allow(clippy::upper_case_acronyms)]
#![allow(static_mut_refs)]
#![allow(dead_code)]
#![allow(unused_imports)]
#![allow(unused_variables)]
#![allow(private_interfaces)]
#![allow(clippy::not_unsafe_ptr_arg_deref)]
#![allow(clippy::manual_range_contains)]

#[cfg(feature = "libnx")]
mod newlib;
// Used by newlib.rs, and tested on the host
#[cfg_attr(not(feature = "libnx"), allow(dead_code))]
mod switch_dirent;
#[cfg(all(
    feature = "libnx",
    not(all(target_arch = "aarch64", target_os = "linux"))
))]
compile_error!("the libnx feature is only for the Switch build (aarch64-unknown-linux-gnu, see .gitlab-ci.yml)");

use anyhow::Context as _;
use std::collections::VecDeque;
use std::ffi::{c_void, CStr, CString};
use std::os::raw::c_char;
use std::panic;
use std::path::{Path, PathBuf};
use std::ptr;

#[cfg(not(target_os = "emscripten"))]
use wqxemu_core::application;
#[cfg(test)]
use wqxemu_core::key_id_for_host_key;
#[cfg(not(target_os = "emscripten"))]
use wqxemu_core::save::{read_persistent_state_file, write_persistent_state_file};
use wqxemu_core::{machine, machine::FIRMWARE_ROOT};
use wqxemu_core::{
    Emulator, FrontendInputState, HostKey, MachineModel, RetroPadButton, RomFiles, LCD_HEIGHT,
    LCD_WIDTH,
};

#[cfg(not(target_os = "emscripten"))]
mod presentation;

#[cfg(not(target_os = "emscripten"))]
use presentation::{Presentation, ShellMode};

// ============================================================
// libretro constants
// ============================================================

const RETRO_API_VERSION: u32 = 1;
const RETRO_REGION_NTSC: u32 = 0;

// Environment commands
const RETRO_ENVIRONMENT_SET_PIXEL_FORMAT: u32 = 10;
const RETRO_ENVIRONMENT_SET_MESSAGE: u32 = 6;
const RETRO_ENVIRONMENT_GET_SYSTEM_DIRECTORY: u32 = 9;
const RETRO_ENVIRONMENT_SET_INPUT_DESCRIPTORS: u32 = 11;
const RETRO_ENVIRONMENT_SET_KEYBOARD_CALLBACK: u32 = 12;
const RETRO_ENVIRONMENT_GET_VARIABLE: u32 = 15;
const RETRO_ENVIRONMENT_SET_VARIABLES: u32 = 16;
const RETRO_ENVIRONMENT_SET_SUPPORT_NO_GAME: u32 = 18;
const RETRO_ENVIRONMENT_GET_LOG_INTERFACE: u32 = 27;
const RETRO_ENVIRONMENT_GET_SAVE_DIRECTORY: u32 = 31;

// Log levels
const RETRO_LOG_DEBUG: u32 = 0;
const RETRO_LOG_INFO: u32 = 1;
const RETRO_LOG_WARN: u32 = 2;
const RETRO_LOG_ERROR: u32 = 3;

// Pixel format
const RETRO_PIXEL_FORMAT_XRGB8888: u32 = 1;

// Memory types
const RETRO_MEMORY_SAVE_RAM: u32 = 0;
const RETRO_MEMORY_SYSTEM_RAM: u32 = 2;

const SERIALIZATION_BUFFER_SIZE: usize = 1024 * 1024;
const SERIALIZATION_HEADER_SIZE: usize = 12;
const SERIALIZATION_MAGIC: &[u8; 4] = b"WQXS";
const SERIALIZATION_FORMAT_VERSION: u8 = 1;

// Joypad constants
const RETRO_DEVICE_JOYPAD: u32 = 1;

// Keyboard constants
const RETROK_RETURN: u32 = 13;
const RETROK_ESCAPE: u32 = 27;
const RETROK_SPACE: u32 = 32;
const RETROK_COMMA: u32 = 44;
const RETROK_PERIOD: u32 = 46;
const RETROK_SLASH: u32 = 47;
const RETROK_EQUALS: u32 = 61;
const RETROK_LEFTBRACKET: u32 = 91;
const RETROK_BACKSLASH: u32 = 92;
const RETROK_RIGHTBRACKET: u32 = 93;
const RETROK_LEFT: u32 = 276;
const RETROK_UP: u32 = 273;
const RETROK_RIGHT: u32 = 275;
const RETROK_DOWN: u32 = 274;
const RETROK_A: u32 = 97;
const RETROK_Z: u32 = 122;
const RETROK_0: u32 = 48;
const RETROK_9: u32 = 57;
const RETROK_F1: u32 = 282;
const RETROK_F12: u32 = 293;
const RETROK_BACKSPACE: u32 = 8;
const RETROK_DELETE: u32 = 127;
const RETROK_PAGEUP: u32 = 280;
const RETROK_PAGEDOWN: u32 = 281;

// ============================================================
// libretro types
// ============================================================

type RetroEnvironmentT = Option<unsafe extern "C" fn(cmd: u32, data: *mut c_void) -> bool>;
type RetroVideoRefreshT =
    Option<unsafe extern "C" fn(data: *const c_void, width: u32, height: u32, pitch: usize)>;
type RetroAudioSampleT = Option<unsafe extern "C" fn(left: i16, right: i16)>;
type RetroAudioSampleBatchT =
    Option<unsafe extern "C" fn(data: *const i16, frames: usize) -> usize>;
type RetroInputPollT = Option<unsafe extern "C" fn()>;
type RetroInputStateT =
    Option<unsafe extern "C" fn(port: u32, device: u32, index: u32, id: u32) -> i16>;
type RetroKeyboardEventT =
    Option<unsafe extern "C" fn(down: bool, keycode: u32, character: u32, key_modifiers: u16)>;

#[repr(C)]
struct RetroKeyboardCallback {
    callback: RetroKeyboardEventT,
}

/// Frontend logging callback.
///
/// libretro declares it C-variadic, but over wasm the callee signature carries
/// a hidden varargs pointer, so calling it from Rust traps with "function
/// signature mismatch". Native builds call it with the message as the format
/// string and no arguments; Emscripten builds log to stderr instead.
#[cfg(not(target_os = "emscripten"))]
type RetroLogT = Option<unsafe extern "C" fn(level: u32, fmt: *const c_char)>;

#[cfg(not(target_os = "emscripten"))]
#[repr(C)]
struct RetroLogCallback {
    log: RetroLogT,
}

#[repr(C)]
struct RetroSystemInfo {
    library_name: *const c_char,
    library_version: *const c_char,
    valid_extensions: *const c_char,
    need_fullpath: bool,
    block_extract: bool,
}

#[repr(C)]
struct RetroGameGeometry {
    base_width: u32,
    base_height: u32,
    max_width: u32,
    max_height: u32,
    aspect_ratio: f32,
}

impl RetroGameGeometry {
    fn new(width: usize, height: usize, (max_width, max_height): (usize, usize)) -> Self {
        Self {
            base_width: width as u32,
            base_height: height as u32,
            max_width: max_width as u32,
            max_height: max_height as u32,
            aspect_ratio: width as f32 / height as f32,
        }
    }
}

#[repr(C)]
struct RetroSystemTiming {
    fps: f64,
    sample_rate: f64,
}

#[repr(C)]
struct RetroSystemAvInfo {
    geometry: RetroGameGeometry,
    timing: RetroSystemTiming,
}

#[repr(C)]
struct RetroGameInfo {
    path: *const c_char,
    data: *const c_void,
    size: usize,
    meta: *const c_char,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct RetroVariable {
    key: *const c_char,
    value: *const c_char,
}

#[repr(C)]
struct RetroInputDescriptor {
    port: u32,
    device: u32,
    index: u32,
    id: u32,
    description: *const c_char,
}

#[repr(C)]
struct RetroMessage {
    msg: *const c_char,
    frames: u32,
}

// ============================================================
// Global state
// ============================================================

static mut EMULATOR: Option<Emulator> = None;
static mut ENV_CB: RetroEnvironmentT = None;
static mut VIDEO_CB: RetroVideoRefreshT = None;
static mut AUDIO_CB: RetroAudioSampleT = None;
static mut AUDIO_BATCH_CB: RetroAudioSampleBatchT = None;
static mut INPUT_POLL_CB: RetroInputPollT = None;
static mut INPUT_STATE_CB: RetroInputStateT = None;
static mut SYSTEM_DIR: Option<String> = None;
static mut SAVE_DIR: Option<String> = None;
static mut PERSISTENT_STATE_PATH: Option<PathBuf> = None;
static mut FRONTEND_INPUT: Option<FrontendInputState> = None;
static mut PENDING_AUDIO: Option<VecDeque<i16>> = None;
#[cfg(not(target_os = "emscripten"))]
static mut PRESENTATION: Option<Presentation> = None;
#[cfg(not(target_os = "emscripten"))]
static mut LOG_CB: RetroLogT = None;

// ============================================================
// Frontend logging
// ============================================================

/// Forwards the `log` crate to the frontend's log interface.
///
/// RetroDroid (and RetroArch) surface this in their log viewer, which is the
/// only place a failed load can be diagnosed on Android.
struct FrontendLogger;

static FRONTEND_LOGGER: FrontendLogger = FrontendLogger;

impl log::Log for FrontendLogger {
    fn enabled(&self, _metadata: &log::Metadata<'_>) -> bool {
        true
    }

    fn log(&self, record: &log::Record<'_>) {
        let message = record.args().to_string();

        // EmulatorJS forwards stderr to the browser console.
        #[cfg(target_os = "emscripten")]
        eprintln!("{message}");

        // The message itself is the format string, so percent signs have to be
        // escaped before reaching the frontend's printf.
        #[cfg(not(target_os = "emscripten"))]
        unsafe {
            let Some(callback) = LOG_CB else {
                return;
            };
            let Ok(message) = CString::new(message.replace('%', "%%")) else {
                return;
            };
            callback(retro_log_level(record.level()), message.as_ptr());
        }
    }

    fn flush(&self) {}
}

fn retro_log_level(level: log::Level) -> u32 {
    match level {
        log::Level::Error => RETRO_LOG_ERROR,
        log::Level::Warn => RETRO_LOG_WARN,
        log::Level::Info => RETRO_LOG_INFO,
        log::Level::Debug | log::Level::Trace => RETRO_LOG_DEBUG,
    }
}

// ============================================================
// Helper functions
// ============================================================

unsafe fn get_emulator() -> &'static Emulator {
    EMULATOR.as_ref().expect("Emulator not initialized")
}

unsafe fn get_emulator_mut() -> &'static mut Emulator {
    EMULATOR.as_mut().expect("Emulator not initialized")
}

/// Run `body`, turning a panic into `fallback`.
///
/// A panic must never unwind across the C ABI: the frontend is a host process
/// (RetroArch, RetroDroid) that would be torn down with us. Swallowing the
/// panic keeps the session recoverable and leaves a log entry behind.
fn guard<T>(fallback: T, body: impl FnOnce() -> T) -> T {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(body)) {
        Ok(value) => value,
        Err(payload) => {
            let detail = payload
                .downcast_ref::<&str>()
                .map(|text| (*text).to_owned())
                .or_else(|| payload.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "unknown panic".to_owned());
            log::error!("WQXEmu libretro entry point panicked: {detail}");
            fallback
        }
    }
}

unsafe fn environment(cmd: u32, data: *mut c_void) -> bool {
    ENV_CB.map(|cb| cb(cmd, data)).unwrap_or(false)
}

/// Root below which every frontend keeps its firmware.
///
/// EmulatorJS extracts archives into the wasm filesystem root and does not
/// report a RetroArch system directory, so `/` is the root there.
unsafe fn firmware_root() -> Option<PathBuf> {
    #[cfg(target_os = "emscripten")]
    {
        Some(PathBuf::from("/"))
    }
    #[cfg(not(target_os = "emscripten"))]
    {
        SYSTEM_DIR.as_deref().map(PathBuf::from)
    }
}

/// Model selected by the `wqxemu_model` core option.
unsafe fn selected_model() -> MachineModel {
    let mut variable = RetroVariable {
        key: c"wqxemu_model".as_ptr(),
        value: ptr::null(),
    };
    if environment(
        RETRO_ENVIRONMENT_GET_VARIABLE,
        &mut variable as *mut RetroVariable as *mut c_void,
    ) && !variable.value.is_null()
    {
        if let Some(model) = CStr::from_ptr(variable.value)
            .to_str()
            .ok()
            .and_then(MachineModel::from_name)
        {
            return model;
        }
    }
    MachineModel::Nc1020
}

/// Model named by the only model folder in the browser firmware archive.
///
/// EmulatorJS exposes no core-option UI, so there the folder layout selects
/// the model. Several model folders are rejected instead of guessed.
#[cfg(target_os = "emscripten")]
fn archived_model(root: &Path) -> anyhow::Result<Option<MachineModel>> {
    let Some(directory) = machine::exact_child(root, FIRMWARE_ROOT).filter(|path| path.is_dir())
    else {
        return Ok(None);
    };

    let mut models = Vec::new();
    for entry in std::fs::read_dir(&directory)
        .with_context(|| format!("Failed to read directory: {}", directory.display()))?
    {
        let entry = entry?;
        if !entry.path().is_dir() {
            continue;
        }
        if let Some(model) = entry.file_name().to_str().and_then(MachineModel::from_name) {
            models.push(model);
        }
    }
    models.sort_by_key(|model| model.name());
    models.dedup();

    match models.as_slice() {
        [] => Ok(None),
        [model] => Ok(Some(*model)),
        _ => anyhow::bail!(
            "multiple model folders in {}/{}: {}; keep only one model per archive",
            root.display(),
            FIRMWARE_ROOT,
            models
                .iter()
                .map(|model| model.name())
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// Select the firmware and model for a new session.
///
/// Firmware always comes from the fixed `<system>/wqxemu/<model>/` layout;
/// content is never consulted.
unsafe fn resolve_firmware() -> anyhow::Result<(MachineModel, RomFiles)> {
    let root = firmware_root().context("the frontend did not report a system directory")?;

    #[cfg(target_os = "emscripten")]
    let model = match archived_model(&root)? {
        Some(model) => model,
        None => selected_model(),
    };
    #[cfg(not(target_os = "emscripten"))]
    let model = selected_model();

    let files = RomFiles::for_model(&root, model)
        .with_context(|| format!("Invalid {} firmware set", model.name()))?;
    Ok((model, files))
}

unsafe fn show_message(message: &str, frames: u32) {
    let Ok(message) = CString::new(message) else {
        return;
    };
    let mut retro_message = RetroMessage {
        msg: message.as_ptr(),
        frames,
    };
    environment(
        RETRO_ENVIRONMENT_SET_MESSAGE,
        &mut retro_message as *mut RetroMessage as *mut c_void,
    );
}

unsafe fn report_error(message: &str) {
    log::error!("{message}");
    show_message(message, 300);
}

unsafe fn request_pixel_format() -> bool {
    let mut pixel_format = RETRO_PIXEL_FORMAT_XRGB8888;
    if environment(
        RETRO_ENVIRONMENT_SET_PIXEL_FORMAT,
        &mut pixel_format as *mut u32 as *mut c_void,
    ) {
        true
    } else {
        report_error("The frontend does not support the required XRGB8888 pixel format");
        false
    }
}

#[cfg(not(target_os = "emscripten"))]
fn persistent_state_path(
    save_dir: &Path,
    model: MachineModel,
    firmware_fingerprint: u64,
) -> PathBuf {
    save_dir
        .join(model.name())
        .join(format!("{firmware_fingerprint:016x}.wqxs"))
}

#[cfg(not(target_os = "emscripten"))]
struct ApplicationContent {
    name: String,
    payload: Vec<u8>,
}

#[cfg(not(target_os = "emscripten"))]
impl ApplicationContent {
    /// Read only while the libretro frontend's content pointers are valid.
    unsafe fn read(info: &RetroGameInfo, model: MachineModel) -> anyhow::Result<Self> {
        let path = if info.path.is_null() {
            None
        } else {
            let path = CStr::from_ptr(info.path).to_str()?;
            (!path.is_empty()).then(|| Path::new(path))
        };
        let fallback = if let Some(path) = path {
            match path.extension().and_then(|ext| ext.to_str()).and_then(application::Format::from_extension) {
                Some(application::Format::Bin) => "APP.BIN",
                Some(application::Format::Bas) if model == MachineModel::Nc1020 => "APP.BAS",
                Some(application::Format::Bas) => anyhow::bail!("GVBASIC BAS import requires NC1020"),
                _ => anyhow::bail!("Expected a BIN or NC1020 BAS application. Use Start Core to boot system firmware."),
            }
        } else {
            "APP.BIN"
        };
        let payload = if !info.data.is_null() {
            anyhow::ensure!(
                (1..=application::MAX_SIZE).contains(&info.size),
                "Invalid application size"
            );
            std::slice::from_raw_parts(info.data.cast::<u8>(), info.size).to_vec()
        } else {
            application::read_program(path.context("Missing application content")?)?
        };
        let name = path
            .and_then(Path::file_name)
            .and_then(|name| name.to_str())
            .filter(|name| application::validate_name(model, name).is_ok())
            .unwrap_or(fallback)
            .to_owned();
        Ok(Self { name, payload })
    }

    fn state_path(&self, save_dir: &Path, model: MachineModel, firmware: u64) -> PathBuf {
        let id = application::fingerprint(&self.name, &self.payload);
        save_dir
            .join(model.name())
            .join(format!("{firmware:016x}"))
            .join(format!("{id:016x}.wqxs"))
    }
}

#[cfg(not(target_os = "emscripten"))]
unsafe fn persist_active_emulator() {
    let (Some(emulator), Some(path)) = (EMULATOR.as_ref(), PERSISTENT_STATE_PATH.as_deref()) else {
        return;
    };
    let result = emulator
        .save_persistent_state()
        .and_then(|state| write_persistent_state_file(path, &state));
    match result {
        Ok(()) => log::info!("Persistent state saved to {}", path.display()),
        Err(error) => report_error(&format!(
            "Failed to save persistent state {}: {error}",
            path.display()
        )),
    }
}

#[cfg(target_os = "emscripten")]
unsafe fn persist_active_emulator() {
    // Browser sessions rely on the frontend's save states; there is no host
    // filesystem to keep a cross-process session in.
}

fn machine_model_tag(model: MachineModel) -> u8 {
    match model {
        MachineModel::Nc1020 => 0,
        MachineModel::Pc1000 => 1,
        MachineModel::Cc800 => 2,
        MachineModel::Nc2000 => 3,
        MachineModel::Nc2600c => 9,
        MachineModel::Nc3000 => 4,
        MachineModel::Tc1000 => 5,
        MachineModel::Tc1000s => 6,
        MachineModel::Tc808 => 7,
        MachineModel::Tc800 => 8,
        MachineModel::Tc806 => 10,
        MachineModel::Cc100 => 11,
        MachineModel::Cc180 => 12,
        MachineModel::Cc300 => 13,
        MachineModel::Cc360 => 14,
        MachineModel::Nc360 => 15,
        MachineModel::Pc1000a => 16,
        MachineModel::Pc110 => 17,
        MachineModel::Pc120 => 18,
        MachineModel::Pc200 => 19,
        MachineModel::Pc220 => 20,
        MachineModel::Pc260 => 21,
        MachineModel::Pc270 => 22,
        MachineModel::Pc500 => 23,
        MachineModel::Pc530 => 24,
        MachineModel::Pc560 => 25,
        MachineModel::Pc700 => 26,
        MachineModel::Gp150 => 27,
        MachineModel::Gp160 => 28,
        MachineModel::Pc505 => 29,
        MachineModel::Pc506 => 30,
        MachineModel::Pc1010 => 31,
        MachineModel::Pc1300 => 32,
        MachineModel::Pc2300 => 33,
        MachineModel::Cc880 => 34,
    }
}

fn write_serialized_state(model: MachineModel, payload: &[u8], output: &mut [u8]) -> bool {
    let Ok(payload_size) = u32::try_from(payload.len()) else {
        return false;
    };
    let Some(required_size) = SERIALIZATION_HEADER_SIZE.checked_add(payload.len()) else {
        return false;
    };
    if required_size > output.len() {
        return false;
    }

    output.fill(0);
    output[..4].copy_from_slice(SERIALIZATION_MAGIC);
    output[4] = SERIALIZATION_FORMAT_VERSION;
    output[5] = machine_model_tag(model);
    output[8..SERIALIZATION_HEADER_SIZE].copy_from_slice(&payload_size.to_le_bytes());
    output[SERIALIZATION_HEADER_SIZE..required_size].copy_from_slice(payload);
    true
}

fn serialized_state_payload(model: MachineModel, data: &[u8]) -> Option<&[u8]> {
    if data.len() < SERIALIZATION_HEADER_SIZE
        || &data[..4] != SERIALIZATION_MAGIC
        || data[4] != SERIALIZATION_FORMAT_VERSION
        || data[5] != machine_model_tag(model)
    {
        return None;
    }

    let payload_size = u32::from_le_bytes(data[8..SERIALIZATION_HEADER_SIZE].try_into().ok()?);
    let payload_size = usize::try_from(payload_size).ok()?;
    let end = SERIALIZATION_HEADER_SIZE.checked_add(payload_size)?;
    data.get(SERIALIZATION_HEADER_SIZE..end)
}

fn retro_host_key(keycode: u32) -> Option<HostKey> {
    let host_key = match keycode {
        RETROK_RETURN => HostKey::Return,
        RETROK_ESCAPE => HostKey::Escape,
        RETROK_SPACE => HostKey::Space,
        RETROK_BACKSPACE => HostKey::Backspace,
        RETROK_DELETE => HostKey::Delete,
        RETROK_UP => HostKey::Up,
        RETROK_DOWN => HostKey::Down,
        RETROK_LEFT => HostKey::Left,
        RETROK_RIGHT => HostKey::Right,
        RETROK_PAGEUP => HostKey::PageUp,
        RETROK_PAGEDOWN => HostKey::PageDown,
        RETROK_PERIOD => HostKey::Period,
        RETROK_COMMA => HostKey::Comma,
        RETROK_SLASH => HostKey::Slash,
        RETROK_LEFTBRACKET => HostKey::LeftBracket,
        RETROK_RIGHTBRACKET => HostKey::RightBracket,
        RETROK_BACKSLASH => HostKey::Backslash,
        RETROK_EQUALS => HostKey::Equals,
        key if (RETROK_F1..=RETROK_F12).contains(&key) => {
            HostKey::Function((key - RETROK_F1 + 1) as u8)
        }
        key if (RETROK_A..=RETROK_Z).contains(&key) => {
            HostKey::Letter(char::from_u32(key)?.to_ascii_uppercase())
        }
        key if (RETROK_0..=RETROK_9).contains(&key) => HostKey::Digit((key - RETROK_0) as u8),
        _ => return None,
    };
    Some(host_key)
}

/// Map a RetroArch keyboard keycode to the active model's keypad matrix.
#[cfg(test)]
fn map_keyboard_key(model: MachineModel, keycode: u32) -> Option<u8> {
    key_id_for_host_key(model, retro_host_key(keycode)?)
}

unsafe extern "C" fn keyboard_event(
    down: bool,
    keycode: u32,
    _character: u32,
    _key_modifiers: u16,
) {
    if let (Some(input), Some(host_key)) = (FRONTEND_INPUT.as_mut(), retro_host_key(keycode)) {
        input.set_keyboard_key(host_key, down);
    }
}

// ============================================================
// libretro API implementation
// ============================================================

/// Set environment callback
#[no_mangle]
pub extern "C" fn retro_set_environment(cb: RetroEnvironmentT) {
    guard((), || unsafe {
        ENV_CB = cb;
        // Set input descriptors
        set_input_descriptors();
        // Set core variables
        set_core_variables();
        let mut supports_no_game = true;
        environment(
            RETRO_ENVIRONMENT_SET_SUPPORT_NO_GAME,
            &mut supports_no_game as *mut bool as *mut c_void,
        );
        let mut keyboard_callback = RetroKeyboardCallback {
            callback: Some(keyboard_event),
        };
        environment(
            RETRO_ENVIRONMENT_SET_KEYBOARD_CALLBACK,
            &mut keyboard_callback as *mut RetroKeyboardCallback as *mut c_void,
        );
    });
}

/// Set video refresh callback
#[no_mangle]
pub extern "C" fn retro_set_video_refresh(cb: RetroVideoRefreshT) {
    guard((), || unsafe {
        VIDEO_CB = cb;
    });
}

/// Set audio sample callback
#[no_mangle]
pub extern "C" fn retro_set_audio_sample(cb: RetroAudioSampleT) {
    guard((), || unsafe {
        AUDIO_CB = cb;
    });
}

/// Set audio sample batch callback
#[no_mangle]
pub extern "C" fn retro_set_audio_sample_batch(cb: RetroAudioSampleBatchT) {
    guard((), || unsafe {
        AUDIO_BATCH_CB = cb;
    });
}

/// Set input poll callback
#[no_mangle]
pub extern "C" fn retro_set_input_poll(cb: RetroInputPollT) {
    guard((), || unsafe {
        INPUT_POLL_CB = cb;
    });
}

/// Set input state callback
#[no_mangle]
pub extern "C" fn retro_set_input_state(cb: RetroInputStateT) {
    guard((), || unsafe {
        INPUT_STATE_CB = cb;
    });
}

/// Return API version
#[no_mangle]
pub extern "C" fn retro_api_version() -> u32 {
    guard(RETRO_API_VERSION, || RETRO_API_VERSION)
}

/// Initialize the core
#[no_mangle]
pub extern "C" fn retro_init() {
    guard((), || unsafe {
        // Get system directory
        SYSTEM_DIR = None;
        SAVE_DIR = None;
        PERSISTENT_STATE_PATH = None;
        FRONTEND_INPUT = None;
        #[cfg(not(target_os = "emscripten"))]
        {
            PRESENTATION = None;
        }
        let mut sys_dir: *const c_char = ptr::null();
        if environment(
            RETRO_ENVIRONMENT_GET_SYSTEM_DIRECTORY,
            &mut sys_dir as *mut *const c_char as *mut c_void,
        ) && !sys_dir.is_null()
        {
            SYSTEM_DIR = Some(CStr::from_ptr(sys_dir).to_string_lossy().into_owned());
        }

        let mut save_dir: *const c_char = ptr::null();
        if environment(
            RETRO_ENVIRONMENT_GET_SAVE_DIRECTORY,
            &mut save_dir as *mut *const c_char as *mut c_void,
        ) && !save_dir.is_null()
        {
            SAVE_DIR = Some(CStr::from_ptr(save_dir).to_string_lossy().into_owned());
        }

        #[cfg(not(target_os = "emscripten"))]
        {
            let mut log_callback = RetroLogCallback { log: None };
            if environment(
                RETRO_ENVIRONMENT_GET_LOG_INTERFACE,
                &mut log_callback as *mut RetroLogCallback as *mut c_void,
            ) {
                LOG_CB = log_callback.log;
            }
        }
        if log::set_logger(&FRONTEND_LOGGER).is_ok() {
            log::set_max_level(log::LevelFilter::Trace);
        }
        log::info!("WQXEmu libretro core initialized");
    });
}

/// Deinitialize the core
#[no_mangle]
pub extern "C" fn retro_deinit() {
    guard((), || unsafe {
        persist_active_emulator();
        EMULATOR = None;
        FRONTEND_INPUT = None;
        #[cfg(not(target_os = "emscripten"))]
        {
            PRESENTATION = None;
        }
        SYSTEM_DIR = None;
        SAVE_DIR = None;
        PERSISTENT_STATE_PATH = None;
        log::info!("WQXEmu libretro core deinitialized");
    });
}

/// Get system information
#[no_mangle]
pub extern "C" fn retro_get_system_info(info: *mut RetroSystemInfo) {
    // The browser frontend still recognizes dumps inside a firmware archive.
    #[cfg(target_os = "emscripten")]
    const VALID_EXTENSIONS: &CStr = c"rom|bin|fls|nor|nand|nand0";
    #[cfg(not(target_os = "emscripten"))]
    const VALID_EXTENSIONS: &CStr = c"bin|bas";
    guard((), || unsafe {
        (*info) = RetroSystemInfo {
            library_name: c"WQXEmu".as_ptr(),
            library_version: concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr().cast(),
            valid_extensions: VALID_EXTENSIONS.as_ptr(),
            need_fullpath: false,
            block_extract: false,
        };
    });
}

/// Get system AV information
#[no_mangle]
pub extern "C" fn retro_get_system_av_info(info: *mut RetroSystemAvInfo) {
    guard((), || unsafe {
        let fps = EMULATOR
            .as_ref()
            .map(|emulator| emulator.frame_rate() as f64)
            .unwrap_or(30.0);
        (*info) = RetroSystemAvInfo {
            #[cfg(not(target_os = "emscripten"))]
            geometry: PRESENTATION
                .as_ref()
                .map_or_else(|| ShellMode::default().geometry(), Presentation::geometry),
            #[cfg(target_os = "emscripten")]
            geometry: RetroGameGeometry::new(LCD_WIDTH, LCD_HEIGHT, (LCD_WIDTH, LCD_HEIGHT)),
            timing: RetroSystemTiming {
                fps,
                sample_rate: 44100.0,
            },
        };
    });
}

/// Number of stereo audio frames that correspond to one video frame.
///
/// The frontend uses the amount of audio submitted per `retro_run` as its
/// clock. Submitting a fixed amount keeps audio and emulation time aligned.
fn audio_frames_per_video_frame(sample_rate: u32, frame_rate: u32) -> usize {
    if frame_rate == 0 {
        return 1;
    }
    (sample_rate / frame_rate).max(1) as usize
}

/// Expand queued mono samples into one fixed-size stereo audio block.
///
/// Silence is represented by zeroes rather than by skipping the callback:
/// the frontend still needs a clock while the emulated speaker is quiet.
/// Surplus samples stay queued for the next video frame instead of being
/// dropped, so a tone longer than one frame is not truncated.
fn stereo_audio_block(pending: &mut VecDeque<i16>, frames: usize) -> Vec<i16> {
    let mut stereo = Vec::with_capacity(frames * 2);
    for _ in 0..frames {
        let sample = pending.pop_front().unwrap_or(0);
        stereo.push(sample);
        stereo.push(sample);
    }
    stereo
}

/// Access the queue of mono samples waiting for later video frames.
fn pending_audio() -> &'static mut VecDeque<i16> {
    unsafe { PENDING_AUDIO.get_or_insert_with(VecDeque::new) }
}

/// Forget audio that belongs to a previous session or reset.
fn clear_pending_audio() {
    unsafe { PENDING_AUDIO = None };
}

/// Set controller port device
#[no_mangle]
pub extern "C" fn retro_set_controller_port_device(_port: u32, _device: u32) {
    // WQXEmu uses the standard RetroPad on port 0; nothing to configure.
    guard((), || {});
}

/// Start the machine selected by the core options.
///
/// Content is optional and never used: firmware comes from the system
/// directory. Native BIN content is installed in a separate device session.
/// `retro_load_game(NULL)` boots the machine without importing content.
#[no_mangle]
pub extern "C" fn retro_load_game(info: *const RetroGameInfo) -> bool {
    guard(false, || unsafe {
        if !request_pixel_format() {
            return false;
        }

        let (model, files) = match resolve_firmware() {
            Ok(firmware) => firmware,
            Err(error) => {
                report_error(&format!("Failed to load firmware: {error}"));
                return false;
            }
        };

        #[cfg(not(target_os = "emscripten"))]
        let content = match info
            .as_ref()
            .map(|info| ApplicationContent::read(info, model))
            .transpose()
        {
            Ok(content) => content,
            Err(error) => {
                report_error(&format!("Failed to read application: {error:#}"));
                return false;
            }
        };
        #[cfg(not(target_os = "emscripten"))]
        if content.is_some() && (model.is_nc2000_family() || model.is_nc3000_family()) {
            report_error("This machine needs an explicit replacement target. Import the BIN in the desktop emulator.");
            return false;
        }

        let firmware_fingerprint = match files.fingerprint() {
            Ok(fingerprint) => fingerprint,
            Err(error) => {
                report_error(&format!(
                    "Failed to identify {} firmware: {error}",
                    model.name()
                ));
                return false;
            }
        };

        let mut emu = match Emulator::new(model, &files) {
            Ok(e) => e,
            Err(e) => {
                report_error(&format!("Failed to start {}: {e}", model.name()));
                return false;
            }
        };

        #[cfg(not(target_os = "emscripten"))]
        let presentation = match Presentation::new(model) {
            Ok(presentation) => presentation,
            Err(error) => {
                report_error(&format!("Failed to draw {}: {error}", model.name()));
                return false;
            }
        };

        emu.reset();
        #[cfg(not(target_os = "emscripten"))]
        let persistent_path: Option<PathBuf> = {
            let path = SAVE_DIR
                .as_deref()
                .map(Path::new)
                .map(|save_dir| match &content {
                    Some(content) => content.state_path(save_dir, model, firmware_fingerprint),
                    None => persistent_state_path(save_dir, model, firmware_fingerprint),
                });
            let mut restored = false;
            if let Some(path) = path.as_deref().filter(|path| path.is_file()) {
                match read_persistent_state_file(path)
                    .and_then(|state| emu.load_persistent_state(&state))
                {
                    Ok(()) => {
                        restored = true;
                        log::info!("Persistent state loaded from {}", path.display());
                    }
                    Err(error) => report_error(&format!(
                        "Ignoring invalid persistent state {}: {error}",
                        path.display()
                    )),
                }
            }
            if let Some(content) = content.filter(|_| !restored) {
                if let Err(error) = emu.install_application(&content.name, &content.payload, None) {
                    report_error(&format!(
                    "Failed to install {}: {error:#}. For replacement options, use the desktop emulator.",
                    content.name
                ));
                    return false;
                }
            }
            path
        };
        #[cfg(target_os = "emscripten")]
        let persistent_path: Option<PathBuf> = None;
        #[cfg(target_os = "emscripten")]
        let _ = firmware_fingerprint;
        let mut frontend_input = FrontendInputState::default();
        frontend_input.release_all(|key_id, down| emu.set_key(key_id, down));
        emu.rearm_standby_wake_if_needed();
        PERSISTENT_STATE_PATH = persistent_path;
        EMULATOR = Some(emu);
        FRONTEND_INPUT = Some(frontend_input);
        #[cfg(not(target_os = "emscripten"))]
        {
            PRESENTATION = Some(presentation);
        }

        log::info!("Started {}", model.name());
        if cfg!(target_os = "emscripten") {
            show_message(
                "WQXEmu: use the on-screen controls to operate the device",
                300,
            );
        } else {
            show_message(
                "Physical keyboard: enable Game Focus (default: Scroll Lock)",
                300,
            );
        }
        true
    })
}

/// Unload a game
#[no_mangle]
pub extern "C" fn retro_unload_game() {
    guard((), || unsafe {
        persist_active_emulator();
        clear_pending_audio();
        EMULATOR = None;
        FRONTEND_INPUT = None;
        #[cfg(not(target_os = "emscripten"))]
        {
            PRESENTATION = None;
        }
        PERSISTENT_STATE_PATH = None;
    });
}

/// Reset active cheat codes.
#[no_mangle]
pub extern "C" fn retro_cheat_reset() {
    // Cheats are not supported by this core.
    guard((), || {});
}

/// Add or update a cheat code.
#[no_mangle]
pub extern "C" fn retro_cheat_set(_index: u32, _enabled: bool, _code: *const c_char) {
    // Cheats are not supported by this core.
    guard((), || {});
}

/// Load content through a libretro subsystem.
#[no_mangle]
pub extern "C" fn retro_load_game_special(
    _game_type: u32,
    _info: *const RetroGameInfo,
    _num_info: usize,
) -> bool {
    guard(false, || unsafe {
        report_error("WQXEmu does not support libretro subsystems; load a firmware set instead");
        false
    })
}

/// Run one frame
#[no_mangle]
pub extern "C" fn retro_run() {
    guard((), || unsafe {
        // Poll input
        if let Some(poll) = INPUT_POLL_CB {
            poll();
        }

        // Process RetroPad input.
        if let Some(input) = FRONTEND_INPUT.as_mut() {
            input.set_retropad(|button| {
                INPUT_STATE_CB
                    .is_some_and(|read| read(0, RETRO_DEVICE_JOYPAD, 0, button as u32) != 0)
            });
        }

        if let (Some(input), Some(emu)) = (FRONTEND_INPUT.as_mut(), EMULATOR.as_mut()) {
            #[cfg(not(target_os = "emscripten"))]
            if let Some(presentation) = PRESENTATION.as_mut() {
                if presentation.poll(INPUT_STATE_CB, input) {
                    emu.reset();
                    input.reset_applied();
                }
            }
            input.sync(emu.model(), |key_id, down| emu.set_key(key_id, down));
        }

        // Run one frame
        if let Some(ref mut emu) = EMULATOR {
            emu.run_frame();

            // Video output
            if let Some(video_cb) = VIDEO_CB {
                let pixels = emu.framebuffer();
                let (frame, width, height) = (pixels.as_slice(), LCD_WIDTH, LCD_HEIGHT);
                #[cfg(not(target_os = "emscripten"))]
                let (frame, width, height) = match (PRESENTATION.as_mut(), FRONTEND_INPUT.as_ref())
                {
                    (Some(presentation), Some(input)) => {
                        presentation.render(frame, input.pressed())
                    }
                    _ => (frame, width, height),
                };
                video_cb(
                    frame.as_ptr().cast(),
                    width as u32,
                    height as u32,
                    width * 4,
                );
            }

            // Audio output: always submit exactly one video frame's worth of
            // stereo audio. The frontend's audio sync then paces `retro_run`
            // at the declared frame rate instead of at the display refresh rate.
            if let Some(audio_batch_cb) = AUDIO_BATCH_CB {
                let frames = audio_frames_per_video_frame(emu.sample_rate(), emu.frame_rate());
                let mut mono = Vec::new();
                emu.drain_audio(&mut mono);
                let pending = pending_audio();
                pending.extend(mono);
                let stereo = stereo_audio_block(pending, frames);
                audio_batch_cb(stereo.as_ptr(), frames);
            }
        }
    });
}

/// Serialize save state
#[no_mangle]
pub extern "C" fn retro_serialize(data: *mut c_void, size: usize) -> bool {
    guard(false, || unsafe {
        if data.is_null() {
            return false;
        }
        let emu = match EMULATOR.as_ref() {
            Some(e) => e,
            None => return false,
        };

        let state = emu.save_state();
        let bytes = match state.serialize() {
            Ok(b) => b,
            Err(e) => {
                log::error!("Failed to serialize: {}", e);
                return false;
            }
        };

        let output = std::slice::from_raw_parts_mut(data as *mut u8, size);
        if !write_serialized_state(emu.model(), &bytes, output) {
            log::error!(
                "Save state too large: {} payload bytes, {} total bytes available",
                bytes.len(),
                size
            );
            return false;
        }
        true
    })
}

/// Deserialize save state
#[no_mangle]
pub extern "C" fn retro_unserialize(data: *const c_void, size: usize) -> bool {
    guard(false, || unsafe {
        if data.is_null() {
            return false;
        }
        let emu = match EMULATOR.as_mut() {
            Some(e) => e,
            None => return false,
        };

        let bytes = std::slice::from_raw_parts(data as *const u8, size);
        let Some(payload) = serialized_state_payload(emu.model(), bytes) else {
            log::error!("Invalid save state envelope");
            return false;
        };
        let state = match wqxemu_core::save::SaveState::deserialize(payload) {
            Ok(s) => s,
            Err(e) => {
                log::error!("Failed to deserialize: {}", e);
                return false;
            }
        };

        if let Err(e) = emu.load_state(&state) {
            log::error!("Failed to load state: {}", e);
            return false;
        }
        if let Some(input) = FRONTEND_INPUT.as_mut() {
            input.release_all(|key_id, down| emu.set_key(key_id, down));
        }
        emu.rearm_standby_wake_if_needed();

        true
    })
}

/// Get save state size
#[no_mangle]
pub extern "C" fn retro_serialize_size() -> usize {
    guard(SERIALIZATION_BUFFER_SIZE, || SERIALIZATION_BUFFER_SIZE)
}

/// Get memory data
#[no_mangle]
pub extern "C" fn retro_get_memory_data(id: u32) -> *mut c_void {
    guard(ptr::null_mut(), || {
        let _ = id;
        ptr::null_mut()
    })
}

/// Get memory size
#[no_mangle]
pub extern "C" fn retro_get_memory_size(id: u32) -> usize {
    guard(0, || {
        let _ = id;
        0
    })
}

/// Reset the core
#[no_mangle]
pub extern "C" fn retro_reset() {
    guard((), || unsafe {
        clear_pending_audio();
        if let Some(ref mut emu) = EMULATOR {
            emu.reset();
        }
        if let Some(ref mut input) = FRONTEND_INPUT {
            input.reset_applied();
        }
    });
}

/// Get region
#[no_mangle]
pub extern "C" fn retro_get_region() -> u32 {
    guard(RETRO_REGION_NTSC, || RETRO_REGION_NTSC)
}

// ============================================================
// Helper functions for setup
// ============================================================

/// Set input descriptors for RetroArch
const fn joypad_descriptor(
    button: RetroPadButton,
    description: &'static CStr,
) -> RetroInputDescriptor {
    RetroInputDescriptor {
        port: 0,
        device: RETRO_DEVICE_JOYPAD,
        index: 0,
        id: button as u32,
        description: description.as_ptr(),
    }
}

#[cfg(not(target_os = "emscripten"))]
const INPUT_DESCRIPTOR_COUNT: usize = 14;
#[cfg(target_os = "emscripten")]
const INPUT_DESCRIPTOR_COUNT: usize = 13;

fn input_descriptors() -> [RetroInputDescriptor; INPUT_DESCRIPTOR_COUNT] {
    [
        joypad_descriptor(RetroPadButton::B, c"Escape / Back"),
        joypad_descriptor(RetroPadButton::Y, c"F4"),
        joypad_descriptor(RetroPadButton::Select, c"F11 / Model Hotkey"),
        joypad_descriptor(RetroPadButton::Start, c"F10 / Model Hotkey"),
        joypad_descriptor(RetroPadButton::Up, c"Up"),
        joypad_descriptor(RetroPadButton::Down, c"Down"),
        joypad_descriptor(RetroPadButton::Left, c"Left"),
        joypad_descriptor(RetroPadButton::Right, c"Right"),
        joypad_descriptor(RetroPadButton::A, c"Enter / Confirm"),
        joypad_descriptor(RetroPadButton::X, c"F1"),
        joypad_descriptor(RetroPadButton::L, c"Page Up"),
        joypad_descriptor(RetroPadButton::R, c"Page Down"),
        #[cfg(not(target_os = "emscripten"))]
        presentation::DEVICE_SHELL_TOGGLE,
        RetroInputDescriptor {
            port: 0,
            device: 0,
            index: 0,
            id: 0,
            description: ptr::null(),
        },
    ]
}

fn set_input_descriptors() {
    let descriptors = input_descriptors();
    unsafe {
        environment(
            RETRO_ENVIRONMENT_SET_INPUT_DESCRIPTORS,
            descriptors.as_ptr() as *mut c_void,
        );
    }
}

/// Set core variables for RetroArch
fn set_core_variables() {
    let variables = [
        RetroVariable {
            key: c"wqxemu_model".as_ptr(),
            value: c"Machine Model (Restart); nc1020|pc1000|cc800|nc2000|nc2600c|nc3000|tc1000|tc1000s|tc808|tc800|tc806|cc100|cc180|cc300|cc360|nc360|pc1000a|pc110|pc120|pc200|pc220|pc260|pc270|pc500|pc530|pc560|pc700|gp150|gp160|pc505|pc506|pc1010|pc1300|pc2300|cc880"
                .as_ptr(),
        },
        #[cfg(not(target_os = "emscripten"))]
        presentation::DEVICE_SHELL_OPTION,
        RetroVariable {
            key: ptr::null(),
            value: ptr::null(),
        },
    ];
    unsafe {
        environment(
            RETRO_ENVIRONMENT_SET_VARIABLES,
            variables.as_ptr() as *mut c_void,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(not(target_os = "emscripten"))]
    fn bin_content_is_installed_restored_and_isolated_from_the_regular_device() {
        let dir = tempfile::tempdir().unwrap();
        let fixture = std::env::var("WQX_ROM_DIR").ok();
        let system_dir = if let Some(path) = &fixture {
            path.clone()
        } else {
            use wqxemu_core::memory::{BANK_SIZE, NOR_SIZE, ROM_SIZE};
            let model_dir = dir.path().join("wqxemu").join("nc1020");
            std::fs::create_dir_all(&model_dir).unwrap();
            std::fs::File::create(model_dir.join("obj_lu.bin"))
                .unwrap()
                .set_len(ROM_SIZE as u64)
                .unwrap();
            let mut nor = vec![0xff; NOR_SIZE];
            nor[0x23000..0x2300a].copy_from_slice(b"WQXFlashSX");
            nor[0x23098..0x2309c].copy_from_slice(&[3, 0x5e, 0, 0xc2]);
            nor[0x2309c..0x230a0].copy_from_slice(&[0xff, 0x5f, 0xff, 3]);
            for bank in nor.as_chunks_mut::<BANK_SIZE>().0 {
                bank.rotate_left(BANK_SIZE / 2);
            }
            std::fs::write(model_dir.join("nc1020.fls"), nor).unwrap();
            dir.path().to_str().unwrap().to_owned()
        };
        let model = MachineModel::Nc1020;
        let save_dir = tempfile::tempdir().unwrap();
        let mut program: [u8; 24] = [
            0xaa, 0xa5, 0x5a, 24, 0, 0, 0x20, 0x4c, 0x10, 0x20, 0x70, 0x03, 0x10, 0x03, 0xff, 0xff,
            0xa9, 0x5a, 0x8d, 0xe0, 0x1f, 0x4c, 0x15, 0x20,
        ];
        let mut info = RetroGameInfo {
            path: c"IMPORT.BIN".as_ptr(),
            data: program.as_ptr().cast(),
            size: program.len(),
            meta: ptr::null(),
        };
        unsafe extern "C" fn environment(command: u32, data: *mut c_void) -> bool {
            if command == RETRO_ENVIRONMENT_SET_MESSAGE {
                let message = &*data.cast::<RetroMessage>();
                eprintln!("{}", CStr::from_ptr(message.msg).to_string_lossy());
            }
            command == RETRO_ENVIRONMENT_SET_PIXEL_FORMAT
        }
        let expected = "IMPORT.BIN".to_owned();
        retro_set_environment(Some(environment));
        // Other tests do not start a libretro session.
        unsafe {
            SYSTEM_DIR = Some(system_dir);
            SAVE_DIR = Some(save_dir.path().to_str().unwrap().to_owned());
            assert!(retro_load_game(&info));
            let path = PERSISTENT_STATE_PATH.clone().unwrap();
            let emu = get_emulator_mut();
            assert!(emu.installed_applications().unwrap().contains(&expected));
            if fixture.is_some() {
                for _ in 0..120 {
                    emu.run_frame();
                }
                for key in [0x0e, 0x1d, 0x1b, 0x1d] {
                    emu.set_key(key, true);
                    for _ in 0..3 {
                        emu.run_frame();
                    }
                    emu.set_key(key, false);
                    for _ in 0..27 {
                        emu.run_frame();
                    }
                }
                assert_eq!(emu.peek(0x1fe0), 0x5a);
            } else {
                emu.run_frame();
            }
            let frames = emu.frame_count();
            retro_unload_game();
            assert!(path.is_file());
            assert!(retro_load_game(&info));
            assert_eq!(get_emulator().frame_count(), frames);
            retro_unload_game();

            program[17] = 0xc3;
            info.data = program.as_ptr().cast();
            assert!(retro_load_game(&info));
            assert_ne!(PERSISTENT_STATE_PATH.as_deref(), Some(path.as_path()));
            assert_eq!(get_emulator().frame_count(), 0);
            retro_unload_game();

            assert!(retro_load_game(ptr::null()));
            assert_ne!(PERSISTENT_STATE_PATH.as_deref(), Some(path.as_path()));
            assert_eq!(get_emulator().model(), model);
            assert!(!get_emulator()
                .installed_applications()
                .unwrap()
                .contains(&expected));
            retro_unload_game();
        }
        retro_deinit();
    }
    #[test]
    fn resolves_the_fixed_firmware_set_for_each_model() {
        let system_dir = tempfile::tempdir().unwrap();
        let canonical = [
            (MachineModel::Nc1020, &["obj_lu.bin", "nc1020.fls"][..]),
            (MachineModel::Pc1000, &["pc1000.rom", "pc1000.nor"][..]),
            (MachineModel::Cc800, &["obj.bin", "cc800.fls"][..]),
            (MachineModel::Cc880, &["obj_lu.bin", "cc880.fls"][..]),
            (
                MachineModel::Nc2000,
                &["nc2000.nor", "nc2000.nand", "nc2000.nand0"][..],
            ),
            (MachineModel::Nc2600c, &["nc2600c.nor", "nc2600c.nand"][..]),
            (MachineModel::Nc3000, &["nc3000.nor", "nc3000.nand"][..]),
        ];
        for (model, names) in canonical {
            let model_dir = system_dir.path().join(FIRMWARE_ROOT).join(model.name());
            std::fs::create_dir_all(&model_dir).unwrap();
            for name in names {
                std::fs::write(model_dir.join(name), b"dump").unwrap();
            }
        }

        for (model, _) in canonical {
            let files = RomFiles::for_model(system_dir.path(), model).unwrap();
            let model_dir = system_dir.path().join(FIRMWARE_ROOT).join(model.name());
            let uses_rom = matches!(
                model,
                MachineModel::Nc1020
                    | MachineModel::Pc1000
                    | MachineModel::Cc800
                    | MachineModel::Cc880
            );
            let uses_nand = model.is_nc2000_family() || matches!(model, MachineModel::Nc3000);
            assert_eq!(files.rom.is_some(), uses_rom, "{}", model.name());
            assert!(files.nor.is_some(), "{}", model.name());
            assert_eq!(files.nand.is_some(), uses_nand, "{}", model.name());
            if model == MachineModel::Nc2000 {
                assert_eq!(files.nand0, Some(model_dir.join("nc2000.nand0")));
            } else {
                assert!(files.nand0.is_none(), "{}", model.name());
            }
        }
    }

    #[test]
    fn rejects_firmware_directories_and_names_with_the_wrong_case() {
        let system_dir = tempfile::tempdir().unwrap();
        let wrong_root = system_dir.path().join("WQXEmu").join("nc1020");
        std::fs::create_dir_all(&wrong_root).unwrap();
        std::fs::write(wrong_root.join("obj_lu.bin"), b"dump").unwrap();
        std::fs::write(wrong_root.join("nc1020.fls"), b"dump").unwrap();
        let error = RomFiles::for_model(system_dir.path(), MachineModel::Nc1020).unwrap_err();
        assert!(
            error.to_string().contains("Firmware directory not found"),
            "{error}"
        );

        // A separate root: Windows would alias the two roots below one parent.
        let system_dir = tempfile::tempdir().unwrap();
        let model_dir = system_dir.path().join(FIRMWARE_ROOT).join("nc1020");
        std::fs::create_dir_all(&model_dir).unwrap();
        std::fs::write(model_dir.join("OBJ_LU.BIN"), b"dump").unwrap();
        std::fs::write(model_dir.join("nc1020.fls"), b"dump").unwrap();
        let error = RomFiles::for_model(system_dir.path(), MachineModel::Nc1020).unwrap_err();
        assert!(error.to_string().contains("obj_lu.bin"), "{error}");
    }

    #[test]
    fn reports_every_missing_file_of_the_fixed_set() {
        let system_dir = tempfile::tempdir().unwrap();
        let model_dir = system_dir.path().join(FIRMWARE_ROOT).join("nc2000");
        std::fs::create_dir_all(&model_dir).unwrap();
        std::fs::write(model_dir.join("nc2000.nor"), b"dump").unwrap();

        let error = RomFiles::for_model(system_dir.path(), MachineModel::Nc2000).unwrap_err();
        let message = error.to_string();
        assert!(message.contains("nc2000.nand"), "{message}");
        assert!(message.contains("nc2000.nand0"), "{message}");
    }

    #[test]
    fn parses_every_machine_model_option_value() {
        for model in [
            MachineModel::Nc1020,
            MachineModel::Pc1000,
            MachineModel::Cc800,
            MachineModel::Nc2000,
            MachineModel::Nc2600c,
            MachineModel::Nc3000,
        ] {
            assert_eq!(MachineModel::from_name(model.name()), Some(model));
        }
        assert_eq!(MachineModel::from_name("NC1020"), None);
        assert_eq!(MachineModel::from_name("Auto"), None);
    }

    #[test]
    fn persistent_state_paths_are_isolated_by_model_and_firmware() {
        let save_dir = Path::new("saves");
        assert_eq!(
            persistent_state_path(save_dir, MachineModel::Nc2000, 0x1234),
            save_dir.join("nc2000").join("0000000000001234.wqxs")
        );
        assert_ne!(
            persistent_state_path(save_dir, MachineModel::Nc2000, 0x1234),
            persistent_state_path(save_dir, MachineModel::Nc3000, 0x1234)
        );
        assert_ne!(
            persistent_state_path(save_dir, MachineModel::Nc2000, 0x1234),
            persistent_state_path(save_dir, MachineModel::Nc2000, 0x5678)
        );
    }

    #[test]
    fn audio_frame_count_follows_each_models_frame_rate() {
        assert_eq!(audio_frames_per_video_frame(44_100, 30), 1_470);
        assert_eq!(audio_frames_per_video_frame(44_100, 64), 689);
        assert_eq!(audio_frames_per_video_frame(44_100, 0), 1);
    }

    #[test]
    fn stereo_audio_block_duplicates_mono_and_pads_silence() {
        let mut pending = VecDeque::from([10, -20]);
        let block = stereo_audio_block(&mut pending, 4);
        assert_eq!(block, vec![10, 10, -20, -20, 0, 0, 0, 0]);
        assert_eq!(block.len() / 2, 4);
        assert!(pending.is_empty());
    }

    #[test]
    fn stereo_audio_block_defers_surplus_samples_to_the_next_frame() {
        let mut pending = VecDeque::from([1, 2, 3, 4]);
        let block = stereo_audio_block(&mut pending, 2);
        assert_eq!(block, vec![1, 1, 2, 2]);
        assert_eq!(pending, VecDeque::from([3, 4]));
        assert_eq!(stereo_audio_block(&mut pending, 2), vec![3, 3, 4, 4]);
    }

    #[test]
    fn unavailable_memory_regions_report_zero_size() {
        for id in [RETRO_MEMORY_SAVE_RAM, RETRO_MEMORY_SYSTEM_RAM, u32::MAX] {
            assert!(retro_get_memory_data(id).is_null());
            assert_eq!(retro_get_memory_size(id), 0);
        }
    }

    #[test]
    fn maps_navigation_to_each_models_matrix() {
        let expectations = [
            (MachineModel::Nc1020, 0x1a),
            (MachineModel::Pc1000, 0x32),
            (MachineModel::Cc800, 0x32),
            (MachineModel::Nc2000, 0x13),
            (MachineModel::Nc2600c, 0x13),
            (MachineModel::Nc3000, 0x13),
        ];

        for (model, expected) in expectations {
            assert_eq!(map_keyboard_key(model, RETROK_UP), Some(expected));
            let mut input = FrontendInputState::default();
            input.set_retropad(|button| button == RetroPadButton::Up);
            input.sync(model, |key, pressed| {
                assert_eq!((key, pressed), (expected, true))
            });
            assert!(input.pressed()[expected as usize]);
        }
    }

    #[test]
    fn uses_standard_libretro_navigation_keycodes() {
        for (keycode, host_key) in [
            (273, HostKey::Up),
            (274, HostKey::Down),
            (275, HostKey::Right),
            (276, HostKey::Left),
            (280, HostKey::PageUp),
            (281, HostKey::PageDown),
        ] {
            assert_eq!(retro_host_key(keycode), Some(host_key));
        }
    }

    #[test]
    fn maps_keyboard_aliases_and_model_specific_power_keys() {
        assert_eq!(
            map_keyboard_key(MachineModel::Nc1020, RETROK_0 + 1),
            Some(0x34)
        );
        assert_eq!(
            map_keyboard_key(MachineModel::Pc1000, RETROK_0 + 1),
            Some(0x1c)
        );
        assert_eq!(
            map_keyboard_key(MachineModel::Nc2000, RETROK_DELETE),
            Some(0x00)
        );
        assert_eq!(
            map_keyboard_key(MachineModel::Nc1020, RETROK_DELETE),
            Some(0x0f)
        );
        assert_eq!(
            map_keyboard_key(MachineModel::Nc2000, RETROK_LEFTBRACKET),
            Some(0x07)
        );
        assert_eq!(
            map_keyboard_key(MachineModel::Nc2000, RETROK_RIGHTBRACKET),
            Some(0x0f)
        );
        assert_eq!(
            map_keyboard_key(MachineModel::Nc2000, RETROK_BACKSLASH),
            Some(0x17)
        );
        assert_eq!(
            map_keyboard_key(MachineModel::Nc2000, RETROK_PERIOD),
            Some(0x2f)
        );
    }

    #[test]
    fn advertises_every_mapped_retropad_button() {
        let descriptors = input_descriptors();
        let expected = [
            (RetroPadButton::B, "Escape / Back"),
            (RetroPadButton::Y, "F4"),
            (RetroPadButton::Select, "F11 / Model Hotkey"),
            (RetroPadButton::Start, "F10 / Model Hotkey"),
            (RetroPadButton::Up, "Up"),
            (RetroPadButton::Down, "Down"),
            (RetroPadButton::Left, "Left"),
            (RetroPadButton::Right, "Right"),
            (RetroPadButton::A, "Enter / Confirm"),
            (RetroPadButton::X, "F1"),
            (RetroPadButton::L, "Page Up"),
            (RetroPadButton::R, "Page Down"),
        ];

        for (descriptor, (button, description)) in descriptors.iter().zip(expected) {
            assert_eq!(descriptor.port, 0);
            assert_eq!(descriptor.device, RETRO_DEVICE_JOYPAD);
            assert_eq!(descriptor.index, 0);
            assert_eq!(descriptor.id, button as u32);
            assert_eq!(
                unsafe { CStr::from_ptr(descriptor.description) }
                    .to_str()
                    .unwrap(),
                description
            );
        }
        assert!(descriptors.last().unwrap().description.is_null());
    }

    #[test]
    fn serialization_envelope_ignores_fixed_buffer_padding() {
        let payload = b"serialized state";
        let mut buffer = vec![0xaa; 128];

        assert!(write_serialized_state(
            MachineModel::Pc1000,
            payload,
            &mut buffer
        ));
        assert_eq!(
            serialized_state_payload(MachineModel::Pc1000, &buffer),
            Some(payload.as_slice())
        );
        assert!(buffer[SERIALIZATION_HEADER_SIZE + payload.len()..]
            .iter()
            .all(|byte| *byte == 0));
    }

    #[test]
    fn serialization_envelope_rejects_invalid_lengths() {
        let mut buffer = [0u8; 16];
        assert!(!write_serialized_state(
            MachineModel::Nc1020,
            &[0u8; 9],
            &mut buffer
        ));
        assert_eq!(
            serialized_state_payload(MachineModel::Nc1020, &buffer),
            None
        );

        buffer[..4].copy_from_slice(SERIALIZATION_MAGIC);
        buffer[4] = SERIALIZATION_FORMAT_VERSION;
        buffer[5] = machine_model_tag(MachineModel::Nc1020);
        buffer[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(
            serialized_state_payload(MachineModel::Nc1020, &buffer),
            None
        );
    }

    #[test]
    fn serialization_envelope_round_trips_an_emulator_state() {
        let emulator =
            Emulator::new(MachineModel::Nc1020, &wqxemu_core::RomFiles::default()).unwrap();
        let bytes = emulator.save_state().serialize().unwrap();
        let mut buffer = vec![0u8; SERIALIZATION_BUFFER_SIZE];

        assert!(write_serialized_state(
            MachineModel::Nc1020,
            &bytes,
            &mut buffer
        ));
        let restored = wqxemu_core::save::SaveState::deserialize(
            serialized_state_payload(MachineModel::Nc1020, &buffer).unwrap(),
        )
        .unwrap();

        assert_eq!(restored.version, emulator.save_state().version);
    }

    #[test]
    fn serialization_envelope_rejects_another_model() {
        let mut buffer = [0u8; 32];
        assert!(write_serialized_state(
            MachineModel::Nc2000,
            b"state",
            &mut buffer
        ));

        assert_eq!(
            serialized_state_payload(MachineModel::Nc3000, &buffer),
            None
        );
    }
}
