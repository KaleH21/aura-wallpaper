import { useEffect, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { Activity, Battery, Cpu, Film, Gamepad2, MemoryStick, Pause, Play, Plug, Square } from 'lucide-react'
import { Button } from '../components/ui/button'
import { desktop, errorText, type Dashboard } from '../services/desktop'

const percent = (value: number | null) => value === null ? 'N/A' : `${value.toFixed(1)}%`
const mib = (bytes: number | null) => bytes === null ? 'N/A' : `${(bytes / 1048576).toFixed(1)} MiB`
const controls = [['pause', Pause], ['resume', Play], ['stop', Square], ['game', Gamepad2]] as const

export default function Performance() {
  const { t } = useTranslation()
  const [data, setData] = useState<Dashboard>()
  const [failure, setFailure] = useState('')
  const [history, setHistory] = useState<number[]>([])
  const [pending, setPending] = useState(false)
  useEffect(() => {
    let active = true
    let timer: ReturnType<typeof setTimeout>
    async function sample() {
      try {
        if (!document.hidden) {
          const value = await desktop.dashboard()
          if (active) {
            setData(value)
            if (value.totalRam !== null) {
              const sample = value.totalRam / 1048576
              setHistory(previous => [...previous.slice(-31), sample])
            }
          }
        }
      } catch (error) {
        if (active) setFailure(errorText(error, t('error')))
      } finally {
        if (active) timer = setTimeout(() => void sample(), 2000)
      }
    }
    void sample()
    return () => { active = false; clearTimeout(timer) }
  }, [t])
  async function update(task: () => Promise<void>) {
    if (pending) return
    setPending(true)
    try { await task(); setData(await desktop.dashboard()); setFailure('') }
    catch (error) { setFailure(errorText(error, t('error'))) }
    finally { setPending(false) }
  }
  if (!data) return <section className="tool-page"><h1>{t('performance')}</h1>
    {failure ? <p className="notice error" role="alert">{failure}</p> : <p className="empty" role="status">{t('loading')}</p>}
  </section>
  const active = data.sessions.filter(item => item.pid !== null).length
  const PowerIcon = data.battery ? Battery : Plug
  const scale = Math.ceil(Math.max(...history, 1) / 50) * 50
  const summary = [
    [t('totalRam'), mib(data.totalRam), MemoryStick],
    [t('coreCpu'), percent(data.coreCpu), Cpu],
    [t('active'), active, Film],
  ] as const
  return <section className="tool-page">
    <header className="page-heading"><h1>{t('performance')}</h1>
      <span className="status-chip"><PowerIcon />{t(data.battery ? 'battery' : 'ac')}</span></header>
    {failure && <p className="notice error" role="alert">{failure}</p>}
    <dl className="performance-summary">
      {summary.map(([label, value, Icon]) => <div className="panel performance-stat" key={label}>
        <span className="surface-icon"><Icon /></span><div><dt>{label}</dt><dd>{value}</dd></div>
      </div>)}
    </dl>
    <div className="performance-layout">
      <section className="panel performance-controls" aria-labelledby="playback-heading">
        <h2 id="playback-heading">{t('playbackControls')}</h2>
        <p className="muted playback-state"><Activity />{data.sessions.length ? data.sessions.map(item => t(item.status)).join(' · ') : t('noPlayback')}</p>
        <div className="field-grid">
          <label>{t('profile')} <select value={data.profile} disabled={pending} onChange={event => {
            const profile = event.target.value
            void update(() => desktop.profile(profile))
          }}>
            {['eco', 'balanced', 'quality', 'custom'].map(item => <option key={item} value={item}>{t(item)}</option>)}
          </select></label>
          {data.profile === 'custom' && <>
            <label>{t('resolution')} <select value={data.target.width} disabled={pending} onChange={event => {
              const width = Number(event.target.value)
              void update(() => desktop.customTarget({ ...data.target, width }))
            }}>
              {[1280, 1920, 2560, 3840].map(width => <option key={width} value={width}>{width} × {width * 9 / 16}</option>)}
            </select></label>
            <label>FPS <select value={data.target.fps} disabled={pending} onChange={event => {
              const fps = Number(event.target.value)
              void update(() => desktop.customTarget({ ...data.target, fps }))
            }}>
              {[15, 24, 30, 60].map(fps => <option key={fps}>{fps}</option>)}
            </select></label>
          </>}
        </div>
        <div className="button-row panel-actions">
          {controls.map(([action, Icon]) => <Button key={action} variant={action === 'stop' ? 'danger' : 'outline'} disabled={pending}
            aria-pressed={action === 'game' ? data.game : undefined}
            onClick={() => void update(() => desktop.playback(action))}><Icon />{t(action)}</Button>)}
        </div>
        {pending && <p role="status">{t('loading')}</p>}
      </section>
      <figure className="panel history-panel">
        <figcaption className="section-heading"><h2>{t('memoryHistory')}</h2>
          {history.length > 1 && <span className="muted">{t('sampleCount', { count: history.length })}</span>}
        </figcaption>
        {history.length > 1 ? <div className="history-chart">
          <div className="history-axis" aria-hidden="true"><span>{scale} MiB</span><span>{scale / 2} MiB</span><span>0 MiB</span></div>
          <div className="history" role="img" aria-label={t('memoryRange', {
            low: Math.min(...history).toFixed(1), high: Math.max(...history).toFixed(1),
          })}>
            {history.map((sample, index) => <span key={index} title={`${sample.toFixed(1)} MiB`} style={{ height: `${sample / scale * 100}%` }} />)}
          </div>
        </div> : <p className="empty">{t(data.totalRam === null ? 'noMemoryData' : 'collectingSamples')}</p>}
      </figure>
    </div>
    <section className="panel metric-details">
      <h2>{t('resourceDetails')}</h2>
      <dl>{[
        [t('coreRam'), mib(data.coreRam)], [t('playerRam'), mib(data.playerRam)],
        [t('webviewRam'), mib(data.webviewRam)], [t('playerCpu'), percent(data.playerCpu)],
        [t('gpu'), 'N/A'], [t('decoder'), 'N/A'],
      ].map(([label, value]) => <div key={label}><dt>{label}</dt><dd>{value}</dd></div>)}</dl>
    </section>
  </section>
}
