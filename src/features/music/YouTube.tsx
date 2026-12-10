import { useEffect, useRef, useState } from 'react'
import { listen } from '@tauri-apps/api/event'
import { ExternalLink, ListVideo, Play, Plus, Trash2, X, Youtube } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from '../../components/ui/button'
import { errorText } from '../../services/desktop'
import { youtube, type YouTubeLink } from '../../services/music'
import { IconAction } from './Player'

export default function YouTube() {
  const { t } = useTranslation()
  const [links, setLinks] = useState<YouTubeLink[]>([])
  const [url, setUrl] = useState('')
  const [name, setName] = useState('')
  const [active, setActive] = useState<YouTubeLink>()
  const [failure, setFailure] = useState('')
  const [loading, setLoading] = useState(true)
  const [revision, setRevision] = useState(0)
  const [saving, setSaving] = useState(false)
  const [identity, setIdentity] = useState(false)
  const player = useRef<HTMLDivElement>(null)
  const playbackRequest = useRef(0)

  const label = (link: YouTubeLink) => link.name || t(link.kind === 'playlist' ? 'youtubePlaylistLabel' : 'youtubeVideoLabel', { id: link.youtubeId })

  useEffect(() => {
    let mounted = true
    void youtube.links().then(items => { if (mounted) setLinks(items) }, () => {
      if (mounted) setFailure(t('youtubeLoadFailed'))
    }).finally(() => { if (mounted) setLoading(false) })
    return () => { mounted = false }
  }, [revision, t])

  useEffect(() => {
    function stop() { playbackRequest.current += 1; setActive(undefined) }
    function visibility() { if (document.hidden) stop() }
    document.addEventListener('visibilitychange', visibility)
    const listener = listen('youtube-window-hidden', stop)
    return () => {
      playbackRequest.current += 1
      document.removeEventListener('visibilitychange', visibility)
      void listener.then(unlisten => unlisten(), () => undefined)
    }
  }, [])

  useEffect(() => {
    const node = player.current
    if (!active || !identity || !node || typeof IntersectionObserver === 'undefined') return
    node.scrollIntoView({ block: 'nearest' })
    const observer = new IntersectionObserver(([entry]) => {
      if (entry && !entry.isIntersecting && !document.fullscreenElement) setActive(undefined)
    })
    observer.observe(node)
    return () => observer.disconnect()
  }, [active, identity])

  async function save() {
    if (saving) return
    setSaving(true)
    setFailure('')
    try {
      const saved = await youtube.save(url, name)
      setLinks(items => items.some(item => item.id === saved.id) ? items : [saved, ...items])
      setUrl('')
      setName('')
    } catch (reason) {
      if (typeof reason === 'object' && reason !== null && 'code' in reason && reason.code === 'INVALID_INPUT') {
        setFailure(t('youtubeInvalidLink'))
      } else setFailure(errorText(reason, t('error')))
    } finally {
      setSaving(false)
    }
  }

  async function play(link: YouTubeLink) {
    const request = ++playbackRequest.current
    setFailure('')
    try {
      const ready = await youtube.embedReady()
      if (document.hidden || request !== playbackRequest.current) return
      setIdentity(ready)
      setActive(link)
    } catch (reason) { setFailure(errorText(reason, t('error'))) }
  }

  async function change(link: YouTubeLink, action: 'open' | 'remove') {
    setFailure('')
    try {
      await youtube[action](link.id)
      if (action === 'remove') {
        playbackRequest.current += 1
        setLinks(items => items.filter(item => item.id !== link.id))
        setActive(item => item?.id === link.id ? undefined : item)
      }
    } catch (reason) { setFailure(errorText(reason, t('error'))) }
  }

  return <section className="music-page" aria-labelledby="youtube-heading">
    <header className="music-heading"><div className="music-heading-copy">
      <span className="music-heading-icon"><Youtube /></span><div><h1 id="youtube-heading">YouTube</h1><p>{t('youtubeDescription')}</p></div>
    </div></header>
    <div className="music-library">
      <form className="youtube-link-form" onSubmit={event => { event.preventDefault(); void save() }}>
        <label>{t('youtubeLink')}<input type="url" value={url} onChange={event => setUrl(event.target.value)} required maxLength={2048} placeholder="https://www.youtube.com/…" /></label>
        <label>{t('youtubeName')}<input value={name} onChange={event => setName(event.target.value)} maxLength={80} /></label>
        <Button type="submit" disabled={loading || saving || !url.trim()} aria-busy={saving}><Plus />{t('youtubeSave')}</Button>
      </form>
      {failure && <p className="notice error" role="alert">{failure}</p>}
    </div>
    {active && <section className="music-library youtube-player" aria-label={t('youtubePlayer')}>
      <header className="music-library-heading"><h2>{label(active)}</h2><div className="button-row">
        <Button variant="outline" onClick={() => void change(active, 'open')}><ExternalLink />{t('youtubeOpen')}</Button>
        <IconAction label={t('youtubeClose')} onClick={() => { playbackRequest.current += 1; setActive(undefined) }}><X /></IconAction>
      </div></header>
      {identity ? <div className="youtube-frame" ref={player}><iframe key={active.id} title={`${t('youtubePlayer')} · ${label(active)}`}
        src={active.embedUrl} referrerPolicy="strict-origin-when-cross-origin"
        sandbox="allow-scripts allow-same-origin allow-presentation allow-popups allow-popups-to-escape-sandbox"
        allow="encrypted-media; fullscreen" allowFullScreen /></div>
        : <p className="notice" role="status">{t('youtubePlayerUnavailable')}</p>}
    </section>}
    <section className="music-library" aria-label={t('youtubeSaved')} aria-busy={loading}>
      <header className="music-library-heading"><h2>{t('youtubeSaved')}</h2></header>
      {loading && <p role="status">{t('loading')}</p>}
      {!loading && !links.length && <p className="muted">{t('youtubeEmpty')}</p>}
      {failure === t('youtubeLoadFailed') && <Button variant="outline" onClick={() => { setLoading(true); setFailure(''); setRevision(value => value + 1) }}>{t('retry')}</Button>}
      <ul className="music-tracks">{links.map(link => <li key={link.id} data-active={active?.id === link.id}>
        <button className="music-track-main" type="button" onClick={() => void play(link)} aria-label={`${t('musicPlay')} · ${label(link)}`}>
          <span className="music-art" aria-hidden="true">{link.kind === 'playlist' ? <ListVideo /> : <Play />}</span>
          <span className="music-track-copy"><strong>{label(link)}</strong><span>{t(link.kind === 'playlist' ? 'youtubePlaylist' : 'youtubeVideo')}</span></span>
        </button>
        <IconAction label={`${t('youtubeOpen')} · ${label(link)}`} onClick={() => void change(link, 'open')}><ExternalLink /></IconAction>
        <IconAction label={`${t('youtubeRemove')} · ${label(link)}`} onClick={() => void change(link, 'remove')}><Trash2 /></IconAction>
      </li>)}</ul>
    </section>
  </section>
}
