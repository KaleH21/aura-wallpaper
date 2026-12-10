use crate::{
    error::{Error, Result},
    library::Library,
};
use rusqlite::{params, OptionalExtension, Row};
use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{Manager, State, Url, WebviewWindow};
use webview2_com::{
    CoTaskMemPWSTR,
    Microsoft::Web::WebView2::Win32::{
        ICoreWebView2_22, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT,
        COREWEBVIEW2_WEB_RESOURCE_REQUEST_SOURCE_KINDS_DOCUMENT,
    },
    WebResourceRequestedEventHandler,
};
use windows_core::{w, Interface, PWSTR};

const HOST: &str = "www.youtube.com";
const LIMIT: usize = 200;

#[derive(Default)]
pub struct EmbedReady(AtomicBool);

#[tauri::command]
pub fn youtube_embed_ready(ready: State<'_, EmbedReady>) -> bool {
    ready.0.load(Ordering::Acquire)
}

pub fn attach_identity(window: &WebviewWindow) {
    let app = window.app_handle().clone();
    app.state::<EmbedReady>().0.store(false, Ordering::Release);
    let referer = format!("https://{}/", app.config().identifier);
    let _ = window.with_webview(move |view| {
        // Tauri provides a live WebView2 controller on its owning UI thread. The handler
        // lives with that WebView and changes only the initial YouTube embed document header.
        let registered = unsafe {
            (|| -> windows_core::Result<()> {
                let core = view.controller().CoreWebView2()?;
                core.cast::<ICoreWebView2_22>()?
                    .AddWebResourceRequestedFilterWithRequestSourceKinds(
                        w!("https://www.youtube.com/embed*"),
                        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT,
                        COREWEBVIEW2_WEB_RESOURCE_REQUEST_SOURCE_KINDS_DOCUMENT,
                    )?;
                let handler = WebResourceRequestedEventHandler::create(Box::new(move |_, args| {
                    let Some(args) = args else {
                        return Ok(());
                    };
                    let request = args.Request()?;
                    let mut uri = PWSTR::null();
                    request.Uri(&mut uri)?;
                    let uri = CoTaskMemPWSTR::from(uri).to_string();
                    if Url::parse(&uri).is_ok_and(|url| {
                        url.scheme() == "https"
                            && url.host_str() == Some(HOST)
                            && url.port().is_none()
                            && (url.path() == "/embed" || url.path().starts_with("/embed/"))
                    }) {
                        let value = CoTaskMemPWSTR::from(referer.as_str());
                        request
                            .Headers()?
                            .SetHeader(w!("Referer"), *value.as_ref().as_pcwstr())?;
                    }
                    Ok(())
                }));
                let mut token = 0;
                core.add_WebResourceRequested(&handler, &mut token)
            })()
        };
        app.state::<EmbedReady>()
            .0
            .store(registered.is_ok(), Ordering::Release);
    });
}

#[derive(Debug, PartialEq, Eq)]
struct Target {
    kind: &'static str,
    id: String,
}

fn youtube_id(value: &str, range: std::ops::RangeInclusive<usize>) -> bool {
    range.contains(&value.len())
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

fn parse(input: &str) -> Result<Target> {
    let input = input.trim();
    if input.len() > 2048 {
        return Err(Error::InvalidInput);
    }
    let url = Url::parse(input).map_err(|_| Error::InvalidInput)?;
    if url.scheme() != "https"
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err(Error::InvalidInput);
    }
    let path = url.path().trim_end_matches('/');
    let param = |name| {
        url.query_pairs()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.into_owned())
    };
    let video = match url.host_str() {
        Some("youtu.be") => Some(path.trim_start_matches('/').to_owned()),
        Some(HOST | "youtube.com" | "m.youtube.com" | "music.youtube.com") => match path {
            "/watch" => param("v"),
            "/playlist" | "/embed" | "/embed/videoseries" => None,
            _ => Some(
                path.strip_prefix("/shorts/")
                    .or_else(|| path.strip_prefix("/live/"))
                    .or_else(|| path.strip_prefix("/embed/"))
                    .ok_or(Error::InvalidInput)?
                    .to_owned(),
            ),
        },
        _ => return Err(Error::InvalidInput),
    };
    if let Some(id) = param("list").filter(|id| youtube_id(id, 2..=128)) {
        return Ok(Target {
            kind: "playlist",
            id,
        });
    }
    let id = video
        .filter(|id| youtube_id(id, 11..=11))
        .ok_or(Error::InvalidInput)?;
    Ok(Target { kind: "video", id })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Link {
    id: i64,
    kind: String,
    name: String,
    youtube_id: String,
    embed_url: String,
}

fn link(row: &Row<'_>) -> rusqlite::Result<Link> {
    let kind: String = row.get(1)?;
    let youtube_id: String = row.get(2)?;
    let embed_url = if kind == "playlist" {
        format!("https://{HOST}/embed?listType=playlist&list={youtube_id}")
    } else {
        format!("https://{HOST}/embed/{youtube_id}")
    };
    Ok(Link {
        id: row.get(0)?,
        kind,
        name: row.get(3)?,
        youtube_id,
        embed_url,
    })
}

const SELECT: &str = "SELECT id,kind,youtube_id,name FROM youtube_links";

#[tauri::command]
pub fn youtube_links(library: State<'_, Library>) -> Result<Vec<Link>> {
    let db = library.connection()?;
    let mut statement = db.prepare(&format!("{SELECT} ORDER BY id DESC LIMIT ?1"))?;
    let rows = statement.query_map([LIMIT], link)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

#[tauri::command]
pub fn save_youtube_link(library: State<'_, Library>, url: String, name: String) -> Result<Link> {
    let target = parse(&url)?;
    let name = name.trim();
    if name.chars().count() > 80 {
        return Err(Error::InvalidInput);
    }
    let db = library.connection()?;
    let select = format!("{SELECT} WHERE kind=?1 AND youtube_id=?2");
    let args = params![target.kind, target.id];
    if let Some(saved) = db.query_row(&select, args, link).optional()? {
        return Ok(saved);
    }
    let count: usize = db.query_row("SELECT COUNT(*) FROM youtube_links", [], |row| row.get(0))?;
    if count >= LIMIT {
        return Err(Error::InvalidInput);
    }
    db.execute(
        "INSERT INTO youtube_links(kind,youtube_id,name) VALUES(?1,?2,?3)",
        params![target.kind, target.id, name],
    )?;
    Ok(db.query_row(&select, args, link)?)
}

#[tauri::command]
pub fn remove_youtube_link(library: State<'_, Library>, id: i64) -> Result<()> {
    library
        .connection()?
        .execute("DELETE FROM youtube_links WHERE id=?1", [id])?;
    Ok(())
}

#[tauri::command]
pub fn open_youtube_link(library: State<'_, Library>, id: i64) -> Result<()> {
    let item = library
        .connection()?
        .query_row(&format!("{SELECT} WHERE id=?1"), [id], link)
        .optional()?
        .ok_or(Error::NotFound)?;
    let (path, range) = if item.kind == "playlist" {
        ("playlist?list=", 2..=128)
    } else {
        ("watch?v=", 11..=11)
    };
    if !youtube_id(&item.youtube_id, range) {
        return Err(Error::InvalidInput);
    }
    crate::discover::open_in_browser(&format!("https://{HOST}/{path}{}", item.youtube_id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_youtube_video_and_playlist_links() -> Result<()> {
        for url in [
            "https://youtu.be/M7lc1UVf-VE?si=ignored",
            "https://www.youtube.com/watch?v=M7lc1UVf-VE",
            "https://www.youtube.com/shorts/M7lc1UVf-VE",
        ] {
            assert_eq!(
                parse(url)?,
                Target {
                    kind: "video",
                    id: "M7lc1UVf-VE".into()
                }
            );
        }
        for url in [
            "https://www.youtube.com/watch?v=M7lc1UVf-VE&list=PLExample_1",
            "https://music.youtube.com/playlist?list=PLExample_1",
        ] {
            assert_eq!(
                parse(url)?,
                Target {
                    kind: "playlist",
                    id: "PLExample_1".into()
                }
            );
        }
        Ok(())
    }

    #[test]
    fn rejects_other_origins_and_unsafe_or_malformed_links() {
        for url in [
            "https://youtube.com.example.org/watch?v=M7lc1UVf-VE",
            "https://youtube.com@other.test/watch?v=M7lc1UVf-VE",
            "https://user@youtube.com/watch?v=M7lc1UVf-VE",
            "https://youtube.com:9443/watch?v=M7lc1UVf-VE",
            "http://youtu.be/M7lc1UVf-VE",
            "https://www.youtube.com/redirect?list=PLExample_1",
            "https://youtu.be/M7lc1UVf%2FVE",
            "https://youtube.com/playlist?list=PL+Example",
        ] {
            assert!(parse(url).is_err(), "unexpected link {url}");
        }
    }
}
