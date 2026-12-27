use crate::{
    collect::{times, Handle},
    model::Key,
};
use std::{mem::size_of, path::Path, ptr::null};
use windows_sys::Win32::{
    Foundation::GetLastError,
    System::{
        SystemInformation::{GetSystemDirectoryW, GetWindowsDirectoryW},
        Threading::*,
    },
};

pub struct Launch {
    pub program: String,
    pub args: String,
    pub folder: String,
}

pub type Outcome = Result<Key, &'static str>;

fn unquote(value: &str) -> &str {
    let value = value.trim();
    value
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .unwrap_or(value)
}

fn system_program(name: &str) -> Result<String, &'static str> {
    // Resolve short names in Windows itself, never relative to Pulse or the supplied working directory.
    let mut buffer = vec![0u16; 32768];
    for locate in [GetSystemDirectoryW, GetWindowsDirectoryW] {
        let n = unsafe { locate(buffer.as_mut_ptr(), buffer.len() as u32) } as usize;
        if n == 0 || n >= buffer.len() {
            continue;
        }
        let dir = String::from_utf16_lossy(&buffer[..n]);
        let path = Path::new(&dir).join(name);
        if path.is_file() {
            return Ok(path.to_string_lossy().into_owned());
        }
    }
    Err("Windows tool not found. Browse to the program’s .exe file.")
}

impl Launch {
    fn prepare(&self) -> Result<(String, String, String), &'static str> {
        if [&self.program, &self.folder, &self.args]
            .iter()
            .any(|s| s.contains(['\0', '\r', '\n']))
        {
            return Err("Each field must fit on a single line.");
        }
        let name = unquote(&self.program);
        let folder = unquote(&self.folder);
        if name.is_empty() || name.contains('"') {
            return Err("Enter a program path. Put any arguments in the next field.");
        }
        let path = Path::new(name);
        let system = !name.contains(['\\', '/', ':']);
        if !system && !path.is_absolute() {
            return Err("Enter a full program path or a Windows tool name.");
        }
        let program = if system && path.extension().is_none() {
            if name.contains(' ') {
                return Err("Use the Arguments field for options.");
            }
            system_program(&format!("{name}.exe"))?
        } else if !path
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("exe"))
        {
            return Err("Choose an executable (.exe) file.");
        } else if system {
            system_program(name)?
        } else {
            name.to_owned()
        };
        let folder = if folder.is_empty() {
            Path::new(&program)
                .parent()
                .and_then(Path::to_str)
                .ok_or("Program folder unavailable.")?
        } else {
            if folder.contains('"') || !Path::new(folder).is_absolute() {
                return Err("Start in must be a full folder path.");
            }
            folder
        };
        let mut line = format!("\"{program}\"");
        if !self.args.is_empty() {
            line.push(' ');
            line.push_str(&self.args);
        }
        if line.encode_utf16().count() >= 32767 {
            return Err("The program path and arguments are too long.");
        }
        Ok((program.clone(), line, folder.to_owned()))
    }

    pub fn start(self) -> Outcome {
        let (program, line, folder) = self.prepare()?;
        let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
        let startup = STARTUPINFOW {
            cb: size_of::<STARTUPINFOW>() as u32,
            ..Default::default()
        };
        let mut process = PROCESS_INFORMATION::default();
        // Pass a separate application name. The chosen executable interprets
        // its own arguments. No shell, elevation request or handle inheritance.
        unsafe {
            if CreateProcessW(
                wide(&program).as_ptr(),
                wide(&line).as_mut_ptr(),
                null(),
                null(),
                0,
                0,
                null(),
                wide(&folder).as_ptr(),
                &startup,
                &mut process,
            ) == 0
            {
                return Err(match GetLastError() {
                    2 | 3 => "Program or folder not found. Check both paths.",
                    5 => "Windows denied access to the program or folder.",
                    193 | 216 => "This executable cannot run on this version of Windows.",
                    267 => "Start in must point to an existing folder.",
                    740 => "This program requires elevation. Pulse did not start it.",
                    _ => "Windows could not start this program. Check the path and permissions.",
                });
            }
        }
        let child = Handle(process.hProcess);
        let _thread = Handle(process.hThread);
        Ok(Key {
            pid: process.dwProcessId,
            born: times(&child).map_or(0, |t| t.0),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn task(program: &str) -> Launch {
        Launch {
            program: program.to_owned(),
            args: String::new(),
            folder: String::new(),
        }
    }
    #[test]
    fn separate_quoted_program_and_preserve_arguments() {
        let mut t = task(r#""C:\My Tools\Sample Ω.exe""#);
        t.args = r#"--name "two words" & 42"#.into();
        let (path, line, dir) = t.prepare().unwrap();
        assert_eq!(path, r"C:\My Tools\Sample Ω.exe");
        assert_eq!(
            line,
            r#""C:\My Tools\Sample Ω.exe" --name "two words" & 42"#
        );
        assert_eq!(dir, r"C:\My Tools");
        t.folder = r#""D:\Project data""#.into();
        assert_eq!(t.prepare().unwrap().2, r"D:\Project data");
    }
    #[test]
    fn reject_ambiguous_names_and_non_executables() {
        for value in [
            "",
            r"sub\test.exe",
            r"C:test.exe",
            r"C:\a.cmd",
            r"C:\a.exe /test",
            r#""C:\a.exe" b.exe"#,
            "name\n.exe",
            "test.bat",
            "test.exe\0",
        ] {
            assert!(task(value).prepare().is_err(), "{value}");
        }
        let mut t = task(r"C:\a.exe");
        t.folder = "relative".into();
        assert!(t.prepare().is_err());
        t.folder.clear();
        t.args = "😀".repeat(16384);
        assert!(t.prepare().is_err());
    }
    #[test]
    fn windows_tools_resolve_to_absolute_paths() {
        let (a, _, _) = task("cmd").prepare().unwrap();
        let (b, _, _) = task("cmd.exe").prepare().unwrap();
        assert_eq!(a, b);
        assert!(Path::new(&a).is_absolute());
    }
}
