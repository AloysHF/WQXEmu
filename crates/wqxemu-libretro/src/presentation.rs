use std::ffi::{c_void, CStr};
use std::ptr;

use wqxemu_core::{FrontendInputState, MachineModel, RetroPadButton, LCD_HEIGHT, LCD_WIDTH};
use wqxemu_ui::{DeviceSkin, SkinInput, DEFAULT_DEVICE_SCALE, DEFAULT_DEVICE_SIZE};

use super::{
    environment, joypad_descriptor, RetroGameGeometry, RetroInputDescriptor, RetroInputStateT,
    RetroVariable, RETRO_DEVICE_JOYPAD, RETRO_ENVIRONMENT_GET_VARIABLE,
};

const RETRO_ENVIRONMENT_GET_VARIABLE_UPDATE: u32 = 17;
const RETRO_ENVIRONMENT_SET_GEOMETRY: u32 = 37;
const RETRO_DEVICE_POINTER: u32 = 6;
const POINTER_X: u32 = 0;
const POINTER_Y: u32 = 1;
const POINTER_PRESSED: u32 = 2;
const MAX_TOUCH_POINTS: u32 = 16;

pub(super) const DEVICE_SHELL_OPTION: RetroVariable = RetroVariable {
    key: c"wqxemu_device_shell".as_ptr(),
    value: c"Device Shell (Full Keyboard); enabled|disabled".as_ptr(),
};
pub(super) const DEVICE_SHELL_TOGGLE: RetroInputDescriptor =
    joypad_descriptor(RetroPadButton::L3, c"Toggle Device Shell / LCD");

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum ShellMode {
    #[default]
    Full,
    LcdOnly,
}

impl ShellMode {
    fn size(self) -> (usize, usize) {
        match self {
            Self::Full => DEFAULT_DEVICE_SIZE,
            Self::LcdOnly => (LCD_WIDTH, LCD_HEIGHT),
        }
    }

    pub(super) fn geometry(self) -> RetroGameGeometry {
        let (width, height) = self.size();
        RetroGameGeometry::new(width, height, DEFAULT_DEVICE_SIZE)
    }

    fn toggled(self) -> Self {
        match self {
            Self::Full => Self::LcdOnly,
            Self::LcdOnly => Self::Full,
        }
    }
}

fn shell_mode_for(value: Option<&CStr>) -> ShellMode {
    match value {
        Some(value) if value == c"disabled" => ShellMode::LcdOnly,
        _ => ShellMode::Full,
    }
}

unsafe fn selected_shell_mode() -> ShellMode {
    let mut variable = RetroVariable {
        value: ptr::null(),
        ..DEVICE_SHELL_OPTION
    };
    let value = if environment(
        RETRO_ENVIRONMENT_GET_VARIABLE,
        (&mut variable as *mut RetroVariable).cast(),
    ) && !variable.value.is_null()
    {
        Some(CStr::from_ptr(variable.value))
    } else {
        None
    };
    shell_mode_for(value)
}

pub(super) struct Presentation {
    skin: DeviceSkin,
    frame: Vec<u32>,
    shell_mode: ShellMode,
    configured_shell_mode: ShellMode,
    toggle_down: bool,
    reset_down: bool,
    wait_for_release: bool,
}

impl Presentation {
    pub(super) unsafe fn new(model: MachineModel) -> anyhow::Result<Self> {
        let shell_mode = selected_shell_mode();
        Ok(Self::with_skin(
            DeviceSkin::code(model, DEFAULT_DEVICE_SCALE)?,
            shell_mode,
        ))
    }

    fn with_skin(skin: DeviceSkin, shell_mode: ShellMode) -> Self {
        Self {
            skin,
            frame: Vec::new(),
            shell_mode,
            configured_shell_mode: shell_mode,
            toggle_down: false,
            reset_down: false,
            wait_for_release: false,
        }
    }

    pub(super) fn geometry(&self) -> RetroGameGeometry {
        self.shell_mode.geometry()
    }

    pub(super) unsafe fn poll(
        &mut self,
        get_state: RetroInputStateT,
        input: &mut FrontendInputState,
    ) -> bool {
        let toggle_down = get_state
            .is_some_and(|read| read(0, RETRO_DEVICE_JOYPAD, 0, RetroPadButton::L3 as u32) != 0);
        let mut next_mode = self.shell_mode;
        if toggle_down && !self.toggle_down {
            next_mode = self.shell_mode.toggled();
        }
        self.toggle_down = toggle_down;

        let mut updated = false;
        if environment(
            RETRO_ENVIRONMENT_GET_VARIABLE_UPDATE,
            (&mut updated as *mut bool).cast(),
        ) && updated
        {
            let configured = selected_shell_mode();
            if configured != self.configured_shell_mode {
                self.configured_shell_mode = configured;
                next_mode = configured;
            }
        }

        if next_mode != self.shell_mode {
            let mut geometry = next_mode.geometry();
            if environment(
                RETRO_ENVIRONMENT_SET_GEOMETRY,
                (&mut geometry as *mut RetroGameGeometry).cast::<c_void>(),
            ) {
                self.shell_mode = next_mode;
                self.wait_for_release = true;
            }
        }

        self.update_pointer(input, |index, id| {
            get_state.map_or(0, |read| read(0, RETRO_DEVICE_POINTER, index, id))
        })
    }

    fn update_pointer(
        &mut self,
        input: &mut FrontendInputState,
        read: impl Fn(u32, u32) -> i16,
    ) -> bool {
        if self.wait_for_release && read(0, POINTER_PRESSED) == 0 {
            self.wait_for_release = false;
        }

        let mut reset = false;
        if self.shell_mode == ShellMode::Full && !self.wait_for_release {
            let keys = (0..MAX_TOUCH_POINTS)
                .take_while(|&index| read(index, POINTER_PRESSED) != 0)
                .filter_map(|index| {
                    let x = read(index, POINTER_X);
                    let y = read(index, POINTER_Y);
                    let x = pointer_pixel(x, self.skin.width())?;
                    let y = pointer_pixel(y, self.skin.height())?;
                    match self.skin.hit_test(x, y)? {
                        SkinInput::Key(key) => Some(key),
                        SkinInput::Reset => {
                            reset = true;
                            None
                        }
                    }
                });
            input.set_pointer_keys(keys);
        } else {
            input.set_pointer_keys([]);
        }

        let reset_pressed = reset && !self.reset_down;
        self.reset_down = reset;
        reset_pressed
    }

    pub(super) fn render(&mut self, lcd: &[u32], pressed: &[bool; 64]) -> (&[u32], usize, usize) {
        let (width, height) = self.shell_mode.size();
        match self.shell_mode {
            ShellMode::Full => self.skin.render_into(lcd, pressed, &mut self.frame),
            ShellMode::LcdOnly => {
                // RetroArch can reuse the last frame after the video callback returns.
                self.frame.clear();
                self.frame.extend_from_slice(lcd);
            }
        }
        (&self.frame, width, height)
    }
}

fn pointer_pixel(coordinate: i16, size: usize) -> Option<usize> {
    let coordinate = i32::from(coordinate) + i32::from(i16::MAX);
    let range = 2 * i16::MAX as usize;
    (coordinate >= 0).then(|| coordinate as usize * (size - 1) / range)
}

#[cfg(test)]
mod tests {
    use super::*;
    use wqxemu_core::{key_ids, HostKey};

    fn read_touch(points: &[(i16, i16)]) -> impl Fn(u32, u32) -> i16 + '_ {
        move |index, id| {
            points.get(index as usize).map_or(0, |&(x, y)| match id {
                POINTER_X => x,
                POINTER_Y => y,
                POINTER_PRESSED => 1,
                _ => 0,
            })
        }
    }

    #[test]
    fn pointer_coordinates_use_the_whole_frame_and_reject_the_offscreen_sentinel() {
        assert_eq!(pointer_pixel(-32767, 450), Some(0));
        assert_eq!(pointer_pixel(32767, 450), Some(449));
        assert_eq!(pointer_pixel(i16::MIN, 450), None);
        assert_eq!(pointer_pixel(0, 600), Some(299));
    }

    #[test]
    fn pointer_keys_merge_with_other_inputs_and_release_across_mode_changes() {
        let model = MachineModel::Nc1020;
        let skin = DeviceSkin::code(model, DEFAULT_DEVICE_SCALE).unwrap();
        let mut presentation = Presentation::with_skin(skin, ShellMode::Full);
        let mut input = FrontendInputState::default();

        // The NC1020's physical F10/F11 buttons are outside its grid.
        let f10 = (-26400, 10300);
        let f11 = (-20400, 10300);
        input.set_keyboard_key(HostKey::Function(10), true);
        assert!(!presentation.update_pointer(&mut input, read_touch(&[f10, f11])));
        input.sync(model, |_, _| {});
        assert!(input.pressed()[key_ids::F10 as usize]);
        assert!(input.pressed()[key_ids::F11 as usize]);

        presentation.shell_mode = ShellMode::LcdOnly;
        presentation.wait_for_release = true;
        presentation.update_pointer(&mut input, read_touch(&[f11]));
        input.sync(model, |key, down| {
            assert_eq!((key, down), (key_ids::F11, false));
        });
        assert!(input.pressed()[key_ids::F10 as usize]);
        assert!(!input.pressed()[key_ids::F11 as usize]);

        presentation.shell_mode = ShellMode::Full;
        presentation.update_pointer(&mut input, read_touch(&[f11]));
        input.sync(model, |_, _| panic!("A held touch must not cross modes"));
        presentation.update_pointer(&mut input, read_touch(&[]));
        presentation.update_pointer(&mut input, read_touch(&[f11]));
        input.sync(model, |key, down| {
            assert_eq!((key, down), (key_ids::F11, true))
        });
        assert!(input.pressed()[key_ids::F11 as usize]);
    }

    #[test]
    fn device_shell_option_defaults_to_full_and_only_accepts_disabled_as_lcd_only() {
        assert_eq!(shell_mode_for(None), ShellMode::Full);
        assert_eq!(shell_mode_for(Some(c"enabled")), ShellMode::Full);
        assert_eq!(shell_mode_for(Some(c"disabled")), ShellMode::LcdOnly);
        assert_eq!(shell_mode_for(Some(c"other")), ShellMode::Full);
    }

    #[test]
    fn device_and_lcd_frames_match_the_reported_geometry() {
        let skin = DeviceSkin::code(MachineModel::Nc1020, DEFAULT_DEVICE_SCALE).unwrap();
        let mut presentation = Presentation::with_skin(skin, ShellMode::Full);
        let lcd = [0x00FF_FFFF; LCD_WIDTH * LCD_HEIGHT];
        for mode in [ShellMode::Full, ShellMode::LcdOnly] {
            presentation.shell_mode = mode;
            let geometry = presentation.geometry();
            let (pixels, width, height) = presentation.render(&lcd, &[false; 64]);
            assert_eq!(
                (width, height),
                (geometry.base_width as usize, geometry.base_height as usize)
            );
            assert_eq!(pixels.len(), width * height);
            assert!(geometry.max_width as usize >= width && geometry.max_height as usize >= height);
            if mode == ShellMode::LcdOnly {
                assert_eq!(pixels, &lcd);
                assert_eq!(presentation.frame.len(), lcd.len());
            }
        }
    }
}
