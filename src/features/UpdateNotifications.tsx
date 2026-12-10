import { useRef } from 'react'
import { Bell, X } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from '../components/ui/button'
import type { useUpdates } from './useUpdates'

type UpdateProps = { updates: ReturnType<typeof useUpdates> }

export function UpdateControls({ updates }: UpdateProps) {
  const { t } = useTranslation()
  const { busy, failed, result } = updates
  const available = result?.status === 'available'

  return <>
    <p className="muted" role="status">
      {busy === 'check' ? t('checkingUpdates')
        : busy === 'install' ? t('installingUpdate')
        : failed ? t('updateFailed')
        : available ? t('updateAvailable', { version: result.version })
        : result?.status === 'current' ? t('updateCurrent')
        : result?.status === 'disabled' ? t('updateDisabled') : t('updateIdle')}
    </p>
    <div className="button-row">
      <Button variant="outline" disabled={Boolean(busy) || result?.status === 'disabled'}
        onClick={() => void updates.check()}>{t('checkUpdates')}</Button>
      {available && <Button disabled={Boolean(busy)}
        onClick={() => void updates.install()}>{t('installUpdate')}</Button>}
    </div>
  </>
}

export function UpdateNotifications({ updates }: UpdateProps) {
  const { t } = useTranslation()
  const dialog = useRef<HTMLDialogElement>(null)
  const { result } = updates
  const available = result?.status === 'available'
  const label = available
    ? t('updateNotificationAvailable', { version: result.version })
    : t('updateNotifications')

  return <>
    <Button className="update-bell" size="icon" variant="outline" aria-label={label} title={label}
      aria-haspopup="dialog" aria-controls="update-notifications" onClick={() => dialog.current?.showModal()}>
      <Bell aria-hidden="true" />
      {available && <span className="update-dot" aria-hidden="true" />}
    </Button>
    <dialog id="update-notifications" ref={dialog} className="update-dialog" aria-labelledby="update-notification-title">
      <div className="dialog-heading">
        <h2 id="update-notification-title">{t('updateNotifications')}</h2>
        <Button size="icon" variant="ghost" aria-label={t('close')} title={t('close')}
          onClick={() => dialog.current?.close()}><X aria-hidden="true" /></Button>
      </div>
      <div className="dialog-body">
        <UpdateControls updates={updates} />
      </div>
    </dialog>
  </>
}
