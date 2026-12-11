use crate::error::{Error, Result};
use std::path::Path;
use windows::{
    core::HSTRING,
    Storage::StorageFile,
    System::UserProfile::LockScreen,
    Win32::System::WinRT::{RoInitialize, RoUninitialize, RO_INIT_MULTITHREADED},
};

struct Apartment;

impl Drop for Apartment {
    fn drop(&mut self) {
        // This guard is dropped on the blocking worker that initialized WinRT.
        unsafe { RoUninitialize() };
    }
}

pub fn apply(picture: &Path) -> Result<()> {
    // WinRT is initialized on a blocking worker so waiting for Windows cannot stall the UI.
    unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.map_err(Error::LockScreen)?;
    let _apartment = Apartment;
    let file = StorageFile::GetFileFromPathAsync(&HSTRING::from(picture.as_os_str()))
        .and_then(|operation| operation.get())
        .map_err(Error::LockScreen)?;
    LockScreen::SetImageFileAsync(&file)
        .and_then(|action| action.get())
        .map_err(Error::LockScreen)
}
