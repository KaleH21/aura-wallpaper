import { useEffect, useRef, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { Check, Lock, Monitor as DisplayIcon, Sparkles, X } from 'lucide-react'
import { Button } from '../components/ui/button'
import { desktop, errorText, imageUrl, type Monitor, type Wallpaper } from '../services/desktop'

type Action = 'apply' | 'lockScreen' | 'optimize'

function LivePreview({ id, name, poster }: { id: number; name: string; poster: string }) {
  const { t } = useTranslation()
  const [src, setSrc] = useState<string>()
  const [failed, setFailed] = useState(false)
  const video = useRef<HTMLVideoElement>(null)
  const [autoplay] = useState(() => !window.matchMedia('(prefers-reduced-motion: reduce)').matches)

  useEffect(() => {
    let active = true
    void desktop.preview(id).then(url => { if (active) setSrc(url) }, () => {
      if (active) setFailed(true)
    })
    return () => { active = false }
  }, [id])

  useEffect(() => {
    const element = video.current
    return () => {
      if (element?.hasAttribute('src')) {
        element.pause()
        element.removeAttribute('src')
        element.load()
      }
    }
  }, [src, failed])

  return <>
    {src && !failed
      ? <video ref={video} className="dialog-image" src={src} poster={poster} aria-label={name}
          autoPlay={autoplay} muted loop playsInline controls preload="metadata" onError={() => setFailed(true)} />
      : <img className="dialog-image" src={poster} alt={name} decoding="async" />}
    {(!src || failed) && <p className="muted" role="status">{t(failed ? 'previewUnavailable' : 'preparingPreview')}</p>}
  </>
}

export default function WallpaperDetails({ item, close }: { item: Wallpaper; close: () => void }) {
  const { t } = useTranslation()
  const dialog = useRef<HTMLDialogElement>(null)
  const [displays, setDisplays] = useState<Monitor[]>([])
  const [monitor, setMonitor] = useState('')
  const [scaling, setScaling] = useState('fill')
  const [busy, setBusy] = useState<Action>()
  const [failure, setFailure] = useState('')
  const [notice, setNotice] = useState('')
  useEffect(() => {
    dialog.current?.showModal()
    let active = true
    void desktop.monitors().then(value => { if (active) setDisplays(value) }, error => {
      if (active) setFailure(errorText(error, t('error')))
    })
    return () => { active = false }
  }, [t])
  async function perform(action: Action, task: () => Promise<void>, message: string) {
    if (busy) return
    setBusy(action)
    setFailure('')
    setNotice('')
    try { await task(); setNotice(message) } catch (error) {
      setFailure(action === 'lockScreen' ? t('lockScreenError') : errorText(error, t('error')))
    }
    finally { setBusy(undefined) }
  }
  return <dialog ref={dialog} aria-labelledby="wallpaper-title" onClose={close}>
    <div className="dialog-content">
      <div className="dialog-heading"><div><p className="muted">{t(item.kind)}</p><h2 id="wallpaper-title">{item.name}</h2></div>
        <Button size="icon" variant="ghost" aria-label={t('close')} title={t('close')} onClick={() => dialog.current?.close()}><X /></Button>
      </div>
      <div className="dialog-body">
        {item.kind === 'live'
          ? <LivePreview key={item.id} id={item.id} name={item.name} poster={imageUrl(item)} />
          : <img className="dialog-image" src={imageUrl(item)} alt={item.name} decoding="async" />}
        {item.description && <p>{item.description}</p>}
        <dl className="details-meta">
          <div><dt>{t('resolution')}</dt><dd>{item.width} × {item.height}</dd></div>
          <div><dt>{t('size')}</dt><dd>{(item.fileSize / 1048576).toFixed(2)} MiB</dd></div>
          {item.fps && <div><dt>FPS</dt><dd>{item.fps.toFixed(2)}</dd></div>}
          {item.duration && <div><dt>{t('duration')}</dt><dd>{t('seconds', { count: Math.round(item.duration) })}</dd></div>}
          {item.license && <div><dt>{t('license')}</dt><dd>{item.license}</dd></div>}
          {item.author && <div><dt>{t('author')}</dt><dd>{item.author}</dd></div>}
          {item.tags && <div><dt>{t('tags')}</dt><dd>{item.tags}</dd></div>}
        </dl>
      </div>
      <footer className="dialog-footer">
        <div className="field-grid">
            <label>{t('monitor')} <select value={monitor} onChange={event => setMonitor(event.target.value)}>
              <option value="">{t('allDisplays')}</option>
              {displays.map((display, index) => <option key={display.id} value={display.id}>{index + 1} · {display.width} × {display.height}</option>)}
            </select></label>
            <label>{t('scaling')} <select value={scaling} onChange={event => setScaling(event.target.value)}>
              {(item.kind === 'static' ? ['fill', 'fit', 'stretch', 'center', 'span'] : ['fill', 'fit', 'stretch', 'center']).map(mode => <option key={mode} value={mode}>{t(mode)}</option>)}
            </select></label>
        </div>
        {failure && <p className="notice error" role="alert">{failure}</p>}
        {notice && <p className="dialog-success" role="status"><Check />{notice}</p>}
        <div className="button-row">
          <Button disabled={Boolean(busy)} aria-busy={busy === 'apply'} onClick={() => void perform('apply', () => desktop.apply(item.id, monitor, scaling), t('success'))}><DisplayIcon />{t('apply')}</Button>
          <Button disabled={Boolean(busy)} aria-busy={busy === 'lockScreen'} variant="outline"
            onClick={() => void perform('lockScreen', () => desktop.applyLockScreen(item.id), t('lockScreenApplied'))}>
            <Lock />{t(item.kind === 'live' ? 'applyFrameToLockScreen' : 'applyLockScreen')}
          </Button>
          {item.kind === 'live' && <Button disabled={Boolean(busy)} aria-busy={busy === 'optimize'} variant="outline"
            onClick={() => void perform('optimize', () => desktop.optimize(item.id), t('optimized'))}><Sparkles />{t('optimize')}</Button>}
        </div>
      </footer>
    </div>
  </dialog>
}
