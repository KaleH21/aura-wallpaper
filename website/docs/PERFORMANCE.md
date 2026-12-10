# Website performance

Lab targets are Lighthouse Mobile performance, accessibility and best practices of at least 95, with SEO 100 where feasible. Target field metrics are LCP at most 2.5 s, INP at most 200 ms, and CLS at most 0.1. These are targets.

The nine full-size WebP wallpaper sources total 296,404 bytes. Individual sizes range from 8,098 to 98,994 bytes. The three 1200×630 WebP social cards total 40,220 bytes. These are source asset sizes. The page uses generated responsive AVIF and WebP variants and loads gallery images lazily. The compressed CSS and JS budget checker runs on the generated homepage.

The root-path static build measured 9,348 bytes for the gzip-compressed homepage HTML (including inline scripts) and 7,124 bytes for linked gzip-compressed styles. The linked theme script was 190 bytes compressed. Browser transfer sizes and Lighthouse scores remain unverified. No field metrics have been collected. The measured Desktop preview scenarios are documented separately in the root PERFORMANCE report.

With the versioned download page and Windows preview attached, the root-path build measured 9,390 bytes for gzip-compressed homepage HTML and 7,112 bytes for linked gzip-compressed styles. The 3,422,008-byte installer is fetched only through its download link.

Switching the homepage and gallery pictures to AVIF with WebP fallback removed 38 generated PNG variants totaling 7,485,445 bytes from the observed build output. The rebuilt homepage measured 9,466 bytes of gzip-compressed HTML and 7,501 bytes of linked gzip-compressed styles. These are artifact sizes. CSS handles the short menu and tab transitions, and the homepage no longer adds per-card scroll reveals.

The local 1.0.0 build measured 9,415 bytes of gzip-compressed homepage HTML, 7,501 bytes of linked styles and 195 bytes of linked JavaScript. The Windows ZIP measures 77,064,142 bytes and is served through its download link. The Chromium mobile transfer-budget check passed.

The root-path 1.0.3 build with the new feature section measured 9,953 bytes of gzip-compressed homepage HTML, 7,611 bytes of linked styles and 195 bytes of linked JavaScript. The mobile transfer-budget check passed in Edge. The download page links to the Windows ZIP on GitHub Releases.
