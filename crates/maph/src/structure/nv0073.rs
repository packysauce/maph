//! The NV0073 GSP RM control table as a forage rider.
//!
//! This is the first real rider, not a test double: `RM-CORE.elf` carries a 230-entry
//! NV0073 dispatch table, and the behaviour here is `(present, parameter size, flags,
//! handler VA)`. `carry forage Nv0073` finds the bands where the table changes without
//! probing all `0x1800` command levels.
//!
//! The axis is in the marker's const parameters, so the CLI does not need a second
//! transcription of the numbers.

use maph_macros::maph;

use super::forage::Oracle;

include!("nv0073_table.rs");

#[maph(probe)]
pub struct Nv0073<
    const LO: u32 = 0x0073_0000,
    const HI: u32 = 0x0073_17ff,
    const BUDGET: u64 = 4096,
    const STRIDE: u32 = 32,
>;

impl<const LO: u32, const HI: u32, const BUDGET: u64, const STRIDE: u32> Oracle
    for Nv0073<LO, HI, BUDGET, STRIDE>
{
    type Behaviour = (bool, u32, u32, u32);

    fn observe(&mut self, level: u32) -> Self::Behaviour {
        match NV0073_TABLE.binary_search_by_key(&level, |entry| entry.0) {
            Ok(index) => {
                let entry = NV0073_TABLE[index];
                (true, entry.1, entry.2, entry.3)
            }
            Err(_) => (false, 0, 0, 0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::NV0073_TABLE;

    #[test]
    fn the_table_is_sorted_by_command() {
        assert!(NV0073_TABLE.windows(2).all(|pair| pair[0].0 < pair[1].0));
    }

    #[cfg(feature = "registry")]
    #[test]
    fn the_registry_lists_the_nv0073_probe() {
        assert!(super::super::forage::registered_names().contains(&"Nv0073"));
    }
}
