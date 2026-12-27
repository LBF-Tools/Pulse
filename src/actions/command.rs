//! Explicit, read-only inspection of a single verified process.
use super::*;
use std::mem::{size_of, size_of_val};
use windows_sys::Wdk::System::Threading::{
    NtQueryInformationProcess, ProcessCommandLineInformation,
};

const UNAVAILABLE: &str = "Command line unavailable. The process may be protected or have exited.";

fn decode(words: &[u64], used: usize) -> Option<String> {
    // The returned UNICODE_STRING refers into our own allocation. Validate
    // both the header and the counted slice before reading any characters.
    if used < size_of::<UNICODE_STRING>() || used > size_of_val(words) {
        return None;
    }
    let raw = unsafe { &*words.as_ptr().cast::<UNICODE_STRING>() };
    let bytes = usize::from(raw.Length);
    let offset = (raw.Buffer as usize).checked_sub(words.as_ptr() as usize)?;
    if bytes == 0
        || !bytes.is_multiple_of(2)
        || raw.Length > raw.MaximumLength
        || offset < size_of::<UNICODE_STRING>()
        || !offset.is_multiple_of(2)
        || offset.checked_add(bytes)? > used
    {
        return None;
    }
    let units = unsafe {
        std::slice::from_raw_parts(words.as_ptr().cast::<u16>().add(offset / 2), bytes / 2)
    };
    Some(String::from_utf16_lossy(units).replace('\0', "�"))
}

pub fn read(key: Key) -> Result<String> {
    let process = verified(key, 0)?;
    // A counted UTF-16 string is at most 65535 bytes plus its header.
    let mut buffer = vec![0u64; (65536 + size_of::<UNICODE_STRING>()) / 8];
    let mut used = 0;
    let status = unsafe {
        NtQueryInformationProcess(
            process.0,
            ProcessCommandLineInformation,
            buffer.as_mut_ptr().cast(),
            (buffer.len() * 8) as u32,
            &mut used,
        )
    };
    if status < 0 {
        return Err(UNAVAILABLE);
    }
    decode(&buffer, used as usize).ok_or(UNAVAILABLE)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_reads_the_expected_instance() {
        let pid = std::process::id();
        let born = times(&open(pid, 0).unwrap()).unwrap().0;
        assert!(read(Key { pid, born }).unwrap().contains("pulse-"));
        assert!(read(Key {
            pid,
            born: born + 1
        })
        .is_err());
    }
    #[test]
    fn rejects_malformed_command_information() {
        let mut data = [0u64; 4];
        let base = data.as_mut_ptr().cast::<u16>();
        let header = data.as_mut_ptr().cast::<UNICODE_STRING>();
        unsafe {
            header.write(UNICODE_STRING {
                Length: 2,
                MaximumLength: 4,
                Buffer: base.add(8),
            });
            base.add(8).write(0x03a9);
            assert_eq!(decode(&data, 18).as_deref(), Some("Ω"));
            assert!(decode(&data, 17).is_none());
            (*header).Length = 3;
            assert!(decode(&data, 32).is_none());
            (*header).Length = 2;
            (*header).Buffer = base;
            assert!(decode(&data, 32).is_none());
            (*header).Buffer = base.add(16);
            assert!(decode(&data, 32).is_none());
        }
    }
}
