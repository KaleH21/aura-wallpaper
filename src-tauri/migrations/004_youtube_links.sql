CREATE TABLE youtube_links (
 id INTEGER PRIMARY KEY AUTOINCREMENT,
 kind TEXT NOT NULL CHECK(kind IN ('video','playlist')),
 youtube_id TEXT NOT NULL,
 name TEXT NOT NULL DEFAULT '',
 UNIQUE(kind, youtube_id)
);
