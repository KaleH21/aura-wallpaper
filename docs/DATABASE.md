# Database

SQLite migrations run in order within transactions and record the applied migration in `PRAGMA user_version`. Enable foreign keys on every connection. Store file hashes and metadata in the database and keep media on disk. Cascading relations remove dependent library records while historical entries are retained until their wallpaper is removed.
