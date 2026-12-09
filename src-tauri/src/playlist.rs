use crate::{
    error::{Error, Result},
    library::Library,
};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Playlist {
    pub id: i64,
    pub name: String,
    pub shuffle: bool,
    pub repeat: bool,
    pub interval_seconds: u32,
    pub enabled: bool,
    pub items: Vec<i64>,
}

pub fn list(library: &Library) -> Result<Vec<Playlist>> {
    let db = library.connection()?;
    let mut statement = db.prepare(
        "SELECT id,name,shuffle,repeat,interval_seconds,enabled FROM playlists ORDER BY id",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(Playlist {
            id: row.get(0)?,
            name: row.get(1)?,
            shuffle: row.get(2)?,
            repeat: row.get(3)?,
            interval_seconds: row.get(4)?,
            enabled: row.get(5)?,
            items: Vec::new(),
        })
    })?;
    let mut result = rows.collect::<rusqlite::Result<Vec<_>>>()?;
    let mut items = db.prepare(
        "SELECT wallpaper_id FROM playlist_items WHERE playlist_id=?1 ORDER BY position",
    )?;
    for playlist in &mut result {
        playlist.items = items
            .query_map([playlist.id], |row| row.get(0))?
            .collect::<rusqlite::Result<_>>()?;
    }
    Ok(result)
}

pub fn save(library: &Library, playlist: Playlist) -> Result<i64> {
    let label = playlist.name.trim();
    if label.is_empty()
        || label.len() > 160
        || playlist.items.len() > 500
        || (playlist.enabled && playlist.items.is_empty())
        || !matches!(playlist.interval_seconds, 300 | 900 | 1800 | 3600 | 86400)
    {
        return Err(Error::InvalidInput);
    }
    let mut db = library.connection()?;
    let tx = db.transaction()?;
    if playlist.enabled {
        tx.execute("UPDATE playlists SET enabled=0 WHERE id<>?1", [playlist.id])?;
    }
    let id = if playlist.id == 0 {
        tx.execute("INSERT INTO playlists(name,shuffle,repeat,interval_seconds,enabled) VALUES(?1,?2,?3,?4,?5)",
            params![label,playlist.shuffle,playlist.repeat,playlist.interval_seconds,playlist.enabled])?;
        tx.last_insert_rowid()
    } else {
        let count = tx.execute("UPDATE playlists SET name=?1,shuffle=?2,repeat=?3,interval_seconds=?4,enabled=?5 WHERE id=?6",
            params![label,playlist.shuffle,playlist.repeat,playlist.interval_seconds,playlist.enabled,playlist.id])?;
        if count == 0 {
            return Err(Error::NotFound);
        }
        tx.execute(
            "DELETE FROM playlist_items WHERE playlist_id=?1",
            [playlist.id],
        )?;
        playlist.id
    };
    for (index, item) in playlist.items.iter().enumerate() {
        tx.execute(
            "INSERT INTO playlist_items(playlist_id,wallpaper_id,position) VALUES(?1,?2,?3)",
            params![id, item, index],
        )?;
    }
    tx.commit()?;
    Ok(id)
}

pub fn remove(library: &Library, id: i64) -> Result<()> {
    library
        .connection()?
        .execute("DELETE FROM playlists WHERE id=?1", [id])?;
    Ok(())
}

pub fn next(library: &Library, playlist_id: i64, current: Option<i64>) -> Result<Option<i64>> {
    let db = library.connection()?;
    let (shuffle, repeat): (bool, bool) = db
        .query_row(
            "SELECT shuffle,repeat FROM playlists WHERE id=?1",
            [playlist_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?
        .ok_or(Error::NotFound)?;
    if shuffle && repeat {
        let random = db
            .query_row(
                "SELECT wallpaper_id FROM playlist_items WHERE playlist_id=?1
            AND (?2 IS NULL OR wallpaper_id<>?2) ORDER BY random() LIMIT 1",
                params![playlist_id, current],
                |r| r.get(0),
            )
            .optional()?;
        if random.is_some() {
            return Ok(random);
        }
    }
    let next = db.query_row("SELECT wallpaper_id FROM playlist_items WHERE playlist_id=?1
       AND position>COALESCE((SELECT position FROM playlist_items WHERE playlist_id=?1 AND wallpaper_id=?2),-1)
       ORDER BY position LIMIT 1", params![playlist_id,current], |r| r.get(0)).optional()?;
    if next.is_some() || !repeat {
        return Ok(next);
    }
    Ok(db.query_row("SELECT wallpaper_id FROM playlist_items WHERE playlist_id=?1 ORDER BY position LIMIT 1",
        [playlist_id], |r| r.get(0)).optional()?)
}
