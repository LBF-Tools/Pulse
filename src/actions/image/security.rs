//! Read the process's primary token and hash the same open file used for trust.
use super::*;
use std::io::{Read, Seek};
use windows_sys::Win32::Security::{Cryptography::*, *};

#[derive(Default)]
pub struct Security {
    pub elevated: Option<bool>,
    pub integrity: Option<&'static str>,
    pub app_container: Option<bool>,
    pub ui_access: Option<bool>,
    pub digest: Option<String>,
}

impl Security {
    pub fn read(
        process: &Handle,
        file: Option<&std::fs::File>,
        cancelled: impl Fn() -> bool,
    ) -> Self {
        let mut info = Self::default();
        let mut token = null_mut();
        if unsafe { OpenProcessToken(process.0, TOKEN_QUERY, &mut token) } != 0 {
            let token = Handle(token);
            info.elevated = flag(&token, TokenElevation);
            info.app_container = flag(&token, TokenIsAppContainer);
            info.ui_access = flag(&token, TokenUIAccess);
            info.integrity = integrity(&token);
        }
        // WinTrust and the catalog provider may leave the cursor anywhere.
        info.digest = file.and_then(|mut file| {
            file.rewind().ok()?;
            sha256(file, cancelled)
        });
        info
    }
}

// These three information classes each return exactly one DWORD.
fn flag(token: &Handle, class: TOKEN_INFORMATION_CLASS) -> Option<bool> {
    let mut value = 0u32;
    let mut len = 0;
    let ok = unsafe {
        GetTokenInformation(
            token.0,
            class,
            std::ptr::from_mut(&mut value).cast(),
            4,
            &mut len,
        )
    };
    (ok != 0 && len == 4).then_some(value != 0)
}

fn integrity(token: &Handle) -> Option<&'static str> {
    // The returned label points to a mandatory SID in the same aligned buffer.
    let mut buf = [0usize; 16];
    let mut len = 0;
    let ok = unsafe {
        GetTokenInformation(
            token.0,
            TokenIntegrityLevel,
            buf.as_mut_ptr().cast(),
            std::mem::size_of_val(&buf) as u32,
            &mut len,
        )
    };
    let used = len as usize;
    if ok == 0 || used < size_of::<TOKEN_MANDATORY_LABEL>() || used > std::mem::size_of_val(&buf) {
        return None;
    }
    let base = buf.as_ptr();
    let label = unsafe { &*base.cast::<TOKEN_MANDATORY_LABEL>() };
    let start = (label.Label.Sid as usize).checked_sub(base as usize)?;
    if start < size_of::<TOKEN_MANDATORY_LABEL>() || start.checked_add(12)? > used {
        return None;
    }
    let sid = unsafe { std::slice::from_raw_parts(base.cast::<u8>().add(start), 12) };
    integrity_sid(sid)
}

fn integrity_sid(sid: &[u8]) -> Option<&'static str> {
    // S-1-16-RID, one little-endian subauthority.
    let rid = u32::from_le_bytes(
        sid.strip_prefix(&[1, 1, 0, 0, 0, 0, 0, 16])?
            .try_into()
            .ok()?,
    );
    Some(match rid {
        0..0x1000 => "Untrusted",
        0x1000..0x2000 => "Low",
        0x2000..0x2100 => "Medium",
        0x2100..0x3000 => "Medium plus",
        0x3000..0x4000 => "High",
        0x4000..0x5000 => "System",
        0x5000 => "Protected",
        _ => return None,
    })
}

struct Hash(BCRYPT_HASH_HANDLE);
impl Drop for Hash {
    fn drop(&mut self) {
        unsafe {
            BCryptDestroyHash(self.0);
        }
    }
}

fn sha256(mut file: impl Read, cancelled: impl Fn() -> bool) -> Option<String> {
    use std::fmt::Write;
    let mut raw = null_mut();
    if unsafe {
        BCryptCreateHash(
            BCRYPT_SHA256_ALG_HANDLE,
            &mut raw,
            null_mut(),
            0,
            null(),
            0,
            0,
        )
    } < 0
    {
        return None;
    }
    let hash = Hash(raw);
    let mut block = vec![0u8; 64 * 1024];
    loop {
        if cancelled() {
            return None;
        }
        let n = file.read(&mut block).ok()?;
        if n == 0 {
            break;
        }
        if unsafe { BCryptHashData(hash.0, block.as_ptr(), n as u32, 0) } < 0 {
            return None;
        }
    }
    let mut bytes = [0; 32];
    if unsafe { BCryptFinishHash(hash.0, bytes.as_mut_ptr(), bytes.len() as u32, 0) } < 0 {
        return None;
    }
    let mut hex = String::with_capacity(64);
    for b in bytes {
        write!(hex, "{b:02x}").ok()?;
    }
    Some(hex)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mandatory_labels_require_the_integrity_authority_and_one_rid() {
        let mut sid = [1, 1, 0, 0, 0, 0, 0, 16, 0, 0, 0, 0];
        for (rid, label) in [
            (0, "Untrusted"),
            (0x1000, "Low"),
            (0x2000, "Medium"),
            (0x2100, "Medium plus"),
            (0x3000, "High"),
            (0x4000, "System"),
        ] {
            sid[8..].copy_from_slice(&u32::to_le_bytes(rid));
            assert_eq!(integrity_sid(&sid), Some(label));
        }
        assert_eq!(integrity_sid(&sid[..11]), None);
        sid[7] = 5;
        assert_eq!(integrity_sid(&sid), None);
    }

    #[test]
    fn windows_sha256_matches_standard_vectors_and_stops_on_cancel() {
        assert_eq!(
            sha256(&b"abc"[..], || false).unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        let data = vec![b'a'; 1_000_000];
        assert_eq!(
            sha256(data.as_slice(), || false).unwrap(),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
        );
        let calls = std::cell::Cell::new(0);
        assert!(sha256(data.as_slice(), || {
            calls.set(calls.get() + 1);
            calls.get() > 1
        })
        .is_none());
        assert_eq!(calls.get(), 2);
    }

    #[test]
    fn current_token_and_file_are_independent() {
        let process = open(std::process::id(), 0).unwrap();
        let s = Security::read(&process, None, || false);
        assert!(
            s.integrity.is_some()
                && s.elevated.is_some()
                && s.ui_access.is_some()
                && s.app_container.is_some()
        );
        assert!(s.digest.is_none());
        let mut file = std::fs::File::open(std::env::current_exe().unwrap()).unwrap();
        file.seek(std::io::SeekFrom::End(0)).unwrap();
        let s = Security::read(&process, Some(&file), || false);
        file.rewind().unwrap();
        assert_eq!(s.digest, sha256(&file, || false));
        assert!(s.digest.is_some());
    }
}
