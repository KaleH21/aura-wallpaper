use crate::error::Result;
use winreg::{
    enums::{HKEY_CURRENT_USER, KEY_SET_VALUE},
    RegKey,
};

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const ENTRY: &str = "AuraWallpaper";

pub fn enabled() -> Result<bool> {
    let current = RegKey::predef(HKEY_CURRENT_USER);
    match current
        .open_subkey(RUN)
        .and_then(|key| key.get_value::<String, _>(ENTRY))
    {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.into()),
    }
}

pub fn set(enabled: bool) -> Result<()> {
    let current = RegKey::predef(HKEY_CURRENT_USER);
    if enabled {
        let target = std::env::current_exe()?;
        let command = format!("\"{}\" --background", target.display());
        let (key, _) = current.create_subkey(RUN)?;
        key.set_value(ENTRY, &command)?;
    } else {
        let result = current
            .open_subkey_with_flags(RUN, KEY_SET_VALUE)
            .and_then(|key| key.delete_value(ENTRY));
        if let Err(error) = result {
            if error.kind() != std::io::ErrorKind::NotFound {
                return Err(error.into());
            }
        }
    }
    Ok(())
}
