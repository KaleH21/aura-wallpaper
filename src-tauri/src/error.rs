use serde::Serialize;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("This file is unsupported or exceeds the size limit.")]
    InvalidMedia,
    #[error("The requested item could not be found.")]
    NotFound,
    #[error("The supplied value is invalid.")]
    InvalidInput,
    #[error("The Windows desktop operation failed.")]
    Windows(#[from] windows::core::Error),
    #[error("The local library database could not complete the operation.")]
    Database(#[from] rusqlite::Error),
    #[error("The file operation could not be completed.")]
    Io(#[from] std::io::Error),
    #[error("The image could not be decoded.")]
    Image(#[from] image::ImageError),
    #[error("A background operation could not complete.")]
    Internal,
    #[error("{0}.exe is missing. Reinstall AuraWallpaper from the Windows package, then retry.")]
    MissingMediaTool(&'static str),
    #[error("The required system tool is unavailable.")]
    MissingTool,
    #[error("The download did not complete.")]
    Transfer,
    #[error("The media tool could not process this file.")]
    MediaTool,
    #[error("Explorer did not expose a compatible desktop surface. A static image was applied.")]
    DesktopUnavailable,
    #[error("Windows could not set the lock screen picture.")]
    LockScreen(#[source] windows::core::Error),
}

impl Serialize for Error {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let code = match self {
            Self::InvalidMedia => "INVALID_MEDIA",
            Self::NotFound => "NOT_FOUND",
            Self::InvalidInput => "INVALID_INPUT",
            Self::Windows(_) => "WINDOWS",
            Self::Database(_) => "DATABASE",
            Self::Io(_) => "IO",
            Self::Image(_) => "IMAGE",
            Self::Internal => "INTERNAL",
            Self::MissingTool => "MISSING_TOOL",
            Self::MissingMediaTool(_) => "MISSING_MEDIA_TOOL",
            Self::Transfer => "TRANSFER",
            Self::MediaTool => "MEDIA_TOOL",
            Self::DesktopUnavailable => "DESKTOP_UNAVAILABLE",
            Self::LockScreen(_) => "LOCK_SCREEN",
        };
        #[derive(Serialize)]
        struct Response<'a> {
            code: &'a str,
            message: String,
        }
        Response {
            code,
            message: self.to_string(),
        }
        .serialize(serializer)
    }
}

pub type Result<T> = std::result::Result<T, Error>;
