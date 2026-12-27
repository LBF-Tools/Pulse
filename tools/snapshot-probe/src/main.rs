//! Read-only Windows x64 microbenchmark. No process identifiers or names leave memory.
use std::{hint::black_box, mem::size_of, time::Instant};
use windows_sys::{
    Wdk::System::SystemInformation::{NtQuerySystemInformation, SystemProcessInformation},
    Win32::{
        Foundation::*,
        System::{Diagnostics::ToolHelp::*, ProcessStatus::*, Threading::*},
    },
};

// The current windows-sys bindings do not name this newer information class.
// See Microsoft winternl documentation and System Informer's phnt/ntexapi.h.
const BASIC: i32 = 252;
const ROUNDS: usize = 100;
const WARMUP: usize = 5;
type Counts = (usize, usize, usize);

fn count_entries(data: &[u8]) -> usize {
    let mut rest = data;
    let mut count = 0;
    loop {
        let offset = u32::from_ne_bytes(rest[..4].try_into().unwrap()) as usize;
        count += 1;
        if offset == 0 {
            return count;
        }
        assert!(offset >= 4 && offset <= rest.len() - 4);
        rest = &rest[offset..];
    }
}

// Both classes place NextEntryOffset first. Only walk the chain, never read
// undocumented timing fields or follow strings. Reuse aligned backing memory.
fn nt(class: i32, buf: &mut Vec<u64>) -> Result<Counts, i32> {
    loop {
        let mut used = 0;
        let capacity = u32::try_from(buf.len() * 8).unwrap();
        // SAFETY: writable, 8-byte aligned storage with capacity bytes.
        let status = unsafe {
            NtQuerySystemInformation(class, buf.as_mut_ptr().cast(), capacity, &mut used)
        };
        if status == STATUS_INFO_LENGTH_MISMATCH {
            let words = (used as usize / 8 + 8192).max(buf.len() * 2);
            assert!(words <= 16 * 1024 * 1024, "snapshot over 128 MiB");
            buf.resize(words, 0);
            continue;
        }
        if status < 0 {
            return Err(status);
        }
        assert!(used <= capacity && used >= 4);
        // SAFETY: the buffer is initialized and the returned length was checked.
        let bytes = unsafe { std::slice::from_raw_parts(buf.as_ptr().cast::<u8>(), used as usize) };
        return Ok((count_entries(bytes), 0, used as usize));
    }
}

fn toolhelp(metrics: bool) -> Counts {
    let (mut count, mut complete) = (0, 0);
    // SAFETY: local output structs have their documented sizes. Every successful
    // open is closed within its iteration and the snapshot is closed at the end.
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        assert_ne!(snap, INVALID_HANDLE_VALUE);
        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut ok = Process32FirstW(snap, &mut entry);
        while ok != 0 {
            count += 1;
            if metrics {
                let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, entry.th32ProcessID);
                if !h.is_null() {
                    let [mut created, mut exited, mut kernel, mut user] = [FILETIME::default(); 4];
                    let mut mem = PROCESS_MEMORY_COUNTERS::default();
                    let times =
                        GetProcessTimes(h, &mut created, &mut exited, &mut kernel, &mut user);
                    let memory = K32GetProcessMemoryInfo(
                        h,
                        &mut mem,
                        size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
                    );
                    complete += usize::from(times != 0 && memory != 0);
                    CloseHandle(h);
                }
            }
            ok = Process32NextW(snap, &mut entry);
        }
        let last = GetLastError();
        CloseHandle(snap);
        assert_eq!(last, ERROR_NO_MORE_FILES);
        assert!(count > 0);
    }
    (count, complete, 0)
}

fn main() {
    let mut full = vec![0u64; 65536];
    let mut basic = vec![0u64; 8192];
    let mut methods = vec!["nt_full", "toolhelp", "toolhelp_metrics"];
    match nt(BASIC, &mut basic) {
        Ok(_) => methods.push("nt_basic"),
        Err(status) => eprintln!("nt_basic skipped: NTSTATUS 0x{status:08X}"),
    }
    let mut output = String::from("round,method,elapsed_us,entries,metric_pairs,nt_bytes\n");
    for round in 0..WARMUP + ROUNDS {
        methods.rotate_left(1);
        for &method in &methods {
            let start = Instant::now();
            let (entries, pairs, bytes) = black_box(match method {
                "nt_full" => nt(SystemProcessInformation, &mut full).unwrap(),
                "nt_basic" => nt(BASIC, &mut basic).unwrap(),
                "toolhelp" => toolhelp(false),
                "toolhelp_metrics" => toolhelp(true),
                _ => unreachable!(),
            });
            let us = start.elapsed().as_secs_f64() * 1e6;
            if round >= WARMUP {
                output.push_str(&format!(
                    "{},{method},{us:.3},{entries},{pairs},{bytes}\n",
                    round + 1 - WARMUP
                ));
            }
        }
    }
    print!("{output}");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn visits_final_entry() {
        assert_eq!(count_entries(&[8, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0]), 2);
    }
    #[test]
    #[should_panic]
    fn rejects_truncated_chain() {
        count_entries(&[4, 0, 0, 0, 1]);
    }
}
