import { useEffect, useRef, useState, type ReactNode } from 'react'
import { useTranslation } from 'react-i18next'
import { AudioLines, ListMusic, LoaderCircle, Maximize2, Minimize2, Music2, Pause, Pin, Play, Repeat as RepeatIcon, Repeat1, Shuffle, SkipBack, SkipForward, Square, Volume2, X } from 'lucide-react'
import { Button } from '../../components/ui/button'
import { desktop, errorText, type Preferences } from '../../services/desktop'
import { coverUrl, music, trackTime, type MusicAction, type MusicState, type Track } from '../../services/music'
import { useAppearance } from '../../app/useAppearance'
import { useMusic, useMusicSubscription } from './state'
import './music.css'

export function Artwork({ track }: { track?: Track | null }) {
  const [failed, setFailed] = useState<string>()
  return <span className="music-art" aria-hidden="true">
    {track?.cover && failed !== track.cover
      ? <img alt="" loading="lazy" decoding="async" src={coverUrl(track.cover)} onError={() => setFailed(track.cover ?? undefined)} />
      : <Music2 />}
  </span>
}

export function IconAction({ label, children, onClick, disabled, pressed, expanded, primary }: {
  label: string; children: ReactNode; onClick: () => void; disabled?: boolean; pressed?: boolean; expanded?: boolean; primary?: boolean
}) {
  return <Button size="icon" variant={primary ? 'default' : 'ghost'} aria-label={label} title={label}
    disabled={disabled} aria-pressed={pressed} aria-expanded={expanded} onClick={onClick}>{children}</Button>
}

function Slider({ label, value, max, disabled, onCommit, step = 1 }: {
  label: string; value: number; max: number; disabled?: boolean; onCommit: (value: number) => void; step?: number
}) {
  const [draft, setDraft] = useState<number>()
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined)
  useEffect(() => () => clearTimeout(timer.current), [])
  return <input className="music-range" type="range" aria-label={label} min={0} max={max || 1} step={step}
    disabled={disabled} value={Math.min(draft ?? value, max || 1)} onChange={event => {
      const next = Number(event.target.value)
      setDraft(next)
      clearTimeout(timer.current)
      timer.current = setTimeout(() => { onCommit(next); setDraft(undefined) }, 140)
    }} />
}

function TrackProgress({ state, act }: { state: MusicState; act: (action: MusicAction) => void }) {
  const { t } = useTranslation()
  const position = useMusic(value => value.position)
  return <div className="music-progress">
    <span>{trackTime(position)}</span>
    <Slider key={state.track?.id} label={t('musicSeek')} value={position} max={state.duration ?? 0} step={0.25}
      disabled={!state.duration || !['paused', 'playing'].includes(state.status)} onCommit={seconds => act({ kind: 'seek', seconds })} />
    <span>{trackTime(state.duration)}</span>
  </div>
}

function Transport({ state, act, compact = false }: { state: MusicState; act: (action: MusicAction) => void; compact?: boolean }) {
  const { t } = useTranslation()
  const active = state.status === 'loading' || state.status === 'playing'
  const repeat = { off: 'all', all: 'one', one: 'off' } as const
  return <div className="music-transport">
    {!compact && <IconAction label={t('musicShuffle')} pressed={state.shuffle} onClick={() => act({ kind: 'shuffle', enabled: !state.shuffle })}><Shuffle /></IconAction>}
    <IconAction label={t('musicPrevious')} disabled={!state.canPrevious} onClick={() => act({ kind: 'previous' })}><SkipBack /></IconAction>
    <IconAction label={t(active ? 'musicPause' : 'musicPlay')} primary disabled={!state.track} onClick={() => act({ kind: 'toggle' })}>
      {state.status === 'loading' ? <LoaderCircle className="music-spin" /> : active ? <Pause /> : <Play />}
    </IconAction>
    <IconAction label={t('musicNext')} disabled={!state.canNext} onClick={() => act({ kind: 'next' })}><SkipForward /></IconAction>
    {!compact && <IconAction label={t(`musicRepeat_${state.repeat}`)} pressed={state.repeat !== 'off'} onClick={() => act({ kind: 'repeat', mode: repeat[state.repeat] })}>
      {state.repeat === 'one' ? <Repeat1 /> : <RepeatIcon />}
    </IconAction>}
  </div>
}

function Volume({ state, act }: { state: MusicState; act: (action: MusicAction) => void }) {
  const { t } = useTranslation()
  return <label className="music-volume"><Volume2 aria-hidden="true" /><Slider label={t('musicVolume')} value={state.volume}
    max={100} onCommit={value => act({ kind: 'volume', value })} /></label>
}

function NowPlaying({ track }: { track: Track | null }) {
  const { t } = useTranslation()
  return <div className="music-now"><Artwork track={track} /><div><strong title={track?.title}>{track?.title ?? t('musicNothing')}</strong>
    {track && <span title={track.artist ?? undefined}>{track.artist ?? t('musicUnknownArtist')}</span>}</div></div>
}

function usePlayerActions() {
  const { t } = useTranslation()
  const [error, setError] = useState('')
  function run(action: Promise<void>) {
    setError('')
    void action.catch(reason => setError(errorText(reason, t('error'))))
  }
  return { error, run, act: (action: MusicAction) => run(music.action(action)) }
}

export default function MusicDock() {
  useMusicSubscription()
  const { t } = useTranslation()
  const state = useMusic(value => value.playback)
  const [queue, setQueue] = useState(false)
  const [hint, setHint] = useState(() => localStorage.getItem('aura-music-hint') !== 'seen')
  const { act, error, run } = usePlayerActions()
  if (!state?.track && !(error || state?.failure)) return null
  if (!state) return null
  return <section className="music-dock" aria-label={t('musicPlayer')}>
    {(error || state.failure) && <p className="music-feedback error" role="alert">{error || state.failure}</p>}
    {hint && state.status === 'playing' && <div className="music-hint"><AudioLines />
      <span>{t('musicTrayHint')}</span><IconAction label={t('close')} onClick={() => { setHint(false); localStorage.setItem('aura-music-hint', 'seen') }}><X /></IconAction>
    </div>}
    {queue && <section className="music-queue" aria-label={t('musicQueue')}>
      <div className="music-queue-heading"><strong>{t('musicQueue')}</strong><IconAction label={t('close')} onClick={() => setQueue(false)}><X /></IconAction></div>
      {!state.upcoming.length && <p>{t('musicQueueEmpty')}</p>}
      <ol>{state.upcoming.map(track => <li key={track.id}><button type="button" onClick={() => act({ kind: 'jump', id: track.id })}>
        <Artwork track={track} /><span>{track.title}</span><span>{trackTime(track.duration)}</span>
      </button></li>)}</ol>
      {state.remaining > state.upcoming.length && <p>{t('musicQueueMore', { count: state.remaining - state.upcoming.length })}</p>}
    </section>}
    <div className="music-dock-content">
      <NowPlaying track={state.track} />
      <div className="music-dock-center"><Transport state={state} act={act} /><TrackProgress state={state} act={act} /></div>
      <div className="music-dock-actions">
        <Volume state={state} act={act} />
        <IconAction label={t('musicStop')} disabled={state.status === 'stopped'} onClick={() => act({ kind: 'stop' })}><Square /></IconAction>
        <IconAction label={t('musicQueue')} expanded={queue} onClick={() => setQueue(value => !value)}><ListMusic /></IconAction>
        <IconAction label={t('musicMini')} onClick={() => run(music.window('mini'))}><Minimize2 /></IconAction>
      </div>
    </div>
  </section>
}

export function MiniPlayer() {
  useMusicSubscription()
  const { t } = useTranslation()
  const state = useMusic(value => value.playback)
  const [pinned, setPinned] = useState(false)
  const [preferences, setPreferences] = useState<Pick<Preferences, 'theme' | 'language'>>({ theme: 'dark', language: '' })
  const { act, error, run } = usePlayerActions()
  useAppearance(preferences)
  useEffect(() => {
    let active = true
    void desktop.preferences().then(value => { if (active) setPreferences(value) }, () => undefined)
    return () => { active = false }
  }, [])
  return <main className="music-mini" aria-label={t('musicMini')}>
    <header><span><AudioLines aria-hidden="true" /> Aura</span><div>
      <IconAction label={t('musicPin')} pressed={pinned} onClick={() => run(music.window('pin', !pinned).then(() => setPinned(!pinned)))}><Pin /></IconAction>
      <IconAction label={t('musicOpen')} onClick={() => run(music.window('main'))}><Maximize2 /></IconAction>
      <IconAction label={t('close')} onClick={() => run(music.window('close'))}><X /></IconAction>
    </div></header>
    <NowPlaying track={state?.track ?? null} />
    {state && <><TrackProgress state={state} act={act} /><div className="music-mini-actions">
      <Transport compact state={state} act={act} /><Volume state={state} act={act} />
      <IconAction label={t('musicStop')} disabled={state.status === 'stopped'} onClick={() => act({ kind: 'stop' })}><Square /></IconAction>
    </div></>}
    {(error || state?.failure) && <p className="music-feedback error" role="alert">{error || state?.failure}</p>}
  </main>
}
