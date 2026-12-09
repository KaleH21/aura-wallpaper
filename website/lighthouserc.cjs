const port = Number(process.env.WEBSITE_TEST_PORT || 4322)
const base = (process.env.SITE_BASE || '/').replace(/\/$/, '') + '/'
const origin = 'http://127.0.0.1:' + port + base
module.exports = {
  ci: {
    collect: {
      startServerCommand: 'node scripts/serve-dist.mjs',
      startServerReadyPattern: 'Static preview:',
      url: [origin, origin + 'vi/', origin + 'docs/', origin + 'download/'],
      numberOfRuns: 3,
    },
    assert: {
      assertions: {
        'categories:performance': ['warn', { minScore: 0.95 }],
        'categories:accessibility': ['error', { minScore: 0.95 }],
        'categories:best-practices': ['warn', { minScore: 0.95 }],
        'categories:seo': ['warn', { minScore: 1 }],
        'largest-contentful-paint': ['warn', { maxNumericValue: 2500 }],
        'cumulative-layout-shift': ['error', { maxNumericValue: 0.1 }],
      },
    },
    upload: { target: 'filesystem', outputDir: '.lighthouseci/report' },
  },
}
