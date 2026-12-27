//! Windows logical processor masks for the existing single-group charts.
use super::Load;
use windows_sys::{
    core::w,
    Win32::{
        Foundation::ERROR_INSUFFICIENT_BUFFER,
        System::{Registry::*, SystemInformation::*},
    },
};

#[derive(Default)]
pub struct Topology {
    pub logical: u32,
    pub cores: Vec<usize>,
    pub description: String,
}

fn name() -> String {
    let mut buffer = [0u16; 256];
    let mut bytes = size_of_val(&buffer) as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            w!(r"HARDWARE\DESCRIPTION\System\CentralProcessor\0"),
            w!("ProcessorNameString"),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            buffer.as_mut_ptr().cast(),
            &mut bytes,
        )
    };
    if status != 0 {
        return String::new();
    }
    let n = buffer.iter().position(|&v| v == 0).unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..n])
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn records() -> Option<Vec<SYSTEM_LOGICAL_PROCESSOR_INFORMATION>> {
    let mut bytes = 0;
    let size = size_of::<SYSTEM_LOGICAL_PROCESSOR_INFORMATION>();
    if unsafe { GetLogicalProcessorInformation(std::ptr::null_mut(), &mut bytes) } != 0
        || unsafe { windows_sys::Win32::Foundation::GetLastError() } != ERROR_INSUFFICIENT_BUFFER
    {
        return None;
    }
    let count = bytes as usize / size;
    if !(1..=4096).contains(&count) || count * size != bytes as usize {
        return None;
    }
    let mut records = vec![SYSTEM_LOGICAL_PROCESSOR_INFORMATION::default(); count];
    if unsafe { GetLogicalProcessorInformation(records.as_mut_ptr(), &mut bytes) } == 0
        || bytes as usize != count * size
    {
        return None;
    }
    Some(records)
}

// A partial or overlapping map would attribute load to the wrong core.
// Return an empty map rather than assuming adjacent CPUs are siblings.
fn partition(logical: u32, masks: impl Iterator<Item = usize>) -> Vec<usize> {
    if !(1..=usize::BITS).contains(&logical) {
        return Vec::new();
    }
    let expected = usize::MAX >> (usize::BITS - logical);
    let mut seen = 0;
    let mut result = Vec::new();
    for mask in masks {
        if mask == 0 || seen & mask != 0 {
            return Vec::new();
        }
        seen |= mask;
        result.push(mask);
    }
    if seen != expected {
        return Vec::new();
    }
    result.sort_unstable_by_key(|mask| mask.trailing_zeros());
    result
}

impl Topology {
    pub(super) fn read(logical: u32) -> Self {
        let records = records().unwrap_or_default();
        let masks = |kind| {
            partition(
                logical,
                records
                    .iter()
                    .filter(|r| r.Relationship == kind)
                    .map(|r| r.ProcessorMask),
            )
        };
        let cores = masks(RelationProcessorCore);
        let sockets = masks(RelationProcessorPackage).len();
        let mut description = name();
        if sockets > 0 {
            if !description.is_empty() {
                description.push_str("   ·   ");
            }
            description.push_str(&format!(
                "{sockets} socket{}",
                if sockets == 1 { "" } else { "s" }
            ));
        }
        Self {
            logical,
            cores,
            description,
        }
    }
    pub fn core_for(&self, cpu: usize) -> Option<usize> {
        self.cores
            .iter()
            .position(|mask| mask & (1usize << cpu) != 0)
    }
    pub fn members(&self, core: usize) -> String {
        let mut bits = self.cores[core];
        let mut text = String::new();
        while bits != 0 {
            if !text.is_empty() {
                text.push_str(", ");
            }
            text.push_str(&bits.trailing_zeros().to_string());
            bits &= bits - 1;
        }
        text
    }
}

// Average thread occupancy, including active kernel time. Do not infer the
// physical core's clock speed, throughput or power from these percentages.
pub(super) fn mean(mut mask: usize, values: &[Option<Load>]) -> Option<Load> {
    let n = mask.count_ones() as f32;
    if n == 0. {
        return None;
    }
    let mut load = Load {
        busy: 0.,
        kernel: 0.,
    };
    while mask != 0 {
        let v = (*values.get(mask.trailing_zeros() as usize)?)?;
        load.busy += v.busy;
        load.kernel += v.kernel;
        mask &= mask - 1;
    }
    Some(Load {
        busy: load.busy / n,
        kernel: load.kernel / n,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn groups_nonadjacent_threads_and_mixed_core_sizes() {
        let map = Topology {
            logical: 5,
            cores: partition(5, [16, 2, 5, 8].into_iter()),
            ..Default::default()
        };
        assert_eq!(map.cores, [5, 2, 8, 16]);
        assert_eq!(map.members(0), "0, 2");
        assert_eq!(map.core_for(2), Some(0));
        assert_eq!(map.core_for(4), Some(3));
        assert_eq!(partition(64, [usize::MAX].into_iter()), [usize::MAX]);
    }
    #[test]
    fn rejects_invalid_topologies() {
        for masks in [vec![1, 2], vec![3, 6], vec![0, 7], vec![1, 2, 8], vec![15]] {
            assert!(partition(3, masks.into_iter()).is_empty());
        }
    }
    #[test]
    fn means_need_every_member_and_keep_kernel_separate() {
        let a = Some(Load {
            busy: 80.,
            kernel: 30.,
        });
        let b = Some(Load {
            busy: 10.,
            kernel: 4.,
        });
        assert_eq!(
            mean(5, &[a, None, b]),
            Some(Load {
                busy: 45.,
                kernel: 17.
            })
        );
        assert_eq!(mean(2, &[a, b]), b);
        assert!(mean(5, &[a, b, None]).is_none());
        assert!(mean(5, &[a, b]).is_none());
    }
    #[test]
    fn windows_map_covers_the_active_group() {
        let n = crate::collect::SystemSample::read().cores;
        if n > 64 || unsafe { super::super::GetActiveProcessorGroupCount() } != 1 {
            return;
        }
        let map = Topology::read(n);
        assert!(!map.cores.is_empty());
        assert_eq!(map.cores.iter().map(|m| m.count_ones()).sum::<u32>(), n);
        eprintln!(
            "{} logical processors, {} physical cores, {} shared cores",
            n,
            map.cores.len(),
            map.cores.iter().filter(|m| m.count_ones() > 1).count()
        );
    }
}
