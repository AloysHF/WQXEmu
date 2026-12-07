use std::ffi::{c_void, CStr};
use std::ptr;

use wqxemu_core::{FrontendInputState, MachineModel, LCD_HEIGHT, LCD_WIDTH};
use wqxemu_ui::{DeviceSkin, SkinInput, DEFAULT_DEVICE_SCALE, DEFAULT_DEVICE_SIZE};

use super::{
    environment, joypad_descriptor, RetroGameGeometry, RetroInputDescriptor, RetroInputStateT,
    RetroVariable, RETRO_DEVICE_JOYPAD, RETRO_ENVIRONMENT_GET_VARIABLE,
};

const RETRO_ENVIRONMENT_GET_VARIABLE_UPDATE: u32 = 17;
const RETRO_ENVIRONMENT_SET_GEOMETRY: u32 = 37;
const RETRO_DEVICE_ID_JOYPAD_L3: u32 = 14;
const RETRO_DEVICE_POINTER: u32 = 6;
const POINTER_X: u32 = 0;
const POINTER_Y: u32 = 1;
const POINTER_PRESSED: u32 = 2;
const MAX_TOUCH_POINTS: u32 = 16;

pub(super) const DISPLAY_OPTION: RetroVariable = RetroVariable {
    key: c"wqxemu_display".as_ptr(),
    value: c"Display Mode; device|lcd".as_ptr(),
};
pub(super) const DISPLAY_TOGGLE: RetroInputDescriptor =
    joypad_descriptor(RETRO_DEVICE_ID_JOYPAD_L3, c"Toggle Device / LCD");

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum DisplayMode {
    #[default]
    Device,
    Lcd,
}

impl DisplayMode {
    fn size(self) -> (usize, usize) {
        match self {
            Self::Device => DEFAULT_DEVICE_SIZE,
            Self::Lcd => (LCD_WIDTH, LCD_HEIGHT),
        }
    }

    pub(super) fn geometry(self) -> RetroGameGeometry {
        let (width, height) = self.size();
        RetroGameGeometry::new(width, height, DEFAULT_DEVICE_SIZE)
    }

    fn toggled(self) -> Self {
        match self {
            Self::Device => Self::Lcd,
            Self::Lcd => Self::Device,
        }
    }
}

unsafe fn selected_mode() -> DisplayMode {
    let mut variable = RetroVariable {
        value: ptr::null(),
        ..DISPLAY_OPTION
    };
    if environment(
        RETRO_ENVIRONMENT_GET_VARIABLE,
        (&mut variable as *mut RetroVariable).cast(),
    ) && !variable.value.is_null()
        && CStr::from_ptr(variable.value) == c"lcd"
    {
        DisplayMode::Lcd
    } else {
        DisplayMode::Device
    }
}

pub(super) struct Presentation {
    skin: DeviceSkin,
    frame: Vec<u32>,
    mode: DisplayMode,
    configured_mode: DisplayMode,
    toggle_down: bool,
    reset_down: bool,
    wait_for_release: bool,
}

impl Presentation {
    pub(super) unsafe fn new(model: MachineModel) -> anyhow::Result<Self> {
        let mode = selected_mode();
        Ok(Self::with_skin(
            DeviceSkin::code(model, DEFAULT_DEVICE_SCALE)?,
            mode,
        ))
    }

    fn with_skin(skin: DeviceSkin, mode: DisplayMode) -> Self {
        Self {
            skin,
            frame: Vec::new(),
            mode,
            configured_mode: mode,
            toggle_down: false,
            reset_down: false,
            wait_for_release: false,
        }
    }

    pub(super) fn geometry(&self) -> RetroGameGeometry {
        self.mode.geometry()
    }

    pub(super) unsafe fn poll(
        &mut self,
        get_state: RetroInputStateT,
        input: &mut FrontendInputState,
    ) -> bool {
        let toggle_down = get_state
            .is_some_and(|read| read(0, RETRO_DEVICE_JOYPAD, 0, RETRO_DEVICE_ID_JOYPAD_L3) != 0);
        let mut next_mode = self.mode;
        if toggle_down && !self.toggle_down {
            next_mode = self.mode.toggled();
        }
        self.toggle_down = toggle_down;

        let mut updated = false;
        if environment(
            RETRO_ENVIRONMENT_GET_VARIABLE_UPDATE,
            (&mut updated as *mut bool).cast(),
        ) && updated
        {
            let configured = selected_mode();
            if configured != self.configured_mode {
                self.configured_mode = configured;
                next_mode = configured;
            }
        }

        if next_mode != self.mode {
            let mut geometry = next_mode.geometry();
            if environment(
                RETRO_ENVIRONMENT_SET_GEOMETRY,
                (&mut geometry as *mut RetroGameGeometry).cast::<c_void>(),
            ) {
                self.mode = next_mode;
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
        if self.mode == DisplayMode::Device && !self.wait_for_release {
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
        let (width, height) = self.mode.size();
        match self.mode {
            DisplayMode::Device => self.skin.render_into(lcd, pressed, &mut self.frame),
            DisplayMode::Lcd => {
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
        let mut presentation = Presentation::with_skin(skin, DisplayMode::Device);
        let mut input = FrontendInputState::default();

        // The NC1020's physical F10/F11 buttons are outside its grid.
        let f10 = (-26400, 10300);
        let f11 = (-20400, 10300);
        input.set_keyboard_key(HostKey::Function(10), true);
        assert!(!presentation.update_pointer(&mut input, read_touch(&[f10, f11])));
        input.sync(model, |_, _| {});
        assert!(input.pressed()[key_ids::F10 as usize]);
        assert!(input.pressed()[key_ids::F11 as usize]);

        presentation.mode = DisplayMode::Lcd;
        presentation.wait_for_release = true;
        presentation.update_pointer(&mut input, read_touch(&[f11]));
        input.sync(model, |key, down| {
            assert_eq!((key, down), (key_ids::F11, false));
        });
        assert!(input.pressed()[key_ids::F10 as usize]);
        assert!(!input.pressed()[key_ids::F11 as usize]);

        presentation.mode = DisplayMode::Device;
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
    fn device_and_lcd_frames_match_the_reported_geometry() {
        let skin = DeviceSkin::code(MachineModel::Nc1020, DEFAULT_DEVICE_SCALE).unwrap();
        let mut presentation = Presentation::with_skin(skin, DisplayMode::Device);
        let lcd = [0x00FF_FFFF; LCD_WIDTH * LCD_HEIGHT];
        for mode in [DisplayMode::Device, DisplayMode::Lcd] {
            presentation.mode = mode;
            let geometry = presentation.geometry();
            let (pixels, width, height) = presentation.render(&lcd, &[false; 64]);
            assert_eq!(
                (width, height),
                (geometry.base_width as usize, geometry.base_height as usize)
            );
            assert_eq!(pixels.len(), width * height);
            assert!(geometry.max_width as usize >= width && geometry.max_height as usize >= height);
            if mode == DisplayMode::Lcd {
                assert_eq!(pixels, &lcd);
                assert_eq!(presentation.frame.len(), lcd.len());
            }
        }
    }
}
