import { Languages, Laptop, Moon, Power, Sun } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import type { Preferences } from '../services/desktop'
import { Button } from '../components/ui/button'
import type { useUpdates } from './useUpdates'

const themes = [['light', Sun], ['dark', Moon], ['system', Laptop]] as const
const languages = ['', 'en', 'vi'] as const

export default function Settings({ preferences, disabled, saving, save, updates }: {
  preferences: Preferences
  disabled: boolean
  saving: boolean
  save: (value: Preferences) => void
  updates: ReturnType<typeof useUpdates>
}) {
  const { t } = useTranslation()
  return <section className="tool-page">
    <h1>{t('settings')}</h1>
    <section className="panel settings-appearance">
      <h2>{t('appearance')}</h2>
      <fieldset className="theme-options" disabled={disabled}>
        <legend className="sr-only">{t('theme')}</legend>
        {themes.map(([theme, Icon]) => <label className="theme-option" key={theme}>
          <input type="radio" name="theme" value={theme} checked={preferences.theme === theme}
            onChange={() => save({ ...preferences, theme })} />
          <span className="theme-preview" data-mode={theme} aria-hidden="true"><i /><i /><i /></span>
          <span className="theme-label"><Icon />{t(theme)}</span>
        </label>)}
      </fieldset>
    </section>
    <div className="settings-grid">
      <label className="panel preference-row">
        <span className="surface-icon"><Languages /></span>
        <span className="preference-label">{t('language')}</span>
        <select disabled={disabled} value={preferences.language} onChange={event => {
          const language = languages.find(item => item === event.target.value)
          if (language !== undefined) save({ ...preferences, language })
        }}>
          <option value="">{t('system')}</option><option value="en">English</option><option value="vi">Tiếng Việt</option>
        </select>
      </label>
      <label className="panel preference-row">
        <span className="surface-icon"><Power /></span>
        <span className="preference-label">{t('autostart')}</span>
        <input className="toggle" type="checkbox" role="switch" checked={preferences.autostart} disabled={disabled}
          onChange={event => save({ ...preferences, autostart: event.target.checked })} />
      </label>
    </div>
    {saving && <p className="muted" role="status">{t('savingSettings')}</p>}
    <section className="panel settings-appearance" aria-labelledby="updates-title">
      <h2 id="updates-title">{t('updates')}</h2>
      <div className="button-row">
        <Button variant="outline" disabled={Boolean(updates.busy) || updates.result?.status === 'disabled'}
          onClick={() => void updates.check()}>{t('checkUpdates')}</Button>
        {updates.result?.status === 'available' && <Button disabled={Boolean(updates.busy)}
          onClick={() => void updates.install()}>{t('installUpdate')}</Button>}
      </div>
      <p className="muted" role="status">
        {updates.busy === 'check' ? t('checkingUpdates')
          : updates.busy === 'install' ? t('installingUpdate')
          : updates.failed ? t('updateFailed')
          : updates.result?.status === 'available' ? t('updateAvailable', { version: updates.result.version })
          : updates.result?.status === 'current' ? t('updateCurrent')
          : updates.result?.status === 'disabled' ? t('updateDisabled') : ''}
      </p>
    </section>
  </section>
}
