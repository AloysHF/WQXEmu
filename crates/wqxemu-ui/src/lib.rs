//! Device display and virtual keypad shared by emulator frontends.

use anyhow::{Context, Result};
use wqxemu_core::{
    key_id_for, key_ids, layout_for, KeyDef, Machine, MachineModel, LCD_HEIGHT, LCD_WIDTH,
};

mod code_skin;

const SOURCE_WIDTH: usize = 1086;
const SOURCE_HEIGHT: usize = 1448;
const HEIGHT_PER_SCALE: usize = 150;

pub const DEFAULT_DEVICE_SCALE: u32 = 4;
pub const DEFAULT_DEVICE_SIZE: (usize, usize) = (
    SOURCE_WIDTH * DEFAULT_DEVICE_SCALE as usize * HEIGHT_PER_SCALE / SOURCE_HEIGHT,
    DEFAULT_DEVICE_SCALE as usize * HEIGHT_PER_SCALE,
);

/// Height of the standardised shell-comparison canvas in pixels.
pub const STANDARD_CANVAS_HEIGHT: u32 = 1200;

/// Every model drawn by the code skin, in `res/` reference order.
pub const MODELS: [MachineModel; 35] = [
    MachineModel::Nc1020,
    MachineModel::Nc2000,
    MachineModel::Nc2600c,
    MachineModel::Nc3000,
    MachineModel::Pc1000,
    MachineModel::Cc800,
    MachineModel::Cc880,
    MachineModel::Tc1000,
    MachineModel::Tc1000s,
    MachineModel::Tc808,
    MachineModel::Tc800,
    MachineModel::Tc806,
    MachineModel::Cc100,
    MachineModel::Cc180,
    MachineModel::Cc300,
    MachineModel::Cc360,
    MachineModel::Nc360,
    MachineModel::Pc1000a,
    MachineModel::Pc110,
    MachineModel::Pc120,
    MachineModel::Pc200,
    MachineModel::Pc220,
    MachineModel::Pc260,
    MachineModel::Pc270,
    MachineModel::Pc500,
    MachineModel::Pc530,
    MachineModel::Pc560,
    MachineModel::Pc700,
    MachineModel::Gp150,
    MachineModel::Gp160,
    MachineModel::Pc505,
    MachineModel::Pc506,
    MachineModel::Pc1010,
    MachineModel::Pc1300,
    MachineModel::Pc2300,
];

#[derive(Clone, Copy, Debug)]
struct Rect {
    x: usize,
    y: usize,
    width: usize,
    height: usize,
}

impl Rect {
    fn centered(x: usize, y: usize, width: usize, height: usize) -> Self {
        Self {
            x: x.saturating_sub(width / 2),
            y: y.saturating_sub(height / 2),
            width,
            height,
        }
    }

    fn contains(self, x: usize, y: usize) -> bool {
        x >= self.x && x < self.x + self.width && y >= self.y && y < self.y + self.height
    }
}

#[derive(Clone, Copy)]
struct SkinSpec {
    screen: Rect,
    lcd_background: u32,
    lcd_foreground: u32,
}

/// An input action exposed by a clickable part of the device skin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkinInput {
    Key(u8),
    Reset,
}

/// A model-specific device image with LCD and clickable key geometry.
pub struct DeviceSkin {
    model: MachineModel,
    width: usize,
    height: usize,
    pixels: Vec<u32>,
    spec: SkinSpec,
    /// Device silhouette in the 1086x1448 source space, shared with the shell
    /// comparison canvas.
    device: Rect,
    /// Notice LCD frame ("该机型尚未支持") for preview models, occupying the
    /// same screen slot as a live LCD frame. `None` for firmware models.
    notice: Option<Vec<u32>>,
}

impl DeviceSkin {
    /// Draw the model's device skin with the built-in raster renderer.
    pub fn code(model: MachineModel, display_scale: u32) -> Result<Self> {
        Self::load(model, display_scale, |width, height, spec| {
            Ok(code_skin::render(
                model,
                width,
                height,
                spec.screen,
                layout_for(model),
            ))
        })
    }

    fn load(
        model: MachineModel,
        display_scale: u32,
        render: impl FnOnce(usize, usize, SkinSpec) -> Result<Vec<u32>>,
    ) -> Result<Self> {
        anyhow::ensure!(
            display_scale > 0,
            "device skin scale must be greater than zero"
        );
        let display_scale = display_scale as usize;
        let height = display_scale
            .checked_mul(HEIGHT_PER_SCALE)
            .context("device skin height overflow")?;
        let width = SOURCE_WIDTH
            .checked_mul(height)
            .context("device skin width overflow")?
            / SOURCE_HEIGHT;
        let spec = spec_for(model);
        let device = code_skin::device_rect(model);
        let pixels = render(width, height, spec)?;
        // Preview models show a "该机型尚未支持" notice on the LCD. Keep that
        // notice as a separate overlay occupying the same screen slot as a live
        // LCD frame, so it can be toggled off to reveal the unpowered glass.
        let notice = if model.is_preview() {
            Some(
                wqxemu_core::machines::preview::PreviewMachine::new(model)?
                    .lcd()
                    .framebuffer_xrgb8888(),
            )
        } else {
            None
        };

        Ok(Self {
            model,
            width,
            height,
            pixels,
            spec,
            device,
            notice,
        })
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    /// Device silhouette `(x, y, width, height)` in this bitmap's pixels.
    pub fn device_rect(&self) -> (usize, usize, usize, usize) {
        let x0 = self.scale_x(self.device.x);
        let y0 = self.scale_y(self.device.y);
        let x1 = self
            .scale_x(self.device.x + self.device.width)
            .min(self.width);
        let y1 = self
            .scale_y(self.device.y + self.device.height)
            .min(self.height);
        (x0, y0, x1 - x0, y1 - y0)
    }

    /// Render the skin at the smallest scale whose device box is at least
    /// `height` pixels high, with one extra scale step of headroom so the
    /// standardised export downsamples instead of upsampling.
    pub fn standard(model: MachineModel, height: u32) -> Result<Self> {
        anyhow::ensure!(
            height > 0,
            "standard canvas height must be greater than zero"
        );
        let device = code_skin::device_rect(model);
        let pixels_needed = (height as usize)
            .checked_mul(SOURCE_HEIGHT)
            .context("standard canvas height overflow")?;
        let scale = pixels_needed
            .div_ceil(device.height * HEIGHT_PER_SCALE)
            .checked_add(1)
            .context("standard canvas scale overflow")?;
        Self::code(
            model,
            u32::try_from(scale).context("standard canvas scale overflow")?,
        )
    }

    /// Save the device silhouette as a standardised comparison canvas
    /// `height` pixels high. The device box fills the frame edge to edge, with
    /// the `#F0F0F0` window background only at the rounded corners, resampled
    /// with Lanczos.
    pub fn save_standard_png(&self, path: &str, height: u32) -> Result<()> {
        anyhow::ensure!(
            height > 0,
            "standard canvas height must be greater than zero"
        );
        let (x, y, width, box_height) = self.device_rect();
        anyhow::ensure!(
            width > 0 && box_height > 0,
            "{} device box is empty",
            self.model.name()
        );
        let img = image::ImageBuffer::from_fn(width as u32, box_height as u32, |px, py| {
            let pixel = self.pixels[(y + py as usize) * self.width + x + px as usize];
            image::Rgb([(pixel >> 16) as u8, (pixel >> 8) as u8, pixel as u8])
        });
        let out_width = ((height as f64 * width as f64 / box_height as f64).round() as u32).max(1);
        let resized = image::imageops::resize(
            &img,
            out_width,
            height,
            image::imageops::FilterType::Lanczos3,
        );
        resized.save(path)?;
        Ok(())
    }

    /// Draw the skin, the live LCD framebuffer, and pressed-key feedback.
    /// Used by whole-device rendering on firmware models.
    pub fn render_into(&self, lcd: &[u32], pressed: &[bool; 64], output: &mut Vec<u32>) {
        self.composite(Some(lcd), false, pressed, output);
    }

    /// Render the shell with the "该机型尚未支持" notice on preview models.
    /// Used by the default whole-device view for preview models.
    pub fn render_preview(&self, pressed: &[bool; 64], output: &mut Vec<u32>) {
        self.composite(None, true, pressed, output);
    }

    /// Render the shell with a blank glass: neither a live LCD nor the preview
    /// notice is drawn. Used by `--shell-only` on every model.
    pub fn render_shell(&self, pressed: &[bool; 64], output: &mut Vec<u32>) {
        self.composite(None, false, pressed, output);
    }

    /// Composite directly onto a surface, drawing the live LCD frame and
    /// pressed-key feedback.
    pub fn render_to_surface(&self, lcd: &[u32], pressed: &[bool; 64], output: &mut Vec<u32>) {
        self.composite(Some(lcd), false, pressed, output);
    }

    /// Composite the blank shell directly onto a surface, without any screen
    /// content.
    pub fn render_shell_to_surface(&self, pressed: &[bool; 64], output: &mut Vec<u32>) {
        self.composite(None, false, pressed, output);
    }

    /// A live LCD frame and the preview notice occupy the same screen slot:
    /// the LCD frame wins when present, otherwise the notice is drawn if
    /// requested, otherwise the unpowered glass remains visible.
    fn composite(
        &self,
        lcd: Option<&[u32]>,
        notice: bool,
        pressed: &[bool; 64],
        output: &mut Vec<u32>,
    ) {
        output.clear();
        output.extend_from_slice(&self.pixels);
        if let Some(lcd) = lcd {
            self.render_lcd(output, lcd);
        } else if notice {
            if let Some(notice) = &self.notice {
                self.render_lcd(output, notice);
            }
        }
        self.render_pressed_keys(output, pressed);
    }

    fn render_pressed_keys(&self, output: &mut [u32], pressed: &[bool; 64]) {
        for def in layout_for(self.model) {
            let key_id = key_id_for(self.model, def.row, def.col);
            if pressed[key_id as usize] {
                if let Some(region) = key_region(self.model, def) {
                    self.darken(output, region);
                }
            }
        }
        if self.model == MachineModel::Nc1020 {
            if pressed[key_ids::F10 as usize] {
                self.darken(output, Rect::centered(105, 950, 82, 52));
            }
            if pressed[key_ids::F11 as usize] {
                self.darken(output, Rect::centered(203, 950, 82, 52));
            }
        }
    }

    /// Translate a window-buffer coordinate into a device input action.
    pub fn hit_test(&self, x: usize, y: usize) -> Option<SkinInput> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let source_x = x * SOURCE_WIDTH / self.width;
        let source_y = y * SOURCE_HEIGHT / self.height;

        if self.model == MachineModel::Nc1020 {
            if Rect::centered(295, 970, 48, 48).contains(source_x, source_y) {
                return Some(SkinInput::Reset);
            }
            if Rect::centered(105, 950, 82, 52).contains(source_x, source_y) {
                return Some(SkinInput::Key(key_ids::F10));
            }
            if Rect::centered(203, 950, 82, 52).contains(source_x, source_y) {
                return Some(SkinInput::Key(key_ids::F11));
            }
        }

        let layout = layout_for(self.model);
        let hit = layout.iter().find(|def| {
            key_region(self.model, def).is_some_and(|region| region.contains(source_x, source_y))
        });
        if let Some(def) = hit {
            return Some(SkinInput::Key(key_id_for(self.model, def.row, def.col)));
        }

        None
    }

    /// Save the skin bitmap, without the live LCD overlay, as a PNG file.
    pub fn save_png(&self, path: &str) -> Result<()> {
        let img = image::ImageBuffer::from_fn(self.width as u32, self.height as u32, |x, y| {
            let pixel = self.pixels[y as usize * self.width + x as usize];
            image::Rgb([(pixel >> 16) as u8, (pixel >> 8) as u8, pixel as u8])
        });
        img.save(path)?;
        Ok(())
    }

    fn render_lcd(&self, output: &mut [u32], lcd: &[u32]) {
        debug_assert_eq!(lcd.len(), LCD_WIDTH * LCD_HEIGHT);
        let screen = self.spec.screen;
        let x0 = self.scale_x(screen.x);
        let y0 = self.scale_y(screen.y);
        let x1 = self.scale_x(screen.x + screen.width);
        let y1 = self.scale_y(screen.y + screen.height);

        for y in y0..y1 {
            let source_y = (y - y0) * LCD_HEIGHT / (y1 - y0);
            for x in x0..x1 {
                let source_x = (x - x0) * LCD_WIDTH / (x1 - x0);
                let lcd_pixel = lcd[source_y * LCD_WIDTH + source_x] & 0x00FF_FFFF;
                output[y * self.width + x] = if self.model == MachineModel::Tc800 {
                    // TC800 renders its 16-gray LCD directly.
                    lcd_pixel
                } else if self.model == MachineModel::Gp160 && lcd_pixel == 0x0080_8080 {
                    code_skin::mix(self.spec.lcd_foreground, self.spec.lcd_background, 1, 1)
                } else if lcd_pixel == 0x00FF_FFFF {
                    self.spec.lcd_background
                } else {
                    self.spec.lcd_foreground
                };
            }
        }
    }

    fn darken(&self, output: &mut [u32], region: Rect) {
        let x0 = self.scale_x(region.x);
        let y0 = self.scale_y(region.y);
        let x1 = self.scale_x(region.x + region.width).min(self.width);
        let y1 = self.scale_y(region.y + region.height).min(self.height);
        for y in y0..y1 {
            for x in x0..x1 {
                let pixel = output[y * self.width + x];
                let r = ((pixel >> 16) & 0xFF) * 3 / 4;
                let g = ((pixel >> 8) & 0xFF) * 3 / 4;
                let b = (pixel & 0xFF) * 3 / 4;
                output[y * self.width + x] = (r << 16) | (g << 8) | b;
            }
        }
    }

    fn scale_x(&self, x: usize) -> usize {
        x * self.width / SOURCE_WIDTH
    }

    fn scale_y(&self, y: usize) -> usize {
        y * self.height / SOURCE_HEIGHT
    }
}

fn spec_for(model: MachineModel) -> SkinSpec {
    match model {
        MachineModel::Pc1000 => SkinSpec {
            screen: Rect {
                x: 128,
                y: 105,
                width: 648,
                height: 317,
            },
            lcd_background: 0x0099_AD9C,
            lcd_foreground: 0x0015_2118,
        },
        MachineModel::Cc800 => SkinSpec {
            screen: Rect {
                x: 106,
                y: 97,
                width: 673,
                height: 296,
            },
            lcd_background: 0x006A_985F,
            lcd_foreground: 0x000B_3B4C,
        },
        MachineModel::Cc880 => SkinSpec {
            screen: Rect {
                x: 131,
                y: 224,
                width: 822,
                height: 306,
            },
            lcd_background: 0x0081_907F,
            lcd_foreground: 0x0011_150F,
        },
        MachineModel::Nc1020 => SkinSpec {
            screen: Rect {
                x: 97,
                y: 112,
                width: 726,
                height: 340,
            },
            lcd_background: 0x0090_A872,
            lcd_foreground: 0x0010_220B,
        },
        MachineModel::Nc2000 => SkinSpec {
            screen: Rect {
                x: 108,
                y: 90,
                width: 858,
                height: 374,
            },
            lcd_background: 0x00A7_BA76,
            lcd_foreground: 0x0009_1604,
        },
        MachineModel::Nc2600c => SkinSpec {
            screen: Rect {
                x: 94,
                y: 100,
                width: 852,
                height: 402,
            },
            lcd_background: 0x00AB_B7A4,
            lcd_foreground: 0x0016_1F16,
        },
        MachineModel::Nc3000 => SkinSpec {
            screen: Rect {
                x: 137,
                y: 135,
                width: 708,
                height: 334,
            },
            lcd_background: 0x008D_AE78,
            lcd_foreground: 0x0013_2715,
        },
        // TC skins keep the printed F-key label margin to the right of the
        // active LCD; the skin paints that margin in the LCD background color.
        MachineModel::Tc1000 => SkinSpec {
            screen: Rect {
                x: 146,
                y: 99,
                width: 716,
                height: 370,
            },
            lcd_background: 0x0066_7361,
            lcd_foreground: 0x001A_2219,
        },
        MachineModel::Tc1000s => SkinSpec {
            screen: Rect {
                x: 142,
                y: 95,
                width: 712,
                height: 374,
            },
            lcd_background: 0x0069_7563,
            lcd_foreground: 0x001A_2219,
        },
        MachineModel::Tc808 => SkinSpec {
            screen: Rect {
                x: 144,
                y: 92,
                width: 752,
                height: 358,
            },
            lcd_background: 0x0068_7463,
            lcd_foreground: 0x0018_2015,
        },
        MachineModel::Tc800 => SkinSpec {
            screen: Rect {
                x: 133,
                y: 108,
                width: 828,
                height: 416,
            },
            lcd_background: 0x006B_7665,
            lcd_foreground: 0x001A_2219,
        },
        MachineModel::Tc806 => SkinSpec {
            screen: Rect {
                x: 169,
                y: 126,
                width: 746,
                height: 474,
            },
            lcd_background: 0x006A_7464,
            lcd_foreground: 0x001A_2219,
        },
        MachineModel::Cc100 => SkinSpec {
            screen: Rect {
                x: 61,
                y: 472,
                width: 718,
                height: 207,
            },
            lcd_background: 0x008D_9C89,
            lcd_foreground: 0x001A_2219,
        },
        MachineModel::Cc180 => SkinSpec {
            screen: Rect {
                x: 211,
                y: 276,
                width: 638,
                height: 225,
            },
            lcd_background: 0x008E_9E8A,
            lcd_foreground: 0x001A_2219,
        },
        MachineModel::Cc300 => SkinSpec {
            screen: Rect {
                x: 102,
                y: 188,
                width: 600,
                height: 223,
            },
            lcd_background: 0x008E_9E8A,
            lcd_foreground: 0x001A_2219,
        },
        MachineModel::Cc360 => SkinSpec {
            screen: Rect {
                x: 164,
                y: 248,
                width: 697,
                height: 270,
            },
            lcd_background: 0x008C_9C89,
            lcd_foreground: 0x001A_2219,
        },
        MachineModel::Nc360 => SkinSpec {
            screen: Rect {
                x: 78,
                y: 133,
                width: 680,
                height: 279,
            },
            lcd_background: 0x00A9_BCAA,
            lcd_foreground: 0x001A_2219,
        },
        MachineModel::Pc1000a => SkinSpec {
            screen: Rect {
                x: 139,
                y: 190,
                width: 807,
                height: 369,
            },
            lcd_background: 0x00A1_B299,
            lcd_foreground: 0x001A_2219,
        },
        MachineModel::Pc110 => SkinSpec {
            screen: Rect {
                x: 88,
                y: 452,
                width: 628,
                height: 176,
            },
            lcd_background: 0x00A4_B69B,
            lcd_foreground: 0x001A_2219,
        },
        MachineModel::Pc120 => SkinSpec {
            screen: Rect {
                x: 87,
                y: 829,
                width: 628,
                height: 173,
            },
            lcd_background: 0x00A3_B49A,
            lcd_foreground: 0x0020_2A1E,
        },
        MachineModel::Pc200 => SkinSpec {
            screen: Rect {
                x: 106,
                y: 843,
                width: 494,
                height: 176,
            },
            lcd_background: 0x00A6_B79C,
            lcd_foreground: 0x0020_2A1E,
        },
        MachineModel::Pc220 => SkinSpec {
            screen: Rect {
                x: 107,
                y: 843,
                width: 492,
                height: 168,
            },
            lcd_background: 0x00A3_B49A,
            lcd_foreground: 0x0020_2A1E,
        },
        MachineModel::Pc260 => SkinSpec {
            screen: Rect {
                x: 107,
                y: 843,
                width: 492,
                height: 168,
            },
            lcd_background: 0x00A3_B49A,
            lcd_foreground: 0x0020_2A1E,
        },
        MachineModel::Pc2300 => SkinSpec {
            screen: Rect {
                x: 86,
                y: 148,
                width: 784,
                height: 428,
            },
            lcd_background: 0x00A2_B399,
            lcd_foreground: 0x001A_2216,
        },
        MachineModel::Pc1300 => SkinSpec {
            screen: Rect {
                x: 99,
                y: 144,
                width: 874,
                height: 404,
            },
            lcd_background: 0x00A3_B49A,
            lcd_foreground: 0x001A_2216,
        },
        MachineModel::Pc1010 => SkinSpec {
            screen: Rect {
                x: 141,
                y: 193,
                width: 803,
                height: 341,
            },
            lcd_background: 0x00A3_B49A,
            lcd_foreground: 0x001A_2216,
        },
        MachineModel::Pc506 => SkinSpec {
            screen: Rect {
                x: 80,
                y: 334,
                width: 702,
                height: 276,
            },
            lcd_background: 0x00A3_B49A,
            lcd_foreground: 0x001A_2216,
        },
        MachineModel::Pc505 => SkinSpec {
            screen: Rect {
                x: 135,
                y: 141,
                width: 657,
                height: 269,
            },
            lcd_background: 0x00A6_B79C,
            lcd_foreground: 0x001A_2216,
        },
        MachineModel::Gp160 => SkinSpec {
            screen: Rect {
                x: 193,
                y: 160,
                width: 712,
                height: 664,
            },
            lcd_background: 0x009A_A8A1,
            lcd_foreground: 0x001A_2216,
        },
        MachineModel::Gp150 => SkinSpec {
            screen: Rect {
                x: 192,
                y: 156,
                width: 698,
                height: 604,
            },
            lcd_background: 0x0099_A8A1,
            lcd_foreground: 0x001A_2216,
        },
        MachineModel::Pc700 => SkinSpec {
            screen: Rect {
                x: 140,
                y: 189,
                width: 806,
                height: 373,
            },
            lcd_background: 0x00A5_B69B,
            lcd_foreground: 0x001A_2216,
        },
        MachineModel::Pc560 => SkinSpec {
            screen: Rect {
                x: 69,
                y: 318,
                width: 668,
                height: 255,
            },
            lcd_background: 0x00A5_B69B,
            lcd_foreground: 0x001A_2216,
        },
        MachineModel::Pc530 => SkinSpec {
            screen: Rect {
                x: 186,
                y: 172,
                width: 727,
                height: 344,
            },
            lcd_background: 0x00A5_B69B,
            lcd_foreground: 0x001A_2216,
        },
        MachineModel::Pc500 => SkinSpec {
            screen: Rect {
                x: 134,
                y: 157,
                width: 658,
                height: 254,
            },
            lcd_background: 0x00A5_B69B,
            lcd_foreground: 0x0020_2A1E,
        },
        MachineModel::Pc270 => SkinSpec {
            screen: Rect {
                x: 109,
                y: 828,
                width: 504,
                height: 149,
            },
            lcd_background: 0x00A3_B49A,
            lcd_foreground: 0x0020_2A1E,
        },
    }
}

fn key_region(model: MachineModel, def: &KeyDef) -> Option<Rect> {
    match model {
        MachineModel::Tc1000 | MachineModel::Tc1000s => {
            return code_skin::tc1000_key_region(model, def);
        }
        MachineModel::Tc808 => return code_skin::tc808_key_region(def),
        MachineModel::Tc800 => return code_skin::tc800_key_region(def),
        MachineModel::Tc806 => return code_skin::tc806_key_region(def),
        MachineModel::Cc100 => return code_skin::cc100_key_region(def),
        MachineModel::Cc180 => return code_skin::cc180_key_region(def),
        MachineModel::Cc300 => return code_skin::cc300_key_region(def),
        MachineModel::Cc360 => return code_skin::cc360_key_region(def),
        MachineModel::Nc360 => return code_skin::nc360_key_region(def),
        MachineModel::Pc1000a => return code_skin::pc1000a_key_region(def),
        MachineModel::Pc110 => return code_skin::pc110_key_region(def),
        MachineModel::Pc120 => return code_skin::pc120_key_region(def),
        MachineModel::Pc200 => return code_skin::pc200_key_region(def),
        MachineModel::Pc220 => return code_skin::pc220_key_region(def),
        MachineModel::Pc260 => return code_skin::pc260_key_region(def),
        MachineModel::Pc270 => return code_skin::pc270_key_region(def),
        MachineModel::Pc500 => return code_skin::pc500_key_region(def),
        MachineModel::Pc530 => return code_skin::pc530_key_region(def),
        MachineModel::Pc560 => return code_skin::pc560_key_region(def),
        MachineModel::Pc700 => return code_skin::pc700_key_region(def),
        MachineModel::Gp150 => return code_skin::gp150_key_region(def),
        MachineModel::Gp160 => return code_skin::gp160_key_region(def),
        MachineModel::Pc505 => return code_skin::pc505_key_region(def),
        MachineModel::Pc506 => return code_skin::pc506_key_region(def),
        MachineModel::Pc1010 => return code_skin::pc1010_key_region(def),
        MachineModel::Pc1300 => return code_skin::pc1300_key_region(def),
        MachineModel::Pc2300 => return code_skin::pc2300_key_region(def),
        MachineModel::Nc2600c => return code_skin::nc2600c_key_region(def),
        MachineModel::Cc880 => return code_skin::cc880_key_region(def),
        _ => {}
    }
    if def.drow >= 2 {
        return keyboard_region(model, def.drow, def.dcol);
    }
    match model {
        MachineModel::Pc1000 => pc1000_special_region(def),
        MachineModel::Cc800 => cc800_special_region(def),
        MachineModel::Nc1020 => nc1020_special_region(def),
        MachineModel::Nc2000 => nc2000_special_region(def),
        MachineModel::Nc3000 => nc3000_special_region(def),
        MachineModel::Nc2600c => unreachable!("NC2600C uses its own key regions"),
        MachineModel::Cc880 => unreachable!("CC880 uses its own key regions"),
        MachineModel::Tc1000
        | MachineModel::Tc1000s
        | MachineModel::Tc808
        | MachineModel::Tc800
        | MachineModel::Tc806
        | MachineModel::Cc100
        | MachineModel::Cc180
        | MachineModel::Cc300
        | MachineModel::Cc360
        | MachineModel::Nc360
        | MachineModel::Pc1000a
        | MachineModel::Pc110
        | MachineModel::Pc120
        | MachineModel::Pc200
        | MachineModel::Pc220
        | MachineModel::Pc260
        | MachineModel::Pc270
        | MachineModel::Pc500
        | MachineModel::Pc530
        | MachineModel::Pc560
        | MachineModel::Pc700
        | MachineModel::Gp150
        | MachineModel::Gp160
        | MachineModel::Pc505
        | MachineModel::Pc506
        | MachineModel::Pc1010
        | MachineModel::Pc1300
        | MachineModel::Pc2300 => unreachable!("TC models return above"),
    }
}

fn keyboard_region(model: MachineModel, row: u8, col: u8) -> Option<Rect> {
    if !(2..=5).contains(&row) || col > 9 {
        return None;
    }
    let (columns, rows): (&[usize; 10], &[usize; 4]) = match model {
        MachineModel::Pc1000 => (
            &[110, 208, 306, 402, 497, 592, 687, 783, 879, 977],
            &[1031, 1112, 1193, 1279],
        ),
        MachineModel::Cc800 => (
            &[119, 217, 311, 404, 497, 591, 686, 779, 872, 966],
            &[992, 1081, 1172, 1264],
        ),
        MachineModel::Cc880 => (
            &[86, 188, 289, 391, 492, 594, 695, 797, 898, 1000],
            &[1020, 1126, 1233, 1339],
        ),
        MachineModel::Nc1020 => (
            &[102, 202, 301, 394, 492, 590, 688, 787, 885, 982],
            &[1034, 1118, 1202, 1296],
        ),
        MachineModel::Nc2000 | MachineModel::Nc2600c => (
            &[108, 207, 305, 402, 498, 594, 689, 784, 879, 975],
            &[1030, 1111, 1191, 1277],
        ),
        MachineModel::Nc3000 => (
            &[123, 215, 305, 394, 489, 586, 678, 772, 866, 959],
            &[1041, 1119, 1198, 1284],
        ),
        MachineModel::Tc1000
        | MachineModel::Tc1000s
        | MachineModel::Tc808
        | MachineModel::Tc800
        | MachineModel::Tc806
        | MachineModel::Cc100
        | MachineModel::Cc180
        | MachineModel::Cc300
        | MachineModel::Cc360
        | MachineModel::Nc360
        | MachineModel::Pc1000a
        | MachineModel::Pc110
        | MachineModel::Pc120
        | MachineModel::Pc200
        | MachineModel::Pc220
        | MachineModel::Pc260
        | MachineModel::Pc270
        | MachineModel::Pc500
        | MachineModel::Pc530
        | MachineModel::Pc560
        | MachineModel::Pc700
        | MachineModel::Gp150
        | MachineModel::Gp160
        | MachineModel::Pc505
        | MachineModel::Pc506
        | MachineModel::Pc1010
        | MachineModel::Pc1300
        | MachineModel::Pc2300 => unreachable!("TC models use their own key regions"),
    };
    let (key_w, key_h) = match model {
        MachineModel::Pc1000 => (81, if row == 5 { 60 } else { 56 }),
        MachineModel::Cc800 => (81, 65),
        MachineModel::Nc1020 => (74, if row == 5 { 60 } else { 54 }),
        MachineModel::Nc2000 => (72, if row == 5 { 56 } else { 53 }),
        MachineModel::Nc3000 => (75, if row == 5 { 57 } else { 53 }),
        _ => (82, 61),
    };
    let i = (row - 2) as usize;
    let x = match model {
        MachineModel::Nc3000 => [
            [123, 215, 305, 394, 489, 586, 678, 772, 866, 959],
            [119, 213, 304, 395, 489, 585, 679, 773, 867, 962],
            [116, 210, 303, 395, 489, 585, 679, 774, 869, 964],
            [112, 206, 298, 392, 488, 585, 680, 776, 871, 967],
        ][i][col as usize],
        MachineModel::Nc1020 => columns[col as usize] + (col as usize * i / 2) - i * 2,
        _ => columns[col as usize],
    };
    Some(Rect::centered(x, rows[(row - 2) as usize], key_w, key_h))
}

fn pc1000_special_region(def: &KeyDef) -> Option<Rect> {
    match (def.drow, def.dcol) {
        (0, col @ 0..=5) => Some(Rect::centered(402 + col as usize * 96, 835, 74, 46)),
        (0, 6) => Some(Rect::centered(571, 934, 70, 39)),
        (1, col @ 2..=5) => Some(Rect::centered(678 + (col as usize - 2) * 96, 931, 72, 39)),
        // (1, 8) is the oval power button, drawn directly in pc1000::draw;
        // keep its hit-test region so the interactive key still works.
        (1, 8) => Some(Rect::centered(430, 740, 64, 38)),
        _ => None,
    }
}

fn cc800_special_region(def: &KeyDef) -> Option<Rect> {
    match (def.drow, def.dcol) {
        (0, col @ 0..=5) => {
            let centers = [203, 338, 473, 610, 747, 882];
            Some(Rect::centered(centers[col as usize], 810, 100, 48))
        }
        (0, 6) => Some(Rect::centered(312, 900, 50, 50)),
        (1, col @ 2..=5) => {
            let centers = [438, 543, 646, 749];
            Some(Rect::centered(centers[col as usize - 2], 901, 48, 48))
        }
        (1, 8) => Some(Rect::centered(884, 899, 50, 50)),
        _ => None,
    }
}

fn nc1020_special_region(def: &KeyDef) -> Option<Rect> {
    match (def.drow, def.dcol) {
        (0, col @ 0..=6) => Some(Rect::centered(392 + col as usize * 98, 953, 74, 40)),
        (1, col @ 2..=5) => Some(Rect::centered(
            973,
            [135, 216, 300, 383][col as usize - 2],
            58,
            26,
        )),
        (1, 8) => Some(Rect::centered(966, 560, 62, 62)),
        _ => None,
    }
}

fn nc2000_special_region(def: &KeyDef) -> Option<Rect> {
    match (def.drow, def.dcol) {
        (0, col @ 0..=6) => Some(Rect::centered(405 + col as usize * 95, 955, 69, 39)),
        (1, col @ 2..=5) => Some(Rect::centered(570 + (col as usize - 2) * 97, 591, 65, 44)),
        (1, 8) => Some(Rect::centered(179, 591, 65, 44)),
        _ => None,
    }
}

fn nc3000_special_region(def: &KeyDef) -> Option<Rect> {
    match (def.drow, def.dcol) {
        (0, col @ 0..=2) => Some(Rect::centered(526 + col as usize * 109, 892, 73, 41)),
        (0, col @ 3..=5) => Some(Rect::centered(526 + (col as usize - 3) * 109, 966, 74, 43)),
        (1, col @ 2..=5) => Some(Rect::centered(518 + (col as usize - 2) * 84, 827, 45, 45)),
        (1, 8) => Some(Rect::centered(140, 828, 58, 58)),
        (1, 9) => Some(Rect::centered(132, 956, 56, 56)),
        // TC1000-series extra "复读" key sits on the right navigator.
        (0, 6) => Some(Rect::centered(905, 890, 60, 60)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wqxemu_core::layout_for;
    use wqxemu_core::machines::preview::PreviewMachine;

    fn render(skin: &DeviceSkin, lcd: &[u32], pressed: &[bool; 64]) -> Vec<u32> {
        let mut output = Vec::new();
        skin.render_into(lcd, pressed, &mut output);
        output
    }

    #[test]
    fn save_png_writes_the_skin_bitmap_at_skin_size() {
        let skin = DeviceSkin::code(MachineModel::Nc1020, 1).unwrap();
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("skin.png");
        skin.save_png(path.to_str().unwrap()).unwrap();

        let img = image::open(&path).unwrap();
        assert_eq!(
            (img.width(), img.height()),
            (skin.width() as u32, skin.height() as u32)
        );
    }

    #[test]
    fn code_skin_renders_every_model_at_desktop_size() {
        for model in MODELS {
            let skin = DeviceSkin::code(model, 4).unwrap();
            assert_eq!(skin.width(), 450);
            assert_eq!(skin.height(), 600);
            assert_eq!(skin.pixels.len(), 450 * 600);
            assert!(skin.pixels.iter().any(|pixel| *pixel != 0xF0F0F0));
        }
    }

    #[test]
    fn every_visible_layout_key_can_be_clicked() {
        for scale in [2, 4, 10] {
            for model in MODELS {
                let skin = DeviceSkin::code(model, scale).unwrap();
                let layout = layout_for(model);
                for def in layout {
                    let region = key_region(model, def).unwrap_or_else(|| {
                        panic!(
                            "{} has no skin region for display key ({}, {})",
                            model.name(),
                            def.drow,
                            def.dcol
                        )
                    });
                    let x = (region.x + region.width / 2) * skin.width() / SOURCE_WIDTH;
                    let y = (region.y + region.height / 2) * skin.height() / SOURCE_HEIGHT;
                    assert_eq!(
                        skin.hit_test(x, y),
                        Some(SkinInput::Key(key_id_for(model, def.row, def.col))),
                        "{} key {} at scale {scale}",
                        model.name(),
                        def.label
                    );
                }
            }
        }
    }
    #[test]
    fn pc_keypad_printed_positions_select_the_expected_keys() {
        for (model, positions) in [
            (
                MachineModel::Pc506,
                &[
                    (86, 1299, "POWER"),
                    (188, 1299, "HELP"),
                    (289, 1243, "SHIFT"),
                    (289, 1299, "IME"),
                ][..],
            ),
            (MachineModel::Pc1000a, &[(1002, 1150, "输入/MR")][..]),
        ] {
            let skin = DeviceSkin::code(model, 4).unwrap();
            for &(x, y, name) in positions {
                let def = layout_for(model)
                    .iter()
                    .find(|def| def.label == name)
                    .unwrap();
                assert_eq!(
                    skin.hit_test(skin.scale_x(x), skin.scale_y(y)),
                    Some(SkinInput::Key(key_id_for(model, def.row, def.col))),
                    "{name}"
                );
            }
        }
    }

    #[test]
    fn gp160_skin_preserves_half_intensity_rows() {
        let lcd = vec![0xFF80_8080; LCD_WIDTH * LCD_HEIGHT];
        let skin = DeviceSkin::code(MachineModel::Gp160, 4).unwrap();
        let output = render(&skin, &lcd, &[false; 64]);
        let x = skin.scale_x(skin.spec.screen.x + skin.spec.screen.width / 2);
        let y = skin.scale_y(skin.spec.screen.y + skin.spec.screen.height / 2);
        let mid = code_skin::mix(skin.spec.lcd_foreground, skin.spec.lcd_background, 1, 1);
        assert_ne!(mid, skin.spec.lcd_foreground);
        assert_ne!(mid, skin.spec.lcd_background);
        assert_eq!(output[y * skin.width() + x], mid);
    }

    #[test]
    fn lcd_replaces_the_static_screen() {
        let lcd = vec![0xFFFF_FFFF; LCD_WIDTH * LCD_HEIGHT];
        let skin = DeviceSkin::code(MachineModel::Pc1000, 4).unwrap();
        let output = render(&skin, &lcd, &[false; 64]);
        let screen_x = skin.scale_x(skin.spec.screen.x + skin.spec.screen.width / 2);
        let screen_y = skin.scale_y(skin.spec.screen.y + skin.spec.screen.height / 2);
        assert_eq!(
            output[screen_y * skin.width() + screen_x],
            skin.spec.lcd_background
        );
    }

    /// The code skin is the only renderer, so every keycap it advertises in
    /// the hit-test layout must also be drawn. A keycap is a bordered,
    /// graded face with a legend, so its inner area holds several colors;
    /// an undrawn button would leave a flat patch of shell.
    #[test]
    fn every_layout_keycap_is_drawn() {
        for model in MODELS {
            let skin = DeviceSkin::code(model, 4).unwrap();
            for def in layout_for(model) {
                let region = key_region(model, def).unwrap();
                let x0 = (region.x + region.width / 4) * skin.width() / SOURCE_WIDTH;
                let x1 = (region.x + region.width * 3 / 4) * skin.width() / SOURCE_WIDTH;
                let y0 = (region.y + region.height / 4) * skin.height() / SOURCE_HEIGHT;
                let y1 = (region.y + region.height * 3 / 4) * skin.height() / SOURCE_HEIGHT;
                let mut colors = Vec::new();
                for y in y0..y1.max(y0 + 1) {
                    for x in x0..x1.max(x0 + 1) {
                        let pixel = skin.pixels[y * skin.width() + x];
                        if !colors.contains(&pixel) {
                            colors.push(pixel);
                        }
                    }
                }
                assert!(
                    colors.len() >= 3,
                    "{} key {} is not drawn ({} colors in its face)",
                    model.name(),
                    def.label,
                    colors.len()
                );
            }
        }
    }

    /// A device body must cover most of the canvas; a partially drawn skin
    /// would leave the window background visible across the shell.
    /// Landscape shells are aspect-fitted, so their body fills a smaller
    /// share of the portrait canvas.
    fn minimum_painted_percent(model: MachineModel) -> usize {
        match model {
            MachineModel::Cc100 | MachineModel::Pc110 | MachineModel::Pc120 => 40,
            _ => 50,
        }
    }

    #[test]
    fn code_skin_paints_most_of_the_canvas() {
        for model in MODELS {
            let skin = DeviceSkin::code(model, 2).unwrap();
            let painted = skin
                .pixels
                .iter()
                .filter(|pixel| **pixel != code_skin::WINDOW_BACKGROUND)
                .count();
            let percent = painted * 100 / skin.pixels.len();
            assert!(
                percent > minimum_painted_percent(model),
                "{} skin covers only {percent}% of the canvas",
                model.name()
            );
        }
    }

    #[test]
    fn pressed_key_feedback_is_visible() {
        let model = MachineModel::Nc3000;
        let layout = layout_for(model);
        let key = &layout[0];
        let key_id = key_id_for(model, key.row, key.col);
        let skin = DeviceSkin::code(model, 2).unwrap();
        let lcd = vec![0xFFFF_FFFF; LCD_WIDTH * LCD_HEIGHT];
        let normal = render(&skin, &lcd, &[false; 64]);
        let mut pressed = [false; 64];
        pressed[key_id as usize] = true;
        let highlighted = render(&skin, &lcd, &pressed);
        assert_ne!(normal, highlighted);
    }

    /// Dump code-skin previews to preview/ for visual inspection.
    /// Run with: cargo test -p wqxemu-ui dump_code_skin_previews -- --ignored
    #[test]
    #[ignore = "writes preview PNGs on demand"]
    fn dump_code_skin_previews() {
        use image::{ImageBuffer, Rgb};
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../preview");
        std::fs::create_dir_all(&dir).unwrap();
        // Use scale 10 (~1124x1500) so the output is close to the source
        // canvas resolution and text stays sharp when zoomed in.
        for model in [
            MachineModel::Nc1020,
            MachineModel::Nc2000,
            MachineModel::Nc3000,
            MachineModel::Pc1000,
            MachineModel::Cc800,
        ] {
            let skin = DeviceSkin::code(model, 10).unwrap();
            let lcd = vec![0x0090_A872u32; LCD_WIDTH * LCD_HEIGHT];
            let pixels = render(&skin, &lcd, &[false; 64]);
            let mut raw = Vec::with_capacity(pixels.len() * 3);
            for color in &pixels {
                raw.push(((color >> 16) & 0xFF) as u8);
                raw.push(((color >> 8) & 0xFF) as u8);
                raw.push((color & 0xFF) as u8);
            }
            let img: ImageBuffer<Rgb<u8>, Vec<u8>> =
                ImageBuffer::from_raw(skin.width() as u32, skin.height() as u32, raw).unwrap();
            let path = dir.join(format!("{}-code.png", model.name().to_lowercase()));
            img.save(&path).unwrap();
            eprintln!(
                "saved {} {}x{}",
                path.display(),
                skin.width(),
                skin.height()
            );
        }
    }

    #[test]
    fn shell_preview_and_live_render_are_distinct_and_screen_bounded() {
        let preview = DeviceSkin::code(MachineModel::Pc505, 4).unwrap();
        assert!(preview.notice.is_some());

        let mut shell = Vec::new();
        preview.render_shell(&[false; 64], &mut shell);
        assert_eq!(
            shell, preview.pixels,
            "shell-only must yield the clean shell"
        );

        let mut with_notice = Vec::new();
        preview.render_preview(&[false; 64], &mut with_notice);
        assert_ne!(
            with_notice, shell,
            "the notice must change the preview screen"
        );

        let screen = preview.spec.screen;
        let x0 = preview.scale_x(screen.x);
        let y0 = preview.scale_y(screen.y);
        let x1 = preview.scale_x(screen.x + screen.width);
        let y1 = preview.scale_y(screen.y + screen.height);
        let mut changed = 0;
        for y in 0..preview.height() {
            for x in 0..preview.width() {
                if with_notice[y * preview.width() + x] != shell[y * preview.width() + x] {
                    assert!(
                        (x0..x1).contains(&x) && (y0..y1).contains(&y),
                        "notice changed pixels outside the screen at ({x},{y})"
                    );
                    changed += 1;
                }
            }
        }
        assert!(changed > 0, "the notice must draw text");
        assert_eq!(
            PreviewMachine::new(MachineModel::Pc505)
                .unwrap()
                .lcd()
                .framebuffer_xrgb8888()
                .len(),
            LCD_WIDTH * LCD_HEIGHT
        );

        let firmware = DeviceSkin::code(MachineModel::Nc1020, 4).unwrap();
        assert!(firmware.notice.is_none());
        let lcd = vec![0xFFFF_FFFF; LCD_WIDTH * LCD_HEIGHT];
        let mut live = Vec::new();
        firmware.render_into(&lcd, &[false; 64], &mut live);
        let mut blank = Vec::new();
        firmware.render_shell(&[false; 64], &mut blank);
        assert_eq!(
            blank, firmware.pixels,
            "shell-only yields the clean shell on firmware models too"
        );
        assert_ne!(live, blank, "a live LCD frame changes the screen");
    }

    #[test]
    fn nc1020_auxiliary_buttons_have_actions() {
        let skin = DeviceSkin::code(MachineModel::Nc1020, 4).unwrap();
        let point = |source_x, source_y| {
            (
                source_x * skin.width() / SOURCE_WIDTH,
                source_y * skin.height() / SOURCE_HEIGHT,
            )
        };

        let (x, y) = point(105, 950);
        assert_eq!(skin.hit_test(x, y), Some(SkinInput::Key(key_ids::F10)));
        let (x, y) = point(203, 950);
        assert_eq!(skin.hit_test(x, y), Some(SkinInput::Key(key_ids::F11)));
        let (x, y) = point(295, 970);
        assert_eq!(skin.hit_test(x, y), Some(SkinInput::Reset));
    }

    /// The declared device box must hug the drawn shell: every drawn pixel
    /// lies inside it and each edge touches a drawn pixel.
    #[test]
    fn device_rect_tracks_the_drawn_shell() {
        for model in MODELS {
            let skin = DeviceSkin::code(model, 4).unwrap();
            let (dx, dy, dw, dh) = skin.device_rect();
            let mut min_x = usize::MAX;
            let mut min_y = usize::MAX;
            let mut max_x = 0;
            let mut max_y = 0;
            for y in 0..skin.height() {
                for x in 0..skin.width() {
                    if skin.pixels[y * skin.width() + x] != code_skin::WINDOW_BACKGROUND {
                        min_x = min_x.min(x);
                        min_y = min_y.min(y);
                        max_x = max_x.max(x);
                        max_y = max_y.max(y);
                    }
                }
            }
            let edges = [
                (min_x, dx),
                (min_y, dy),
                (max_x + 1, dx + dw),
                (max_y + 1, dy + dh),
            ];
            for (drawn, declared) in edges {
                assert!(
                    drawn.abs_diff(declared) <= 3,
                    "{} device box edge {declared} is {}px from the drawn edge {drawn}",
                    model.name(),
                    drawn.abs_diff(declared)
                );
            }
        }
    }

    /// The device box is the normalisation frame for the comparison canvas,
    /// so its aspect ratio must stay within 1.5% of the reference photo's
    /// silhouette. NC3000 is the loosest at 1.3%: its drawn shell is slightly
    /// wider than the photo, and the comparison canvas contains it without
    /// stretching.
    #[test]
    fn device_box_aspect_matches_the_reference_photo() {
        let res_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../res");
        let mut checked = 0;
        for model in MODELS {
            let filename = format!("{}.png", model.name().to_uppercase());
            let path = res_dir.join(&filename);
            let image = image::open(&path).unwrap_or_else(|error| {
                panic!("cannot open {}: {error}", path.display());
            });
            let rgba = image.to_rgba8();
            let (width, height) = rgba.dimensions();
            let opaque = |x: u32, y: u32| rgba.get_pixel(x, y)[3] > 16;
            // The normalised photo is cropped tight: every edge touches an
            // opaque pixel, so the silhouette box is the whole image.
            assert!(
                (0..width).any(|x| opaque(x, 0)),
                "{filename} has a top margin"
            );
            assert!(
                (0..width).any(|x| opaque(x, height - 1)),
                "{filename} has a bottom margin"
            );
            assert!(
                (0..height).any(|y| opaque(0, y)),
                "{filename} has a left margin"
            );
            assert!(
                (0..height).any(|y| opaque(width - 1, y)),
                "{filename} has a right margin"
            );
            let ref_ratio = width as f64 / height as f64;
            let device = code_skin::device_rect(model);
            let device_ratio = device.width as f64 / device.height as f64;
            let deviation = ((device_ratio - ref_ratio) / ref_ratio).abs();
            assert!(
                deviation <= 0.015,
                "{} device ratio {device_ratio:.4} vs reference {ref_ratio:.4} ({:.2}%)",
                model.name(),
                deviation * 100.0
            );
            checked += 1;
        }
        assert_eq!(checked, MODELS.len());
    }

    #[test]
    fn standard_canvas_export_crops_to_the_device_box() {
        let skin = DeviceSkin::standard(MachineModel::Cc100, 300).unwrap();
        let (_, _, width, height) = skin.device_rect();
        assert!(height >= 300);
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("cc100.png");
        skin.save_standard_png(path.to_str().unwrap(), 300).unwrap();

        let img = image::open(&path).unwrap();
        assert_eq!(img.height(), 300);
        assert_eq!(
            img.width(),
            (300.0 * width as f64 / height as f64).round() as u32
        );
    }
}
