//! PhysicalDisk instance data and aggregate fallback in one PDH query.
use super::{DeviceId, DeviceSample, Idle, Timer};
use std::{
    mem::{align_of, size_of},
    ptr::{null, null_mut},
};
use windows_sys::{core::w, Win32::System::Performance::*};

pub(super) struct Disks {
    query: PDH_HQUERY,
    totals: [PDH_HCOUNTER; 2],
    by_disk: [PDH_HCOUNTER; 7],
    frequencies: [u64; 2],
    buffer: Vec<u64>,
}
impl Drop for Disks {
    fn drop(&mut self) {
        unsafe {
            PdhCloseQuery(self.query);
        }
    }
}

fn value(raw: PDH_RAW_COUNTER) -> Option<u64> {
    if !matches!(raw.CStatus, PDH_CSTATUS_VALID_DATA | PDH_CSTATUS_NEW_DATA) {
        return None;
    }
    u64::try_from(raw.FirstValue).ok()
}

// PDH stores the item array and its UTF-16 instance names in one allocation.
// Keep it aligned and reuse the storage across all counters and samples.
fn array(
    counter: PDH_HCOUNTER,
    buffer: &mut Vec<u64>,
    mut accept: impl FnMut(&[u16], u64, i64),
) -> Option<()> {
    if counter.is_null() {
        return None;
    }
    const {
        assert!(align_of::<PDH_RAW_COUNTER_ITEM_W>() <= align_of::<u64>());
    }
    for _ in 0..2 {
        let mut bytes = u32::try_from(buffer.len() * 8).ok()?;
        let mut count = 0;
        let items = buffer.as_mut_ptr().cast::<PDH_RAW_COUNTER_ITEM_W>();
        let result = if bytes == 0 {
            PDH_MORE_DATA
        } else {
            unsafe { PdhGetRawCounterArrayW(counter, &mut bytes, &mut count, items) }
        };
        if result == PDH_MORE_DATA {
            // A short nonempty buffer does not reliably return the required size.
            bytes = 0;
            if unsafe { PdhGetRawCounterArrayW(counter, &mut bytes, &mut count, null_mut()) }
                != PDH_MORE_DATA
                || bytes == 0
                || bytes > 16 * 1024 * 1024
            {
                return None;
            }
            buffer.resize((bytes as usize).div_ceil(8), 0);
            continue;
        }
        let size = bytes as usize;
        let header = (count as usize).checked_mul(size_of::<PDH_RAW_COUNTER_ITEM_W>())?;
        if result != 0 || size > buffer.len() * 8 || header > size {
            return None;
        }
        for i in 0..count as usize {
            // Copy each item by value. Pointers into the buffer expire on the next query.
            let item = unsafe { items.add(i).read() };
            let Some(number) = value(item.RawValue) else {
                continue;
            };
            let Some(offset) = (item.szName as usize).checked_sub(items as usize) else {
                continue;
            };
            if offset < header || offset >= size || offset % 2 != 0 {
                continue;
            }
            let name = unsafe {
                std::slice::from_raw_parts(
                    items.cast::<u8>().add(offset).cast::<u16>(),
                    (size - offset) / 2,
                )
            };
            if let Some(len) = name.iter().position(|&v| v == 0) {
                accept(&name[..len], number, item.RawValue.SecondValue);
            }
        }
        return Some(());
    }
    None
}

#[derive(Default)]
struct Instance {
    name: Vec<u16>,
    values: [Option<u64>; 4],
    timers: [Option<Timer>; 2],
    idle: Option<Idle>,
}
impl Instance {
    fn finish(self) -> Option<DeviceSample> {
        let name = String::from_utf16_lossy(&self.name);
        // Windows labels these instances with the physical disk number and
        // optional volume letters. Exclude the aggregate and unknown labels.
        let number = name.split_whitespace().next()?.parse::<u32>().ok()?;
        let [read, write, reads, writes] = self.values;
        Some(DeviceSample {
            name: format!("Disk {name}"),
            id: DeviceId::Disk(number, name),
            bytes: [read?, write?],
            operations: reads.zip(writes).map(|(r, w)| [r, w]),
            timers: self.timers,
            idle: self.idle,
            speed: [0; 2],
        })
    }
}
impl Disks {
    pub(super) fn open() -> Option<Self> {
        let mut query = null_mut();
        if unsafe { PdhOpenQueryW(null(), 0, &mut query) } != 0 {
            return None;
        }
        let mut disks = Self {
            query,
            totals: [null_mut(); 2],
            by_disk: [null_mut(); 7],
            frequencies: [0; 2],
            buffer: Vec::new(),
        };
        for (handle, name) in disks.totals.iter_mut().chain(&mut disks.by_disk).zip([
            w!(r"\PhysicalDisk(_Total)\Disk Read Bytes/sec"),
            w!(r"\PhysicalDisk(_Total)\Disk Write Bytes/sec"),
            w!(r"\PhysicalDisk(*)\Disk Read Bytes/sec"),
            w!(r"\PhysicalDisk(*)\Disk Write Bytes/sec"),
            w!(r"\PhysicalDisk(*)\Disk Reads/sec"),
            w!(r"\PhysicalDisk(*)\Disk Writes/sec"),
            w!(r"\PhysicalDisk(*)\Avg. Disk sec/Read"),
            w!(r"\PhysicalDisk(*)\Avg. Disk sec/Write"),
            w!(r"\PhysicalDisk(*)\% Idle Time"),
        ]) {
            if unsafe { PdhAddEnglishCounterW(query, name, 0, handle) } != 0 {
                *handle = null_mut();
            }
        }
        for (freq, &handle) in disks.frequencies.iter_mut().zip(&disks.by_disk[4..6]) {
            let mut hz = 0;
            if !handle.is_null() && unsafe { PdhGetCounterTimeBase(handle, &mut hz) } == 0 && hz > 0
            {
                *freq = hz as u64;
            }
        }
        Some(disks)
    }
    pub(super) fn read(&mut self) -> (Option<[u64; 2]>, Vec<DeviceSample>) {
        if unsafe { PdhCollectQueryData(self.query) } != 0 {
            return Default::default();
        }
        let total = self.totals.map(|counter| {
            if counter.is_null() {
                return None;
            }
            let mut raw = PDH_RAW_COUNTER::default();
            if unsafe { PdhGetRawCounterValue(counter, null_mut(), &mut raw) } != 0 {
                return None;
            }
            value(raw)
        });
        let mut instances = Vec::<Instance>::new();
        for (index, counter) in self.by_disk.into_iter().enumerate() {
            array(counter, &mut self.buffer, |name, v, base| {
                if let Some(row) = instances.iter_mut().find(|r| r.name == name) {
                    if index < 4 {
                        row.values[index] = Some(v);
                    } else if index == 6 {
                        if base > 0 {
                            row.idle = Some(Idle {
                                idle: v,
                                clock: base as u64,
                            });
                        }
                    } else {
                        let j = index - 4;
                        let hz = self.frequencies[j];
                        if hz > 0 && base >= 0 {
                            row.timers[j] = Some(Timer {
                                ticks: v,
                                count: base as u64,
                                hz,
                            });
                        }
                    }
                } else if index == 0 && name.first().is_some_and(|c| (48..=57).contains(c)) {
                    instances.push(Instance {
                        name: name.to_vec(),
                        values: [Some(v), None, None, None],
                        ..Default::default()
                    });
                }
            });
        }
        let mut drives: Vec<_> = instances.into_iter().filter_map(Instance::finish).collect();
        drives.sort_unstable_by(|a, b| a.id.cmp(&b.id));
        (total[0].zip(total[1]).map(|(r, w)| [r, w]), drives)
    }
}

#[test]
fn only_complete_numbered_disks_are_listed() {
    let instance = |s: &str, write| {
        Instance {
            name: s.encode_utf16().collect(),
            values: [Some(3), write, Some(9), None],
            ..Default::default()
        }
        .finish()
    };
    assert!(instance("_Total", Some(1)).is_none());
    assert!(instance("3 C:", None).is_none());
    let drive = instance("12 D: E:", Some(7)).unwrap();
    assert_eq!(drive.name, "Disk 12 D: E:");
    assert_eq!(drive.bytes, [3, 7]);
    assert_eq!(drive.operations, None);
    assert_eq!(instance("2", Some(0)).unwrap().name, "Disk 2");
}
