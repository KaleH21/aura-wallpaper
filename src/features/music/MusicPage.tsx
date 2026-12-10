import { lazy, Suspense, useEffect, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { AudioLines, ChevronLeft, ChevronRight, Ellipsis, FileAudio, ListMusic, Minimize2, Play, Plus, Search } from 'lucide-react'
import { Button } from '../../components/ui/button'
import { useWorkspace } from '../../stores/workspace'
import { errorText } from '../../services/desktop'
import { music, trackTime, type ImportReport, type MusicPlaylist, type Track } from '../../services/music'
import { Artwork, IconAction } from './Player'
import { useMusic } from './state'

const PAGE_SIZE = 48
const YouTube = lazy(() => import('./YouTube'))

export default function MusicPage() {
  const { t } = useTranslation()
  const source = useWorkspace(state => state.musicSource)
  const setSource = useWorkspace(state => state.setMusicSource)
  return <div className="music-page">
    <nav className="music-sources button-row" aria-label={t('musicSources')}>
      <Button variant="ghost" aria-pressed={source === 'local'} onClick={() => setSource('local')}>{t('musicLocalSource')}</Button>
      <Button variant="ghost" aria-pressed={source === 'youtube'} onClick={() => setSource('youtube')}>YouTube</Button>
    </nav>
    <div hidden={source !== 'local'}><LocalMusic /></div>
    {source === 'youtube' && <Suspense fallback={<p role="status">{t('loading')}</p>}><YouTube /></Suspense>}
  </div>
}

function LocalMusic() {
  const { t } = useTranslation()
  const [tracks, setTracks] = useState<Track[]>([])
  const [playlists, setPlaylists] = useState<MusicPlaylist[]>([])
  const [playlistId, setPlaylistId] = useState<number | null>(null)
  const [query, setQuery] = useState('')
  const [page, setPage] = useState(0)
  const [version, setVersion] = useState(0)
  const [loading, setLoading] = useState(true)
  const [busy, setBusy] = useState(false)
  const [failure, setFailure] = useState('')
  const [report, setReport] = useState<ImportReport>()
  const [editor, setEditor] = useState<{ id: number | null; name: string }>()
  const [options, setOptions] = useState<number>()
  const playing = useMusic(state => state.playback?.track?.id)
  const selected = playlists.find(playlist => playlist.id === playlistId)

  useEffect(() => {
    let active = true
    void music.playlists().then(value => { if (active) setPlaylists(value) }, reason => {
      if (active) setFailure(errorText(reason, t('error')))
    })
    return () => { active = false }
  }, [t, version])

  useEffect(() => {
    let active = true
    const timeout = setTimeout(() => {
      setLoading(true)
      void music.tracks({ query: query.trim(), playlistId }, page).then(value => {
        if (!active) return
        if (!value.length && page > 0) setPage(page - 1)
        else setTracks(value)
      }, reason => { if (active) setFailure(errorText(reason, t('error'))) })
        .finally(() => { if (active) setLoading(false) })
    }, query ? 160 : 0)
    return () => { active = false; clearTimeout(timeout) }
  }, [page, playlistId, query, t, version])

  function select(id: number | null) {
    setOptions(undefined)
    setTracks([])
    setLoading(true)
    setPage(0)
    setPlaylistId(id)
  }

  async function run(operation: () => Promise<unknown>, refresh = false) {
    if (busy) return
    setFailure('')
    setBusy(true)
    try {
      await operation()
      if (refresh) setVersion(value => value + 1)
    } catch (reason) { setFailure(errorText(reason, t('error'))) }
    finally { setBusy(false) }
  }

  function addFiles() {
    void run(async () => {
      setReport(undefined)
      const result = await music.import()
      if (result.added + result.duplicates + result.failures.length > 0) setReport(result)
    }, true)
  }

  function play(track: Track) {
    void run(() => music.action({ kind: 'playFrom', id: track.id, filter: { query: query.trim(), playlistId } }))
  }

  return <section className="music-page" aria-labelledby="music-heading">
    <header className="music-heading">
      <div className="music-heading-copy"><span className="music-heading-icon"><AudioLines /></span><div>
        <h1 id="music-heading">{t('music')}</h1><p>{t('musicDescription')}</p>
      </div></div>
      <div className="button-row">
        <Button variant="outline" onClick={() => void run(() => music.window('mini'))}><Minimize2 />{t('musicMiniShort')}</Button>
        <Button disabled={busy} onClick={addFiles}><Plus />{t('musicAddFiles')}</Button>
      </div>
    </header>
    {failure && <p className="notice error" role="alert">{failure}</p>}
    {report && <div className="music-import-report" role="status">
      <p>{t('musicImportReport', { added: report.added, duplicates: report.duplicates, failed: report.failures.length })}</p>
      {report.failures.length > 0 && <details><summary>{t('details')}</summary><ul>{report.failures.map(({ file, error }, index) =>
        <li key={`${file}-${index}`}><strong>{file}</strong> · {errorText(error, t('error'))}</li>)}</ul></details>}
    </div>}
    <div className="music-content">
      <aside className="music-collections" aria-label={t('musicPlaylists')}>
        <button className="music-collection" type="button" aria-pressed={playlistId === null} onClick={() => { if (playlistId !== null) select(null) }}><FileAudio />{t('musicLibrary')}</button>
        <div className="music-collection-heading"><h2>{t('musicPlaylists')}</h2><IconAction label={t('musicNewPlaylist')}
          onClick={() => setEditor({ id: null, name: '' })}><Plus /></IconAction></div>
        {playlists.map(list => <button key={list.id} className="music-collection" type="button" aria-pressed={playlistId === list.id}
          onClick={() => { if (playlistId !== list.id) select(list.id) }}><ListMusic /><span>{list.name}</span></button>)}
        {!playlists.length && <p>{t('musicPlaylistHint')}</p>}
      </aside>
      <div className="music-library">
        <header className="music-library-heading"><div><h2>{selected?.name ?? t('musicLibrary')}</h2>
          {selected && <div className="button-row music-playlist-actions">
            <Button variant="ghost" disabled={busy} onClick={() => setEditor(selected)}>{t('musicRename')}</Button>
            <Button variant="ghost" disabled={busy} onClick={() => void run(async () => {
              await music.editPlaylist({ kind: 'delete', id: selected.id }); select(null)
            }, true)}>{t('musicDeletePlaylist')}</Button>
          </div>}
        </div><label className="search"><Search /><input type="search" value={query} maxLength={120}
          placeholder={t('musicSearch')} aria-label={t('musicSearch')} onChange={event => {
            setQuery(event.target.value); setPage(0); setOptions(undefined); setLoading(true)
          }} /></label></header>
        {editor && <form className="music-editor" onSubmit={event => {
          event.preventDefault()
          void run(async () => {
            const id = await music.editPlaylist(editor.id === null ? { kind: 'create', name: editor.name }
              : { kind: 'rename', id: editor.id, name: editor.name })
            if (id !== null) select(id)
            setEditor(undefined)
          }, true)
        }}>
          <label>{t('musicPlaylistName')}<input value={editor.name} maxLength={80} required
            onChange={event => setEditor({ ...editor, name: event.target.value })} /></label>
          <Button type="submit" disabled={busy || !editor.name.trim()}>{t('save')}</Button>
          <Button type="button" variant="ghost" onClick={() => setEditor(undefined)}>{t('cancel')}</Button>
        </form>}
        <div aria-busy={loading}>
          {loading && !tracks.length && <p className="music-empty" role="status">{t('loading')}</p>}
          {!loading && !tracks.length && !failure && <div className="music-empty"><FileAudio />
            <h3>{t(query ? 'musicNoResults' : selected ? 'musicEmptyPlaylist' : 'musicEmptyLibrary')}</h3>
            {!query && !selected && <><p>{t('musicFormats')}</p><Button variant="outline" disabled={busy} onClick={addFiles}>{t('musicAddFiles')}</Button></>}
          </div>}
          {tracks.length > 0 && <ul className="music-tracks">{tracks.map(track => <li key={track.id} data-active={track.id === playing}>
            <button className="music-track-main" type="button" onClick={() => play(track)} disabled={busy || loading}
              aria-label={`${t('musicPlay')} · ${track.title}`}>
              <Artwork track={track} /><span className="music-track-copy"><strong>{track.title}</strong><span>{track.artist ?? t('musicUnknownArtist')}</span></span>
              {track.id === playing && <AudioLines className="music-current" aria-label={t('musicCurrent')} />}
              <span className="music-track-duration">{trackTime(track.duration)}</span>
            </button>
            <div className="music-row-options"><IconAction label={`${t('musicTrackOptions')} · ${track.title}`} expanded={options === track.id}
              onClick={() => setOptions(options === track.id ? undefined : track.id)}><Ellipsis /></IconAction>
              {options === track.id && <div className="music-menu" onKeyDown={event => { if (event.key === 'Escape') setOptions(undefined) }}>
                <button type="button" disabled={busy} onClick={() => { setOptions(undefined); play(track) }}><Play />{t('musicPlay')}</button>
                {[true, false].map(next => <button type="button" key={String(next)} disabled={busy} onClick={() => {
                  setOptions(undefined); void run(() => music.action({ kind: 'enqueue', id: track.id, next }))
                }}>{t(next ? 'musicPlayNext' : 'musicQueueAdd')}</button>)}
                {playlists.length > 0 && <label>{t('musicAddToPlaylist')}
                  <select value="" disabled={busy} onChange={event => {
                    const id = Number(event.target.value)
                    if (id) { setOptions(undefined); void run(() => music.editPlaylist({ kind: 'add', id, trackId: track.id }), true) }
                  }}><option value="" disabled>{t('musicSelectPlaylist')}</option>
                    {playlists.map(list => <option key={list.id} value={list.id}>{list.name}</option>)}</select></label>}
                {selected && <button type="button" disabled={busy} onClick={() => {
                  setOptions(undefined); void run(() => music.editPlaylist({ kind: 'remove', id: selected.id, trackId: track.id }), true)
                }}>{t('musicRemoveFromPlaylist')}</button>}
                <button type="button" disabled={busy} onClick={() => {
                  setOptions(undefined); void run(async () => { if (await music.relink(track.id)) await music.action({ kind: 'refresh', id: track.id }) }, true)
                }}>{t('musicRelink')}</button>
                <button type="button" disabled={busy} onClick={() => {
                  setOptions(undefined); void run(() => music.action({ kind: 'delete', id: track.id }), true)
                }}>{t('musicRemoveTrack')}</button>
              </div>}
            </div>
          </li>)}</ul>}
        </div>
        {(page > 0 || tracks.length === PAGE_SIZE) && <div className="button-row pagination">
          <IconAction label={t('previous')} disabled={loading || page === 0} onClick={() => setPage(value => value - 1)}><ChevronLeft /></IconAction>
          <span>{page + 1}</span>
          <IconAction label={t('next')} disabled={loading || tracks.length < PAGE_SIZE} onClick={() => setPage(value => value + 1)}><ChevronRight /></IconAction>
        </div>}
      </div>
    </div>
  </section>
}
