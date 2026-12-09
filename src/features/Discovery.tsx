import { useEffect, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { Compass, Download, ExternalLink, Link, RotateCcw, X } from 'lucide-react'
import { Button } from '../components/ui/button'
import { desktop, errorText, type Provider, type Transfer } from '../services/desktop'

const isActive = (transfer: Transfer) => ['queued', 'downloading'].includes(transfer.status)

export default function Discovery({ downloads }: { downloads: boolean }) {
  const { t } = useTranslation()
  const [providers, setProviders] = useState<Provider[]>([])
  const [transfers, setTransfers] = useState<Transfer[]>([])
  const [url, setUrl] = useState('')
  const [failure, setFailure] = useState('')
  const [loadFailure, setLoadFailure] = useState('')
  const [busy, setBusy] = useState<string>()
  const [loading, setLoading] = useState(true)

  useEffect(() => {
    let active = true
    let timer: ReturnType<typeof setTimeout>
    async function refresh() {
      try {
        if (downloads) {
          const value = await desktop.downloads()
          if (active) setTransfers(value)
        } else {
          const value = await desktop.providers()
          if (active) setProviders(value)
        }
        if (active) setLoadFailure('')
      } catch (error) {
        if (active) setLoadFailure(errorText(error, t('error')))
      } finally {
        if (active) setLoading(false)
        if (active && downloads) timer = setTimeout(() => void refresh(), 1800)
      }
    }
    void refresh()
    return () => { active = false; clearTimeout(timer) }
  }, [downloads, t])

  async function run(action: string, task: () => Promise<unknown>) {
    if (busy) return
    setBusy(action)
    setFailure('')
    try { await task(); if (downloads) setTransfers(await desktop.downloads()) }
    catch (error) { setFailure(errorText(error, t('error'))) }
    finally { setBusy(undefined) }
  }

  const active = transfers.filter(isActive)
  const history = transfers.filter(transfer => !isActive(transfer))

  return <section className="tool-page">
    <header className="page-heading"><div><h1>{t(downloads ? 'downloads' : 'discover')}</h1>
      {!downloads && <p>{t('discoverHelp')}</p>}</div></header>
    {failure && <p className="notice error" role="alert">{failure}</p>}
    {loadFailure && <p className="notice error" role="alert">{loadFailure}</p>}
    {downloads ? <>
      <form className="panel download-entry" onSubmit={event => {
        event.preventDefault()
        void run('new', async () => { await desktop.download(url.trim()); setUrl('') })
      }}>
        <div className="panel-heading"><span className="surface-icon"><Link /></span><div>
          <h2><label htmlFor="download-url">{t('mediaUrl')}</label></h2><p id="download-help" className="muted">{t('downloadHelp')}</p>
        </div></div>
        <div className="download-form">
          <input id="download-url" aria-describedby="download-help" className="field-input" type="url" required maxLength={2048}
            value={url} placeholder="https://" onChange={event => setUrl(event.target.value)} />
          <Button type="submit" disabled={Boolean(busy) || !url.trim()} aria-busy={busy === 'new'}><Download />{t('startDownload')}</Button>
        </div>
      </form>
      {loading && <p className="empty" role="status">{t('loading')}</p>}
      {!loading && !loadFailure && !transfers.length && <div className="empty"><Download /><h2>{t('noDownloads')}</h2></div>}
      {([['activeDownloads', active], ['downloadHistory', history]] as const).map(([heading, rows]) => rows.length > 0 &&
        <section className="panel download-group" key={heading} aria-label={t(heading)}>
          <header className="section-heading"><h2>{t(heading)}</h2><span className="status-chip">{rows.length}</span></header>
          <ul>{rows.map(transfer => <li className="transfer" key={transfer.id}>
            <span className="surface-icon"><Download /></span>
            <div className="transfer-main"><h3>{transfer.name}</h3>
              <p>{(transfer.downloadedBytes / 1048576).toFixed(2)} MiB
                {transfer.status === 'downloading' && ` · ${(transfer.bytesPerSecond / 1024).toFixed(0)} KiB/s`}</p></div>
            <span className="status-chip" data-state={transfer.status}>{t(transfer.status)}</span>
            <div className="transfer-action">
              {isActive(transfer) && <Button variant="ghost" disabled={Boolean(busy)} aria-busy={busy === String(transfer.id)}
                onClick={() => void run(String(transfer.id), () => desktop.downloadAction(transfer.id, 'cancel'))}><X />{t('cancel')}</Button>}
              {['cancelled', 'interrupted'].includes(transfer.status) && <Button variant="outline" disabled={Boolean(busy)} aria-busy={busy === String(transfer.id)}
                onClick={() => void run(String(transfer.id), () => desktop.downloadAction(transfer.id, 'retry'))}><RotateCcw />{t('retry')}</Button>}
            </div>
          </li>)}</ul>
        </section>)}
    </> : <>
      {loading && <p className="empty" role="status">{t('loading')}</p>}
      {!loading && !loadFailure && !providers.length && <div className="empty"><Compass /><h2>{t('noSources')}</h2></div>}
      <div className="source-grid">{providers.map(provider => <article className="panel source-card" key={provider.id}>
        <span className="surface-icon"><Compass /></span>
        <h2>{provider.name}</h2>
        <Button variant="outline" disabled={Boolean(busy)} aria-busy={busy === provider.id} onClick={() => void run(provider.id, () => desktop.openProvider(provider.id))}>
          <ExternalLink data-icon="inline-start" />{t('openSource')}
        </Button>
      </article>)}</div>
    </>}
  </section>
}
