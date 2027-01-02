// Hardware machine implementations.
//
// Each supported model lives in its own module and implements the
// `Machine` trait. `create_machine` instantiates a model from a
// `MachineModel`. The model is chosen explicitly by each frontend; the
// fixed firmware directory layout below the system directory names it.

use anyhow::Result;

use crate::machine::{Machine, MachineModel, RomFiles};

pub mod cc800;
pub mod nc1020;
pub mod nc2000;
pub mod nc3000;
pub mod pc1000;
pub mod preview;
pub mod tc800;

/// Create a machine for the given model, loading its ROM files.
pub fn create_machine(model: MachineModel, files: &RomFiles) -> Result<Box<dyn Machine>> {
    match model {
        MachineModel::Gp150 | MachineModel::Gp160 | MachineModel::Pc506 => {
            Ok(Box::new(cc800::Cc800Machine::with_variant(files, model)?))
        }
        MachineModel::Pc530 => Ok(Box::new(cc800::Cc800Machine::new_pc530(files)?)),
        MachineModel::Cc800 => Ok(Box::new(cc800::Cc800Machine::new(files)?)),
        MachineModel::Nc1020 => Ok(Box::new(nc1020::Nc1020Machine::new(files)?)),
        MachineModel::Pc1000 => Ok(Box::new(pc1000::Pc1000Machine::new(files)?)),
        MachineModel::Nc2000
        | MachineModel::Nc2600c
        | MachineModel::Pc1010
        | MachineModel::Pc1300
        | MachineModel::Pc2300 => Ok(Box::new(nc2000::Nc2000Machine::new_for_model(
            model, files,
        )?)),
        MachineModel::Nc3000
        | MachineModel::Tc1000
        | MachineModel::Tc1000s
        | MachineModel::Tc808 => Ok(Box::new(nc3000::Nc3000Machine::new_for_model(
            model, files,
        )?)),
        MachineModel::Tc800 => Ok(Box::new(tc800::Tc800Machine::new(files)?)),
        MachineModel::Tc806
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
        | MachineModel::Pc560
        | MachineModel::Pc700
        | MachineModel::Pc505
        | MachineModel::Cc880 => Ok(Box::new(preview::PreviewMachine::new(model)?)),
    }
}
