import { AudioLines, Headphones, Minimize2, Youtube } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from '../components/ui/button'
import type { MusicSource } from '../stores/workspace'

export default function WhatsNew({ version, openMusic, openMini }: {
  version: string; openMusic: (source: MusicSource) => void; openMini: () => void
}) {
  const { t } = useTranslation()
  const features = [
    { key: 'Local', Icon: Headphones, action: () => openMusic('local') },
    { key: 'Mini', Icon: Minimize2, action: openMini },
    { key: 'YouTube', Icon: Youtube, action: () => openMusic('youtube') },
  ]
  return <section className="whats-new" aria-labelledby="whats-new-heading">
    <header className="whats-new-header">
      <span className="surface-icon"><AudioLines aria-hidden="true" /></span>
      <div><h2 id="whats-new-heading">{t('whatsNewHeading', { version })}</h2><p>{t('whatsNewIntro')}</p></div>
    </header>
    <div className="whats-new-grid">{features.map(({ key, Icon, action }) => <article key={key}>
      <Icon aria-hidden="true" /><h3>{t(`whatsNew${key}`)}</h3><p>{t(`whatsNew${key}Body`)}</p>
      <Button variant="outline" onClick={action}>{t(`whatsNew${key}Action`)}</Button>
    </article>)}</div>
  </section>
}
