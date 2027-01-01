//! Export blank-shell device bitmaps for reference comparison.
//!
//! Usage:
//!   cargo run --release -p wqxemu-ui --example dump_skins -- <out-dir> [scale] [MODEL...]
//!
//! The PNGs are the static code skin without the LCD or preview notice
//! overlay, i.e. blank-shell renders, identical to `wqx-emu --dump-skin` or
//! `wqx-emu --shell-only --screenshot`. Scale 10 produces 1125x1500 images, the
//! resolution used by the archived `tmp/work/shell-compare` sheets. Like
//! `wqx-emu --dump-skin`, this example does not load firmware, so it works for
//! every model even when firmware dumps are unavailable. With no MODEL
//! arguments it exports all 34 models, matching the reference set in `res/`.

use std::path::PathBuf;
use wqxemu_core::MachineModel;
use wqxemu_ui::DeviceSkin;

const ALL_MODELS: &[&str] = &[
    "nc1020", "pc1000", "cc800", "nc2000", "nc2600c", "nc3000", "tc1000", "tc1000s", "tc808",
    "tc800", "tc806", "cc100", "cc180", "cc300", "cc360", "nc360", "pc1000a", "pc110", "pc120",
    "pc200", "pc220", "pc260", "pc270", "pc500", "pc530", "pc560", "pc700", "gp150", "gp160",
    "pc505", "pc506", "pc1010", "pc1300", "pc2300",
];

fn main() {
    let args: Vec<String> = std::env::args().collect();
    assert!(
        args.len() > 1,
        "usage: dump_skins <out-dir> [scale] [MODEL...]"
    );
    let out_dir = PathBuf::from(&args[1]);
    let scale: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(10);
    std::fs::create_dir_all(&out_dir).unwrap();
    let models: Vec<&str> = if args.len() > 3 {
        args[3..].iter().map(String::as_str).collect()
    } else {
        ALL_MODELS.to_vec()
    };
    for name in models {
        let model = MachineModel::from_name(&name.to_lowercase()).unwrap();
        let skin = DeviceSkin::code(model, scale).unwrap();
        let path = out_dir.join(format!("{}.png", model.name().to_uppercase()));
        skin.save_png(path.to_str().unwrap()).unwrap();
        println!("{} {}x{}", model.name(), skin.width(), skin.height());
    }
}
