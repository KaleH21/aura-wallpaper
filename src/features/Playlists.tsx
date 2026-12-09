import { useEffect, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { ArrowDown, ArrowUp, ChevronLeft, ChevronRight, ListMusic, Plus, Sunrise, Trash2 } from 'lucide-react'
import { Button } from '../components/ui/button'
import { DayNight } from './DayNight'
import { desktop, errorText, imageUrl, type Playlist, type Wallpaper } from '../services/desktop'

const initial: Playlist = { id: 0, name: '', enabled: false, shuffle: false, repeat: true, intervalSeconds: 1800, items: [] }

export default function Playlists() {
  const { t } = useTranslation()
  const [playlists, setPlaylists] = useState<Playlist[]>([])
  const [draft, setDraft] = useState(initial)
  const [wallpapers, setWallpapers] = useState<Wallpaper[]>([])
  const [page, setPage] = useState(0)
  const [candidate, setCandidate] = useState('')
  const [failure, setFailure] = useState('')
  const [busy, setBusy] = useState(false)
  const [showSchedule, setShowSchedule] = useState(false)
  const [browsing, setBrowsing] = useState(true)

  useEffect(() => {
    let live = true
    void desktop.playlists().then(value => { if (live) setPlaylists(value) }, error => { if (live) setFailure(errorText(error, t('error'))) })
    return () => { live = false }
  }, [t])
  useEffect(() => {
    let live = true
    void desktop.list({ query: '', filter: 'all', category: '', page, sort: 'name' })
      .then(value => { if (live) setWallpapers(value) }, error => { if (live) setFailure(errorText(error, t('error'))) })
      .finally(() => { if (live) setBrowsing(false) })
    return () => { live = false }
  }, [page, t])

  async function run(action: () => Promise<void>) {
    setBusy(true)
    setFailure('')
    try { await action(); setPlaylists(await desktop.playlists()) }
    catch (error) { setFailure(errorText(error, t('error'))) }
    finally { setBusy(false) }
  }
  function browse(direction: number) {
    setBrowsing(true)
    setPage(current => current + direction)
    setCandidate('')
  }
  function move(index: number, difference: number) {
    const items = [...draft.items]
    const target = index + difference
    ;[items[index], items[target]] = [items[target], items[index]]
    setDraft({ ...draft, items })
  }
  return <section className="tool-page">
    <header className="page-heading">
      <h1>{t('playlists')}</h1>
      <div className="segmented view-switch" role="group" aria-label={t('playlists')}>
        <Button variant="ghost" aria-pressed={!showSchedule} onClick={() => setShowSchedule(false)}><ListMusic />{t('playlists')}</Button>
        <Button variant="ghost" aria-pressed={showSchedule} onClick={() => setShowSchedule(true)}><Sunrise />{t('dayNight')}</Button>
      </div>
    </header>
    {failure && <p className="notice error" role="alert">{failure}</p>}
    <div className="playlist-layout" hidden={showSchedule}>
      <aside className="panel playlist-nav" aria-label={t('playlists')}>
        <Button variant="outline" disabled={busy} onClick={() => { setDraft(initial); setCandidate('') }}><Plus />{t('newPlaylist')}</Button>
        {playlists.length > 0 && <ul className="playlist-choices">
          {playlists.map(item => <li key={item.id}><Button variant="ghost" disabled={busy} aria-pressed={draft.id === item.id}
            title={item.name} onClick={() => { setDraft(item); setCandidate('') }}>
            <ListMusic /><span>{item.name}</span><small>{item.items.length}</small>
          </Button></li>)}
        </ul>}
      </aside>
      <fieldset className="panel playlist-editor" disabled={busy}>
        <header className="playlist-editor-heading">
          <h2>{draft.id ? t('editPlaylist') : t('newPlaylist')}</h2>
          <div className="button-row">
            <Button disabled={busy || !draft.name.trim()} onClick={() => void run(async () => {
              const id = await desktop.savePlaylist(draft)
              setDraft({ ...draft, id })
            })}>{t('save')}</Button>
            <Button variant="outline" disabled={busy || !draft.id} onClick={() => void run(() => desktop.applyPlaylist(draft.id))}>{t('apply')}</Button>
            <Button variant="danger" disabled={busy || !draft.id} onClick={() => {
              if (window.confirm(t('deletePlaylist'))) void run(async () => { await desktop.removePlaylist(draft.id); setDraft(initial) })
            }}>{t('remove')}</Button>
          </div>
        </header>
        <div className="field-grid">
          <label>{t('name')} <input className="field-input" maxLength={160} value={draft.name} onChange={event => setDraft({ ...draft, name: event.target.value })} /></label>
          <label>{t('interval')} <select value={draft.intervalSeconds} onChange={event => setDraft({ ...draft, intervalSeconds: Number(event.target.value) })}>
            {[300, 900, 1800, 3600, 86400].map(seconds => <option key={seconds} value={seconds}>{t('minutes', { count: seconds / 60 })}</option>)}
          </select></label>
        </div>
        <div className="button-row playlist-options">
          {(['enabled', 'shuffle', 'repeat'] as const).map(option => <label key={option}>
            <input type="checkbox" checked={draft[option]} onChange={event => setDraft({ ...draft, [option]: event.target.checked })} />{t(option)}
          </label>)}
        </div>
        <div className="playlist-picker">
          <h3>{t('wallpapers')}</h3>
          <div className="playlist-pick-controls">
            <select aria-label={t('selectWallpaper')} value={candidate} onChange={event => setCandidate(event.target.value)}>
              <option value="">{t('selectWallpaper')}</option>
              {wallpapers.filter(item => !draft.items.includes(item.id)).map(item => <option key={item.id} value={item.id}>{item.name}</option>)}
            </select>
            <Button variant="outline" disabled={browsing || !candidate} onClick={() => { setDraft({ ...draft, items: [...draft.items, Number(candidate)] }); setCandidate('') }}><Plus />{t('add')}</Button>
            {(page > 0 || wallpapers.length >= 48) && <div className="segmented" role="group" aria-label={t('wallpapers')}>
              <Button size="icon" variant="ghost" aria-label={t('previous')} title={t('previous')} disabled={browsing || page === 0} onClick={() => browse(-1)}><ChevronLeft /></Button>
              <Button size="icon" variant="ghost" aria-label={t('next')} title={t('next')} disabled={browsing || wallpapers.length < 48} onClick={() => browse(1)}><ChevronRight /></Button>
          </div>}
          </div>
        </div>
        {draft.items.length === 0 ? <div className="empty"><ListMusic /><p>{t('playlistEmpty')}</p></div> : <ol className="playlist-items">
          {draft.items.map((id, index) => {
            const wallpaper = wallpapers.find(item => item.id === id)
            return <li key={id}>
              <span className="playlist-item-name"><span className="track-index" aria-hidden="true">{index + 1}</span>
                {wallpaper && <img src={imageUrl(wallpaper)} alt="" loading="lazy" decoding="async" />}
                <span>{wallpaper?.name ?? `#${id}`}</span></span>
              <Button size="icon" variant="ghost" disabled={index === 0} aria-label={t('moveUp')} onClick={() => move(index, -1)}><ArrowUp /></Button>
              <Button size="icon" variant="ghost" disabled={index === draft.items.length - 1} aria-label={t('moveDown')} onClick={() => move(index, 1)}><ArrowDown /></Button>
              <Button size="icon" variant="ghost" aria-label={t('remove')} onClick={() => setDraft({ ...draft, items: draft.items.filter(item => item !== id) })}><Trash2 /></Button>
            </li>
          })}
        </ol>}
      </fieldset>
    </div>
    {busy && <p role="status">{t('loading')}</p>}
    <div hidden={!showSchedule}><DayNight wallpapers={wallpapers} /></div>
  </section>
}
