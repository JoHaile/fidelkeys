//! "Start with Windows": one value under the current user's Run key.
//!
//! FidelKeys only ever touches
//! `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, value `FidelKeys`,
//! which needs no administrator rights and is easy to remove. Nothing is
//! written unless the user turns the switch on in the control panel.

use windows::core::PCWSTR;
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, WIN32_ERROR};
use windows::Win32::System::LibraryLoader::GetModuleFileNameW;
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_SET_VALUE, REG_OPTION_NON_VOLATILE, REG_SZ,
};

use super::{pcwstr, wide};

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const VALUE_NAME: &str = "FidelKeys";

fn error_text(code: WIN32_ERROR) -> String {
    format!("Windows error {} (0x{:08X})", code.0, code.0)
}

/// The full path of the running FidelKeys executable.
fn exe_path() -> Result<String, String> {
    let mut buffer = vec![0u16; 32_768];
    let len = unsafe { GetModuleFileNameW(None, &mut buffer) } as usize;
    if len == 0 || len >= buffer.len() {
        return Err("Could not find the FidelKeys executable path.".to_string());
    }
    Ok(String::from_utf16_lossy(&buffer[..len]))
}

/// The exact Run value written for an executable path: quoted, so a path with
/// spaces in it starts correctly.
pub fn run_value(exe: &str) -> String {
    format!("\"{}\"", exe.replace('"', ""))
}

/// Turn the startup entry on or off.
pub fn set_enabled(enabled: bool) -> Result<(), String> {
    let key_name = wide(RUN_KEY);
    let value_name = wide(VALUE_NAME);

    if enabled {
        let exe = exe_path()?;
        let command = run_value(&exe);
        // REG_SZ payload: UTF-16 little-endian, including the terminating NUL.
        let data: Vec<u8> = command
            .encode_utf16()
            .chain(std::iter::once(0))
            .flat_map(u16::to_le_bytes)
            .collect();
        let mut key = HKEY::default();
        let result = unsafe {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                pcwstr(&key_name),
                0,
                PCWSTR::null(),
                REG_OPTION_NON_VOLATILE,
                KEY_SET_VALUE,
                None,
                &mut key,
                None,
            )
        };
        if result != ERROR_SUCCESS {
            return Err(error_text(result));
        }
        let result =
            unsafe { RegSetValueExW(key, pcwstr(&value_name), 0, REG_SZ, Some(&data)) };
        unsafe {
            let _ = RegCloseKey(key);
        }
        if result != ERROR_SUCCESS {
            return Err(error_text(result));
        }
        return Ok(());
    }

    // Turning it off: the key may not exist yet, and the value may be absent.
    let mut key = HKEY::default();
    let result = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            pcwstr(&key_name),
            0,
            KEY_SET_VALUE,
            &mut key,
        )
    };
    if result == ERROR_FILE_NOT_FOUND {
        return Ok(());
    }
    if result != ERROR_SUCCESS {
        return Err(error_text(result));
    }
    let result = unsafe { RegDeleteValueW(key, pcwstr(&value_name)) };
    unsafe {
        let _ = RegCloseKey(key);
    }
    if result == ERROR_SUCCESS || result == ERROR_FILE_NOT_FOUND {
        Ok(())
    } else {
        Err(error_text(result))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_value_quotes_the_path() {
        assert_eq!(
            run_value(r"C:\Program Files\FidelKeys\FidelKeys.exe"),
            "\"C:\\Program Files\\FidelKeys\\FidelKeys.exe\""
        );
        // Stray quotes can never break out of the quoted command line.
        assert_eq!(run_value("C:\\bad\"path.exe"), "\"C:\\badpath.exe\"");
    }
}
