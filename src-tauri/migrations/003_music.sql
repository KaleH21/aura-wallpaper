CREATE TABLE music_tracks(
 id INTEGER PRIMARY KEY AUTOINCREMENT,
 path TEXT NOT NULL UNIQUE COLLATE NOCASE,
 title TEXT NOT NULL, artist TEXT, duration REAL, cover TEXT
);
CREATE TABLE music_playlists(id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL);
CREATE TABLE music_playlist_items(
 playlist_id INTEGER NOT NULL REFERENCES music_playlists(id) ON DELETE CASCADE,
 track_id INTEGER NOT NULL REFERENCES music_tracks(id) ON DELETE CASCADE,
 position INTEGER NOT NULL,
 PRIMARY KEY(playlist_id, track_id), UNIQUE(playlist_id, position)
);
