import { lazy, Suspense, useCallback, useEffect, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { listen } from '@tauri-apps/api/event'
import { Activity, Check, ChevronLeft, ChevronRight, Compass, Download, Film, Grid2X2, Heart, History, House,
  Image, Images, Info, List, ListMusic, Monitor, Music2, Plus, Search, Settings, Sparkles } from 'lucide-react'
import { Button } from '../components/ui/button'
import { desktop, errorText, imageUrl, type Preferences, type Wallpaper } from '../services/desktop'
import { music } from '../services/music'
import { useWorkspace, type Page } from '../stores/workspace'
import i18n from '../i18n'
import logo from '../../src-tauri/icons/icon.png'
import { version } from '../../src-tauri/tauri.conf.json'
import { useUpdates } from '../features/useUpdates'
import { UpdateNotifications } from '../features/UpdateNotifications'
import WhatsNew from '../features/WhatsNew'
import { useAppearance } from './useAppearance'

const Discovery = lazy(() => import('../features/Discovery'))
const Playlists = lazy(() => import('../features/Playlists'))
const Performance = lazy(() => import('../features/Performance'))
const SettingsPage = lazy(() => import('../features/Settings'))
const WallpaperDetails = lazy(() => import('../features/WallpaperDetails'))
const MusicPage = lazy(() => import('../features/music/MusicPage'))
const MusicDock = lazy(() => import('../features/music/Player'))
const navigation = [
  ['workspace', [['overview', House], ['discover', Compass], ['downloads', Download], ['music', Music2]]],
  ['collections', [['library', Images], ['live', Film], ['static', Image], ['favorites', Heart], ['recent', History], ['playlists', ListMusic]]],
  ['systemTools', [['performance', Activity], ['settings', Settings], ['about', Info]]],
] as const
const categories = ['anime', 'nature', 'landscape', 'minimalist', 'abstract', 'space', 'cyberpunk', 'gaming',
  'pixel-art', 'architecture', 'animals', 'dark', 'fantasy', 'seasonal']
const PAGE_SIZE = 48

export function App() {
  const { t } = useTranslation()
  const { page, query, layout, setPage, setQuery, setLayout, setMusicSource } = useWorkspace()
  const [items, setItems] = useState<Wallpaper[]>([])
  const [selected, setSelected] = useState<Wallpaper>()
  const [notice, setNotice] = useState('')
  const [failure, setFailure] = useState('')
  const [busy, setBusy] = useState<string>()
  const [loading, setLoading] = useState(true)
  const [listFailure, setListFailure] = useState('')
  const [revision, setRevision] = useState(0)
  const [offset, setOffset] = useState(0)
  const [category, setCategory] = useState('')
  const [sort, setSort] = useState('newest')
  const [preferences, setPreferences] = useState<Preferences>({ theme: 'dark', language: '', autostart: false })
  const [preferencesReady, setPreferencesReady] = useState(false)
  const [firstLibraryReady, setFirstLibraryReady] = useState(false)
  const [startupTimedOut, setStartupTimedOut] = useState(false)
  const [splashDismissed, setSplashDismissed] = useState(false)
  const showLibrary = !['performance', 'settings', 'about', 'playlists', 'discover', 'downloads', 'music'].includes(page)
  const startupReady = preferencesReady && (firstLibraryReady || !showLibrary)
  const starting = !startupReady && !startupTimedOut
  const toast = useCallback((message: string) => setNotice(message), [])
  const notifyUpdate = useCallback((version: string) => toast(i18n.t('updateAvailable', { version })), [toast])
  const updates = useUpdates(notifyUpdate)
  useAppearance(preferences)

  useEffect(() => {
    let active = true
    void desktop.preferences().then(value => { if (active) setPreferences(value) }, () => undefined)
      .finally(() => { if (active) setPreferencesReady(true) })
    const changes = listen('library-changed', () => setRevision(rev => rev + 1))
    const errors = listen('import-error', event => setFailure(errorText(event.payload, i18n.t('error'))))
    return () => {
      active = false
      for (const subscription of [changes, errors]) void subscription.then(unlisten => unlisten(), () => undefined)
    }
  }, [])

  useEffect(() => {
    if (startupReady) return
    const timeout = setTimeout(() => setStartupTimedOut(true), 1200)
    return () => clearTimeout(timeout)
  }, [startupReady])

  useEffect(() => {
    if (!notice) return
    const timeout = setTimeout(() => setNotice(''), 2800)
    return () => clearTimeout(timeout)
  }, [notice])

  useEffect(() => {
    if (!showLibrary) return
    let active = true
    const timeout = setTimeout(() => {
      setLoading(true)
      setListFailure('')
      void desktop.list({ query: query.trim(), filter: ['overview', 'library'].includes(page) ? 'all' : page,
        category, page: offset, sort: page === 'recent' ? 'recent' : sort })
        .then(value => { if (active) setItems(value) }, error => {
          if (active) setListFailure(errorText(error, i18n.t('error')))
        }).finally(() => {
          if (active) {
            setLoading(false)
            setFirstLibraryReady(true)
          }
        })
    }, query ? 175 : 0)
    return () => { active = false; clearTimeout(timeout) }
  }, [category, offset, page, query, revision, showLibrary, sort])

  function navigate(destination: Page) {
    if (destination === page) return
    setItems([])
    setLoading(true)
    setListFailure('')
    setOffset(0)
    setCategory('')
    setPage(destination)
    setFailure('')
    if (document.scrollingElement) document.scrollingElement.scrollTop = 0
  }

  useEffect(() => {
    function openMusic() {
      setMusicSource('local')
      setPage('music')
      setSelected(undefined)
      setOffset(0)
      setCategory('')
      setFailure('')
    }
    const subscription = listen('open-music', openMusic)
    if (new URLSearchParams(window.location.search).has('open-music')) {
      openMusic()
      window.history.replaceState(null, '', window.location.pathname)
    }
    return () => { void subscription.then(unlisten => unlisten(), () => undefined) }
  }, [setMusicSource, setPage])

  async function run(action: string, operation: () => Promise<void>, message?: string) {
    if (busy) return
    setBusy(action)
    setFailure('')
    try { await operation(); if (message) toast(message) }
    catch (error) { setFailure(errorText(error, t('error'))) }
    finally { setBusy(undefined) }
  }

  function refreshLibrary() {
    setListFailure('')
    setLoading(true)
    setRevision(value => value + 1)
  }

  function importWallpapers() {
    void run('import', async () => { await desktop.import(); refreshLibrary() })
  }

  function applyWallpaper(item: Wallpaper) {
    void run(`apply-${item.id}`, () => desktop.apply(item.id, '', 'fill'), t('success'))
  }

  function resetOffset() {
    setListFailure('')
    setLoading(true)
    setOffset(0)
  }

  const featured = page === 'overview' && !query.trim() && !category && offset === 0 && items[0]
  const visible = featured ? items.slice(1) : items
  return <>
    {!splashDismissed && <div className="startup-screen" role="status" data-exiting={!starting}
      aria-hidden={!starting} onAnimationEnd={event => {
        if (!starting && event.target === event.currentTarget) setSplashDismissed(true)
      }}>
      <div className="startup-logo"><img src={logo} alt="" width="72" height="72" /></div>
      <strong>AuraWallpaper</strong>
      <p>{t('openingApp')}</p>
    </div>}
    {!starting && <div className="app-shell">
    <aside className="sidebar">
      <div className="brand"><img src={logo} alt="" width="36" height="36" /><strong>AuraWallpaper</strong></div>
      <nav aria-label={t('workspace')}>
        {navigation.map(([group, links]) => <div className="nav-group" key={group}>
          <p className="nav-label">{t(group)}</p>
          {links.map(([item, Icon]) => <button key={item} type="button" onClick={() => navigate(item)} title={t(item)}
            aria-current={item === page ? 'page' : undefined}><Icon /><span>{t(item)}</span></button>)}
        </div>)}
      </nav>
      <div className="sidebar-footer"><span className="indicator" />{t('local')}</div>
    </aside>
    <div className="workspace">
      <header className="toolbar">
        {page !== 'music' && <label className="search"><Search /><input type="search" value={query} placeholder={t('search')} aria-label={t('search')}
          onChange={event => { if (!showLibrary) navigate('library'); resetOffset(); setQuery(event.target.value) }} /></label>}
        <div className="toolbar-actions">
          {page !== 'music' && <Button disabled={Boolean(busy)} aria-busy={busy === 'import'} onClick={importWallpapers}>
            <Plus data-icon="inline-start" />{t('import')}
          </Button>}
          <UpdateNotifications updates={updates} />
        </div>
      </header>
      <main>
        {failure && <p className="notice error" role="alert">{failure}</p>}
        {showLibrary && <>
          <header className="page-heading"><h1>{t(page)}</h1>
            {page === 'overview' && <Button variant="outline" disabled={Boolean(busy)} aria-busy={busy === 'restore'}
              onClick={() => void run('restore', () => desktop.restore(''), t('restored'))}>
              <History data-icon="inline-start" />{t('restore')}</Button>}
          </header>
          {featured && <section className="hero">
            <img src={imageUrl(featured)} alt="" />
            <div className="hero-content">
              <p className="eyebrow"><Sparkles /> {t('featured')}</p>
              <h2>{featured.name}</h2>
              <p>{featured.width} × {featured.height} · {t(featured.kind)}</p>
              <div className="button-row">
                <Button disabled={Boolean(busy)} aria-busy={busy === `apply-${featured.id}`} onClick={() => applyWallpaper(featured)}>
                  <Monitor data-icon="inline-start" />{t('apply')}</Button>
                <Button variant="outline" onClick={() => setSelected(featured)}>{t('details')}</Button>
              </div>
            </div>
          </section>}
          {page === 'overview' && <WhatsNew version={version}
            openMusic={source => { setMusicSource(source); navigate('music') }}
            openMini={() => void run('music-mini', () => music.window('mini'))} />}
          <section aria-labelledby="wallpaper-results">
            <div className="section-heading">
              <div className="results-heading"><h2 id="wallpaper-results">{t('wallpapers')}</h2>
                {loading && <span className={items.length ? 'refresh-label' : 'sr-only'} role="status">{t('loading')}</span>}
              </div>
              <div className="button-row">
                <select value={category} aria-label={t('category')} onChange={event => { resetOffset(); setCategory(event.target.value) }}>
                  <option value="">{t('allCategories')}</option>
                  {categories.map(value => <option key={value} value={value}>{t(value === 'dark' ? 'dark-category' : value)}</option>)}
                </select>
                {page !== 'recent' && <select value={sort} aria-label={t('sort')} onChange={event => { resetOffset(); setSort(event.target.value) }}>
                  <option value="newest">{t('newest')}</option><option value="name">{t('name')}</option>
                </select>}
                <div className="segmented" role="group" aria-label={t('view')}>
                  <Button size="icon" variant="ghost" title={t('grid')} aria-label={t('grid')} aria-pressed={layout === 'grid'} onClick={() => setLayout('grid')}><Grid2X2 /></Button>
                  <Button size="icon" variant="ghost" title={t('list')} aria-label={t('list')} aria-pressed={layout === 'list'} onClick={() => setLayout('list')}><List /></Button>
                </div>
              </div>
            </div>
            {listFailure && <div className="notice error button-row"><p role="alert">{listFailure}</p>
              <Button variant="outline" onClick={refreshLibrary}>{t('retry')}</Button></div>}
            <div aria-busy={loading}>
              {loading && !items.length ? <div className={layout === 'grid' ? 'wallpaper-grid' : 'wallpaper-list'} aria-hidden="true">
                {[0, 1, 2, 3].map(key => <div className="wallpaper-card skeleton" key={key}><div className="preview" /><div className="card-content"><span /></div></div>)}
              </div> : !items.length ? !listFailure && <div className="empty"><Images /><h3>{t('empty')}</h3><p>{t('emptyHelp')}</p>
                {query || category ? <Button variant="outline" onClick={() => { resetOffset(); setQuery(''); setCategory('') }}>{t('clearFilters')}</Button>
                  : <Button variant="outline" disabled={Boolean(busy)} onClick={importWallpapers}>{t('import')}</Button>}
              </div> : <div className={layout === 'grid' ? 'wallpaper-grid' : 'wallpaper-list'}>
                  {visible.map(item => <article className="wallpaper-card" key={item.id}>
                    <button type="button" className="preview" onClick={() => setSelected(item)} aria-label={`${t('details')} · ${item.name}`}>
                      <img alt="" src={imageUrl(item)} loading="lazy" decoding="async" /><span>{item.kind === 'live' ? <Film /> : <Image />}{t(item.kind)}</span>
                    </button>
                    <div className="card-content">
                      <div><h3>{item.name}</h3><p>{item.width} × {item.height}{item.category ? ` · ${t(item.category === 'dark' ? 'dark-category' : item.category)}` : ''}</p></div>
                      <Button size="icon" variant="ghost" aria-label={`${t('favorite')} · ${item.name}`} aria-pressed={item.favorite}
                        title={t('favorite')} disabled={Boolean(busy)} aria-busy={busy === `favorite-${item.id}`}
                        onClick={() => void run(`favorite-${item.id}`, async () => {
                          await desktop.favorite(item.id, !item.favorite); refreshLibrary()
                        })}><Heart fill={item.favorite ? 'currentColor' : 'none'} /></Button>
                      <Button size="icon" variant="ghost" aria-label={`${t('apply')} · ${item.name}`} title={t('apply')}
                        disabled={Boolean(busy)} aria-busy={busy === `apply-${item.id}`} onClick={() => applyWallpaper(item)}><Monitor /></Button>
                    </div>
                  </article>)}
                </div>}
            </div>
            {(offset > 0 || items.length === PAGE_SIZE) && <div className="button-row pagination">
              <Button size="icon" variant="outline" aria-label={t('previous')} disabled={loading || offset === 0}
                onClick={() => { setListFailure(''); setLoading(true); setOffset(value => value - 1) }}><ChevronLeft /></Button>
              <span>{offset + 1}</span>
              <Button size="icon" variant="outline" aria-label={t('next')} disabled={loading || Boolean(listFailure) || items.length < PAGE_SIZE}
                onClick={() => { setLoading(true); setOffset(value => value + 1) }}><ChevronRight /></Button>
            </div>}
          </section>
        </>}
        {page === 'about' && <section className="tool-page"><h1>{t('about')}</h1><div className="panel about-panel">
          <img src={logo} alt="" width="54" height="54" /><div><h2>AuraWallpaper</h2><p>{t('version', { version })}</p><p>{t('offline')}</p></div>
        </div></section>}
        <Suspense fallback={<p className="empty" role="status">{t('loading')}</p>}>
          {page === 'settings' && <SettingsPage preferences={preferences} disabled={Boolean(busy)} updates={updates}
            saving={busy === 'preferences'} save={value => void run('preferences', async () => {
              await desktop.savePreferences(value)
              setPreferences(value)
            })} />}
          {page === 'performance' && <Performance />}
          {page === 'playlists' && <Playlists />}
          {page === 'music' && <MusicPage />}
          {(page === 'discover' || page === 'downloads') && <Discovery key={page} downloads={page === 'downloads'} />}
          {selected && <WallpaperDetails item={selected} close={() => setSelected(undefined)} />}
        </Suspense>
      </main>
      <Suspense fallback={null}><MusicDock /></Suspense>
      {notice && <p className="toast" role="status"><Check />{notice}</p>}
    </div>
    </div>}
  </>
}
