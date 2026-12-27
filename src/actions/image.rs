//! Read version resources from the file at the verified process path on demand.
use super::*;
mod security;
mod signature;
pub use security::Security;
pub use signature::Signature;
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use windows_sys::Win32::{Storage::FileSystem::*, System::SystemInformation::*};

pub struct Info {
    pub path: String,
    pub signature: Signature,
    pub security: Option<Security>,
    pub fields: [(&'static str, String); 10],
}
struct Version(Vec<u32>);
impl Version {
    fn read(path: &str) -> Option<Self> {
        let path: Vec<_> = path.encode_utf16().chain(Some(0)).collect();
        let n = unsafe { GetFileVersionInfoSizeW(path.as_ptr(), null_mut()) };
        if !(1..=4 * 1024 * 1024).contains(&n) {
            return None;
        }
        let mut buf = vec![0u32; (n as usize).div_ceil(4)];
        (unsafe { GetFileVersionInfoW(path.as_ptr(), 0, n, buf.as_mut_ptr().cast()) } != 0)
            .then_some(Self(buf))
    }
    fn value(&self, field: &str, unit: usize) -> Option<&[u16]> {
        let name: Vec<_> = field.encode_utf16().chain(Some(0)).collect();
        let mut len = 0;
        let mut value = null_mut();
        let base = self.0.as_ptr();
        if unsafe { VerQueryValueW(base.cast(), name.as_ptr(), &mut value, &mut len) } == 0 {
            return None;
        }
        // Translation returns bytes. Version strings return UTF-16 code units.
        let bytes = (len as usize).checked_mul(unit)?;
        let offset = (value as usize).checked_sub(base as usize)?;
        if !offset.is_multiple_of(2)
            || !bytes.is_multiple_of(2)
            || offset.checked_add(bytes)? > self.0.len() * 4
        {
            return None;
        }
        Some(unsafe { std::slice::from_raw_parts(base.cast::<u16>().add(offset / 2), bytes / 2) })
    }
    fn field(&self, name: &str) -> Option<String> {
        let translations = self
            .value(r"\VarFileInfo\Translation", 1)
            .unwrap_or_default();
        let fallback = [0x409, 0x4b0];
        for pair in translations
            .as_chunks::<2>()
            .0
            .iter()
            .take(16)
            .chain([&fallback])
        {
            let query = format!(r"\StringFileInfo\{:04x}{:04x}\{name}", pair[0], pair[1]);
            if let Some(raw) = self.value(&query, 2) {
                let end = raw
                    .iter()
                    .take(512)
                    .position(|&x| x == 0)
                    .unwrap_or(raw.len().min(512));
                let text = String::from_utf16_lossy(&raw[..end]);
                let text = text.trim();
                if !text.is_empty() {
                    return Some(text.replace(['\r', '\n', '\t'], " "));
                }
            }
        }
        None
    }
}
pub(crate) fn drive(path: &str) -> Option<[u16; 4]> {
    let b = path.as_bytes();
    if b.len() < 4 || !b[0].is_ascii_alphabetic() || b[1] != b':' || b[2] != b'\\' {
        return None;
    }
    Some([b[0] as u16, 58, 92, 0])
}

pub fn local(path: &str) -> bool {
    drive(path).is_some_and(|d| unsafe { GetDriveTypeW(d.as_ptr()) == 3 })
}

// CompanyName is version text supplied by the file. Only File information
// performs signature verification, and only on explicit request.
pub fn summary(path: &str) -> String {
    let Some(v) = local(path).then(|| Version::read(path)).flatten() else {
        return String::new();
    };
    match (v.field("FileDescription"), v.field("CompanyName")) {
        (Some(d), Some(c)) => format!("{d}    ·    Company: {c}"),
        (None, Some(c)) => format!("Company: {c}"),
        (d, None) => d.unwrap_or_default(),
    }
}

pub fn lookup(field: crate::model::FileField, keys: Vec<Key>) -> Vec<(Key, String)> {
    use crate::model::FileField::*;
    // Limit both work and path sharing to one small batch. A path is
    // resolved separately for each verified process instance.
    let mut cache: Vec<(String, String)> = Vec::new();
    keys.into_iter()
        .map(|key| {
            let value = path(key).ok().map(|path| {
                if field == Path {
                    return path.to_lowercase();
                }
                if let Some((_, value)) = cache.iter().find(|(p, _)| p == &path) {
                    return value.clone();
                }
                let name = if field == Company {
                    "CompanyName"
                } else {
                    "FileDescription"
                };
                let value = local(&path)
                    .then(|| Version::read(&path))
                    .flatten()
                    .and_then(|v| v.field(name))
                    .unwrap_or_default()
                    .to_lowercase();
                cache.push((path, value.clone()));
                value
            });
            (key, value.unwrap_or_default())
        })
        .collect()
}

fn architecture(handle: &Handle) -> &'static str {
    let (mut guest, mut host) = (0, 0);
    if unsafe { IsWow64Process2(handle.0, &mut guest, &mut host) } == 0 {
        return "—";
    }
    match if guest == IMAGE_FILE_MACHINE_UNKNOWN {
        host
    } else {
        guest
    } {
        IMAGE_FILE_MACHINE_AMD64 => "x64",
        IMAGE_FILE_MACHINE_I386 => "x86",
        IMAGE_FILE_MACHINE_ARM64 => "ARM64",
        IMAGE_FILE_MACHINE_ARMNT => "ARM",
        _ => "—",
    }
}
pub fn inspect(key: Key, security: bool, cancelled: impl Fn() -> bool) -> Result<Box<Info>> {
    let process = verified(key, 0)?;
    let path = path(key)?;
    // Hold a read handle that denies writes and deletion during verification.
    // Still show available metadata when sharing or permissions prevent this.
    let file = std::fs::File::options()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .open(&path)
        .ok();
    let version = Version::read(&path);
    let metadata = file
        .as_ref()
        .and_then(|f| f.metadata().ok())
        .or_else(|| std::fs::metadata(&path).ok());
    let signature = file
        .as_ref()
        .map_or(Signature::Unavailable, |f| signature::check(&path, f));
    let security = security.then(|| Security::read(&process, file.as_ref(), cancelled));
    let field = |key| {
        version
            .as_ref()
            .and_then(|v| v.field(key))
            .unwrap_or_else(|| "—".into())
    };
    let size = metadata
        .as_ref()
        .map_or_else(|| "—".into(), |m| format!("{} bytes", m.len()));
    let modified = metadata
        .as_ref()
        .map_or_else(|| "—".into(), |m| started(m.last_write_time()));
    Ok(Box::new(Info {
        path,
        signature,
        security,
        fields: [
            ("Description", field("FileDescription")),
            ("File version", field("FileVersion")),
            ("Product", field("ProductName")),
            ("Product version", field("ProductVersion")),
            ("Company", field("CompanyName")),
            ("Architecture", architecture(&process).into()),
            ("Original name", field("OriginalFilename")),
            ("File size", size),
            ("Modified", modified),
            ("Process started", started(key.born)),
        ],
    }))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn read_system_version_and_verify_identity() {
        let path = std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap())
            .join("System32")
            .join("kernel32.dll");
        let v = Version::read(path.to_str().unwrap()).unwrap();
        assert!(v.field("FileVersion").is_some());
        assert!(v.field("PulseMissingField").is_none());
        let pid = std::process::id();
        let born = times(&open(pid, 0).unwrap()).unwrap().0;
        let data = inspect(Key { pid, born }, false, || {
            panic!("ordinary details must not hash")
        })
        .unwrap();
        assert!(data.security.is_none());
        assert!(!data.path.is_empty());
        assert!(inspect(
            Key {
                pid,
                born: born + 1
            },
            true,
            || false
        )
        .is_err());
    }
}
