import { useEffect, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { Compass, Download, ExternalLink, Link } from 'lucide-react'
import { Button } from '../components/ui/button'
import { desktop, errorText, type Provider, type Transfer } from '../services/desktop'

export default function Discovery({ downloads }: { downloads: boolean }) {
  const { t } = useTranslation()
  const [providers, setProviders] = useState<Provider[]>([])
  const [transfers, setTransfers] = useState<Transfer[]>([])
  const [url, setUrl] = useState('')
  const [failure, setFailure] = useState('')
  const [busy, setBusy] = useState(false)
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
      } catch (error) {
        if (active) setFailure(errorText(error, t('error')))
      } finally {
        if (active) setLoading(false)
        if (active && downloads) timer = setTimeout(() => void refresh(), 1800)
      }
    }
    void refresh()
    return () => { active = false; clearTimeout(timer) }
  }, [downloads, t])

  async function run(task: () => Promise<unknown>) {
    setBusy(true)
    setFailure('')
    try { await task(); if (downloads) setTransfers(await desktop.downloads()) }
    catch (error) { setFailure(errorText(error, t('error'))) }
    finally { setBusy(false) }
  }

  return <section className="tool-page">
    <header className="page-heading"><div><h1>{t(downloads ? 'downloads' : 'discover')}</h1>
      <p>{t(downloads ? 'downloadHelp' : 'discoverHelp')}</p></div></header>
    {failure && <p className="notice error" role="alert">{failure}</p>}
    {downloads ? <>
      <form className="panel download-form" onSubmit={event => {
        event.preventDefault()
        if (busy) return
        void run(async () => { await desktop.download(url); setUrl('') })
      }}>
        <label>{t('mediaUrl')} <input className="field-input" type="url" required maxLength={2048} value={url} onChange={event => setUrl(event.target.value)} /></label>
        <Button type="submit" disabled={busy || !url.trim()}><Link />{t('add')}</Button>
      </form>
      {loading && <p className="empty" role="status">{t('loading')}</p>}
      {!loading && !failure && !transfers.length && <div className="empty"><Download /><h2>{t('noDownloads')}</h2></div>}
      {transfers.map(transfer => <article className="transfer" key={transfer.id}>
        <span className="surface-icon"><Download /></span>
        <div className="transfer-main"><h2>{transfer.name}</h2>
          <p>{(transfer.downloadedBytes / 1048576).toFixed(2)} MiB
            {transfer.status === 'downloading' && ` · ${(transfer.bytesPerSecond / 1024).toFixed(0)} KiB/s`}</p></div>
        <span className="status-chip" data-state={transfer.status}>{t(transfer.status)}</span>
        {['queued', 'downloading'].includes(transfer.status) && <Button variant="ghost" disabled={busy}
          onClick={() => void run(() => desktop.downloadAction(transfer.id, 'cancel'))}>{t('cancel')}</Button>}
        {['cancelled', 'interrupted'].includes(transfer.status) && <Button variant="outline" disabled={busy}
          onClick={() => void run(() => desktop.downloadAction(transfer.id, 'retry'))}>{t('retry')}</Button>}
      </article>)}
    </> : <>
      {loading && <p className="empty" role="status">{t('loading')}</p>}
      {!loading && !failure && !providers.length && <div className="empty"><Compass /><h2>{t('noSources')}</h2></div>}
      <div className="source-grid">{providers.map(provider => <article className="panel source-card" key={provider.id}>
        <span className="surface-icon"><Compass /></span>
        <h2>{provider.name}</h2>
        <Button variant="outline" disabled={busy} onClick={() => void run(() => desktop.openProvider(provider.id))}>
          <ExternalLink data-icon="inline-start" />{t('openSource')}
        </Button>
      </article>)}</div>
    </>}
  </section>
}
