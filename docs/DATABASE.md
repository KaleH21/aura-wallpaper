# Database

SQLite migrations run in order within transactions and record the applied migration in `PRAGMA user_version`. Enable foreign keys on every connection. Store file hashes and metadata in the database and keep media on disk. Cascading relations remove dependent library records while historical entries are retained until their wallpaper is removed.

Migration `003_music.sql` adds local track metadata, music playlists and ordered playlist membership. The canonical source path identifies duplicate imports and stays on the original drive. Track deletion cascades to playlist membership while the source file stays on disk. The `music_playback` settings entry stores queue order, selected index, volume and repeat/shuffle preferences. Restart restores the selection in the stopped state and begins playback after the user presses Play.

Migration `004_youtube_links.sql` stores a video or playlist ID and an optional user label. A unique key deduplicates links by content type and YouTube ID. The app derives the embed URL and browser URL from that record.
