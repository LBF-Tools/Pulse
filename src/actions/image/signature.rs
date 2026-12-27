//! Embedded Authenticode and the local Windows SHA-256 catalog. Never infer a signer from version resources.
use std::{fs::File, mem::size_of, os::windows::io::AsRawHandle, ptr::null};
use windows_sys::Win32::{
    Foundation::*,
    Security::{Cryptography::*, WinTrust::*},
};

#[derive(Debug, PartialEq)]
pub enum Signature {
    Verified(Option<String>),
    Catalog(Option<String>),
    CatalogError(u32),
    Missing,
    Failed(i32),
    Unavailable,
}

impl Signature {
    pub fn label(&self) -> String {
        match self {
            Self::Verified(Some(name)) => format!("Verified   ·   {name}"),
            Self::Verified(None) => "Verified   ·   Signer name unavailable".into(),
            Self::Catalog(Some(name)) => format!("Verified   ·   {name}   ·   Windows catalog"),
            Self::Catalog(None) => "Verified   ·   Windows catalog".into(),
            Self::CatalogError(code) => format!("Catalog check unavailable   ·   0x{code:08X}"),
            Self::Missing => "No embedded or local SHA-256 catalog signature found".into(),
            Self::Unavailable => "Could not open file for verification".into(),
            Self::Failed(code) => {
                let reason = match *code {
                    TRUST_E_BAD_DIGEST => "Signature mismatch",
                    CERT_E_EXPIRED => "Certificate outside its validity period",
                    CERT_E_REVOKED => "Certificate revoked",
                    TRUST_E_EXPLICIT_DISTRUST | CERT_E_UNTRUSTEDROOT => "Certificate not trusted",
                    _ => "Verification failed",
                };
                format!("{reason}   ·   0x{code:08X}")
            }
        }
    }
}

// The provider owns these pointers until WTD_STATEACTION_CLOSE. Copy only
// the leaf signer's display name and only after the policy returned success.
unsafe fn signer(state: HANDLE) -> Option<String> {
    if state.is_null() {
        return None;
    }
    let provider = WTHelperProvDataFromStateData(state);
    if provider.is_null() {
        return None;
    }
    let chain = WTHelperGetProvSignerFromChain(provider, 0, 0, 0);
    if chain.is_null() {
        return None;
    }
    let cert = WTHelperGetProvCertFromChain(chain, 0).as_ref()?.pCert;
    if cert.is_null() {
        return None;
    }
    let mut name = [0; 512];
    let len = CertGetNameStringW(
        cert,
        CERT_NAME_SIMPLE_DISPLAY_TYPE,
        0,
        null(),
        name.as_mut_ptr(),
        name.len() as u32,
    ) as usize;
    if !(2..name.len()).contains(&len) {
        return None;
    }
    Some(String::from_utf16_lossy(&name[..len - 1]).replace(['\r', '\n', '\t'], " "))
}

pub fn check(path: &str, file: &File) -> Signature {
    let path: Vec<_> = path.encode_utf16().chain(Some(0)).collect();
    let mut info = WINTRUST_FILE_INFO {
        cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: path.as_ptr(),
        hFile: file.as_raw_handle(),
        ..Default::default()
    };
    // An invalid embedded signature must never be overridden by a catalog.
    let result = unsafe { verify(WTD_CHOICE_FILE, WINTRUST_DATA_0 { pFile: &mut info }) };
    if result != Signature::Missing {
        return result;
    }
    catalog(&path, file).unwrap_or_else(Signature::CatalogError)
}

fn catalog(path: &[u16], file: &File) -> Result<Signature, u32> {
    use windows_sys::Win32::Security::Cryptography::Catalog::*;
    struct Context {
        admin: isize,
        entry: isize,
    }
    impl Drop for Context {
        fn drop(&mut self) {
            unsafe {
                if self.entry != 0 {
                    CryptCATAdminReleaseCatalogContext(self.admin, self.entry, 0);
                }
                CryptCATAdminReleaseContext(self.admin, 0);
            }
        }
    }
    unsafe {
        let mut admin = 0;
        if CryptCATAdminAcquireContext2(&mut admin, null(), BCRYPT_SHA256_ALGORITHM, null(), 0) == 0
        {
            return Err(GetLastError());
        }
        let mut ctx = Context { admin, entry: 0 };
        let mut digest = [0u8; 32];
        let mut n = digest.len() as u32;
        if CryptCATAdminCalcHashFromFileHandle2(
            admin,
            file.as_raw_handle(),
            &mut n,
            digest.as_mut_ptr(),
            0,
        ) == 0
        {
            return Err(GetLastError());
        }
        if n as usize != digest.len() {
            return Err(ERROR_INVALID_DATA);
        }
        SetLastError(ERROR_SUCCESS);
        ctx.entry =
            CryptCATAdminEnumCatalogFromHash(admin, digest.as_ptr(), n, 0, std::ptr::null_mut());
        if ctx.entry == 0 {
            return match GetLastError() {
                ERROR_SUCCESS | ERROR_NOT_FOUND => Ok(Signature::Missing),
                code => Err(code),
            };
        }
        let mut entry = CATALOG_INFO {
            cbStruct: size_of::<CATALOG_INFO>() as u32,
            ..Default::default()
        };
        if CryptCATCatalogInfoFromContext(ctx.entry, &mut entry, 0) == 0 {
            return Err(GetLastError());
        }
        if !entry.wszCatalogFile.contains(&0) {
            return Err(ERROR_INVALID_DATA);
        }
        // Catalog member tags are the uppercase hex representation supplied
        // to the Windows trust provider together with this same file handle.
        let mut tag = [0u16; 65];
        let digits = b"0123456789ABCDEF";
        for (pair, b) in tag.as_chunks_mut::<2>().0.iter_mut().zip(digest) {
            pair[0] = digits[(b >> 4) as usize] as u16;
            pair[1] = digits[(b & 15) as usize] as u16;
        }
        let mut info = WINTRUST_CATALOG_INFO {
            cbStruct: size_of::<WINTRUST_CATALOG_INFO>() as u32,
            pcwszCatalogFilePath: entry.wszCatalogFile.as_ptr(),
            pcwszMemberTag: tag.as_ptr(),
            pcwszMemberFilePath: path.as_ptr(),
            hMemberFile: file.as_raw_handle(),
            pbCalculatedFileHash: digest.as_mut_ptr(),
            cbCalculatedFileHash: n,
            hCatAdmin: admin,
            ..Default::default()
        };
        Ok(
            match verify(
                WTD_CHOICE_CATALOG,
                WINTRUST_DATA_0 {
                    pCatalog: &mut info,
                },
            ) {
                Signature::Verified(name) => Signature::Catalog(name),
                Signature::Missing => Signature::Failed(TRUST_E_NOSIGNATURE),
                other => other,
            },
        )
    }
}

// The caller keeps the selected union member and its buffers alive through close.
unsafe fn verify(choice: u32, subject: WINTRUST_DATA_0) -> Signature {
    let mut data = WINTRUST_DATA {
        cbStruct: size_of::<WINTRUST_DATA>() as u32,
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: WTD_REVOKE_NONE,
        dwUnionChoice: choice,
        Anonymous: subject,
        dwStateAction: WTD_STATEACTION_VERIFY,
        dwProvFlags: WTD_CACHE_ONLY_URL_RETRIEVAL | WTD_REVOCATION_CHECK_NONE,
        ..Default::default()
    };
    let mut policy = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    unsafe {
        let status = WinVerifyTrust(
            INVALID_HANDLE_VALUE,
            &mut policy,
            std::ptr::from_mut(&mut data).cast(),
        );
        let result = match status {
            0 => Signature::Verified(signer(data.hWVTStateData)),
            TRUST_E_NOSIGNATURE => Signature::Missing,
            code => Signature::Failed(code),
        };
        data.dwStateAction = WTD_STATEACTION_CLOSE;
        WinVerifyTrust(
            INVALID_HANDLE_VALUE,
            &mut policy,
            std::ptr::from_mut(&mut data).cast(),
        );
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unsigned_test_executable_has_no_signer() {
        let path = std::env::current_exe().unwrap();
        let file = File::open(&path).unwrap();
        assert_eq!(check(path.to_str().unwrap(), &file), Signature::Missing);
        assert!(Signature::Failed(TRUST_E_BAD_DIGEST)
            .label()
            .contains("0x80096010"));
    }

    #[test]
    #[ignore = "requires a locally installed Windows catalog"]
    fn verify_local_catalog() {
        let system =
            std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("System32");
        for name in [
            r"WindowsPowerShell\v1.0\powershell.exe",
            "cmd.exe",
            "where.exe",
            "whoami.exe",
        ] {
            let path = system.join(name);
            let Ok(file) = File::open(&path) else {
                continue;
            };
            let result = check(path.to_str().unwrap(), &file);
            eprintln!("{name}  {result:?}");
            if matches!(result, Signature::Catalog(Some(ref s)) if s.contains("Microsoft")) {
                return;
            }
        }
        panic!("No trusted local Windows catalog signature found");
    }

    #[test]
    #[ignore = "requires a locally trusted Microsoft embedded signature"]
    fn verify_local_windows_binary() {
        let system =
            std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("System32");
        for name in [
            "ntdll.dll",
            "kernel32.dll",
            "wintrust.dll",
            r"WindowsPowerShell\v1.0\powershell.exe",
        ] {
            let path = system.join(name);
            let Ok(file) = File::open(&path) else {
                continue;
            };
            let result = check(path.to_str().unwrap(), &file);
            eprintln!("{name}  {result:?}");
            if matches!(result, Signature::Verified(Some(ref s)) if s.contains("Microsoft")) {
                return;
            }
        }
        panic!("No trusted Microsoft embedded signature found")
    }
}
