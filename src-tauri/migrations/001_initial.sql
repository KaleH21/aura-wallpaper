CREATE TABLE categories(id INTEGER PRIMARY KEY, name TEXT NOT NULL, slug TEXT UNIQUE NOT NULL);
INSERT INTO categories(name, slug) VALUES
 ('Anime','anime'), ('Nature','nature'), ('Landscape','landscape'), ('Minimalist','minimalist'),
 ('Abstract','abstract'), ('Space','space'), ('Cyberpunk','cyberpunk'), ('Gaming','gaming'),
 ('Pixel Art','pixel-art'), ('Architecture','architecture'), ('Animals','animals'),
 ('Dark','dark'), ('Fantasy','fantasy'), ('Seasonal','seasonal');
CREATE TABLE wallpapers(
 id INTEGER PRIMARY KEY, name TEXT NOT NULL, description TEXT NOT NULL DEFAULT '',
 type TEXT NOT NULL CHECK(type IN ('static','live')), category_id INTEGER REFERENCES categories(id),
 file_path TEXT UNIQUE NOT NULL, thumbnail_path TEXT NOT NULL, source_url TEXT, author TEXT,
 license TEXT, width INTEGER NOT NULL, height INTEGER NOT NULL, fps REAL, duration REAL,
 file_size INTEGER NOT NULL, codec TEXT, file_hash TEXT UNIQUE NOT NULL,
 created_at INTEGER NOT NULL DEFAULT (unixepoch()), updated_at INTEGER NOT NULL DEFAULT (unixepoch())
);
CREATE TABLE tags(id INTEGER PRIMARY KEY, name TEXT UNIQUE COLLATE NOCASE NOT NULL);
CREATE TABLE wallpaper_tags(
 wallpaper_id INTEGER REFERENCES wallpapers(id) ON DELETE CASCADE,
 tag_id INTEGER REFERENCES tags(id) ON DELETE CASCADE, PRIMARY KEY(wallpaper_id,tag_id)
);
CREATE TABLE favorites(id INTEGER PRIMARY KEY, wallpaper_id INTEGER UNIQUE REFERENCES wallpapers(id) ON DELETE CASCADE,
 created_at INTEGER NOT NULL DEFAULT (unixepoch()));
CREATE TABLE playlists(id INTEGER PRIMARY KEY, name TEXT NOT NULL, shuffle INTEGER NOT NULL DEFAULT 0,
 interval_seconds INTEGER NOT NULL DEFAULT 1800, enabled INTEGER NOT NULL DEFAULT 0, repeat INTEGER NOT NULL DEFAULT 1,
 created_at INTEGER NOT NULL DEFAULT (unixepoch()));
CREATE TABLE playlist_items(playlist_id INTEGER REFERENCES playlists(id) ON DELETE CASCADE,
 wallpaper_id INTEGER REFERENCES wallpapers(id) ON DELETE CASCADE, position INTEGER NOT NULL,
 PRIMARY KEY(playlist_id,position), UNIQUE(playlist_id,wallpaper_id));
CREATE TABLE settings(key TEXT PRIMARY KEY, value TEXT NOT NULL);
CREATE TABLE monitor_profiles(id INTEGER PRIMARY KEY, monitor_id TEXT UNIQUE NOT NULL,
 wallpaper_id INTEGER REFERENCES wallpapers(id) ON DELETE CASCADE, scaling_mode TEXT NOT NULL,
 playback_settings TEXT NOT NULL DEFAULT '{}');
CREATE TABLE wallpaper_history(id INTEGER PRIMARY KEY, wallpaper_id INTEGER REFERENCES wallpapers(id) ON DELETE CASCADE,
 monitor_id TEXT NOT NULL, applied_at INTEGER NOT NULL DEFAULT (unixepoch()));
CREATE TABLE downloads(id INTEGER PRIMARY KEY, source_url TEXT NOT NULL, destination_path TEXT NOT NULL,
 status TEXT NOT NULL, downloaded_bytes INTEGER NOT NULL DEFAULT 0, total_bytes INTEGER,
 created_at INTEGER NOT NULL DEFAULT (unixepoch()));
CREATE TABLE optimized_variants(id INTEGER PRIMARY KEY, wallpaper_id INTEGER REFERENCES wallpapers(id) ON DELETE CASCADE,
 file_path TEXT UNIQUE NOT NULL, resolution TEXT NOT NULL, fps REAL NOT NULL, codec TEXT NOT NULL,
 file_size INTEGER NOT NULL, created_at INTEGER NOT NULL DEFAULT (unixepoch()));
CREATE INDEX idx_wallpapers_category ON wallpapers(category_id, created_at);
CREATE INDEX idx_history_monitor ON wallpaper_history(monitor_id, id DESC);
