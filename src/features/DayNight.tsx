import { useEffect, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { Moon, Save, Sun, Sunrise, Sunset } from 'lucide-react'
import { Button } from '../components/ui/button'
import { desktop, errorText, type DayNightConfig, type Wallpaper } from '../services/desktop'

const phases = [['morning', Sunrise], ['afternoon', Sun], ['evening', Sunset], ['night', Moon]] as const
const defaults = [360, 720, 1080, 1320].map(minute => ({ minute, wallpaperId: 0 }))

export function DayNight({ wallpapers }: { wallpapers: Wallpaper[] }) {
  const { t } = useTranslation()
  const [config, setConfig] = useState<DayNightConfig>({ enabled: false, periods: defaults })
  const [failure, setFailure] = useState('')
  const [saving, setSaving] = useState(false)
  useEffect(() => {
    let active = true
    void desktop.dayNight().then(value => {
      if (active && value.periods.length === 4) setConfig(value)
    }, error => { if (active) setFailure(errorText(error, t('error'))) })
    return () => { active = false }
  }, [t])

  function change(index: number, update: Partial<DayNightConfig['periods'][number]>) {
    setConfig({ ...config, periods: config.periods.map((period, key) => key === index ? { ...period, ...update } : period) })
  }

  async function save() {
    setSaving(true)
    setFailure('')
    try { await desktop.saveDayNight(config) }
    catch (error) { setFailure(errorText(error, t('error'))) }
    finally { setSaving(false) }
  }

  return <section className="panel day-night">
    <header className="section-heading"><h2>{t('dayNight')}</h2>
      <label><input type="checkbox" checked={config.enabled} onChange={event => setConfig({ ...config, enabled: event.target.checked })} />{t('enabled')}</label>
    </header>
    <div className="schedule-grid">{config.periods.map((period, index) => {
      const [phase, Icon] = phases[index]
      return <div key={phase} className="schedule-card">
        <label><Icon />{t(phase)}
          <input className="field-input" type="time"
            value={`${String(Math.floor(period.minute / 60)).padStart(2, '0')}:${String(period.minute % 60).padStart(2, '0')}`}
            onChange={event => {
              if (!event.target.value) return
              const [hour, minute] = event.target.value.split(':').map(Number)
              change(index, { minute: hour * 60 + minute })
            }} />
        </label>
        <select aria-label={`${t('selectWallpaper')} · ${t(phase)}`} value={period.wallpaperId}
          onChange={event => change(index, { wallpaperId: Number(event.target.value) })}>
          <option value={0}>{t('selectWallpaper')}</option>
          {period.wallpaperId > 0 && !wallpapers.some(item => item.id === period.wallpaperId) && <option value={period.wallpaperId}>#{period.wallpaperId}</option>}
          {wallpapers.map(item => <option key={item.id} value={item.id}>{item.name}</option>)}
        </select>
      </div>
    })}</div>
    {failure && <p className="notice error" role="alert">{failure}</p>}
    <Button disabled={saving || config.periods.some(period => period.wallpaperId === 0)} aria-busy={saving} onClick={() => void save()}><Save />{t('save')}</Button>
  </section>
}
