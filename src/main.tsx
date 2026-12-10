import { createRoot } from 'react-dom/client'
import { lazy, Suspense } from 'react'
import './i18n'
import './style.css'

const App = lazy(() => import('./app/App').then(module => ({ default: module.App })))
const MiniPlayer = lazy(() => import('./features/music/Player').then(module => ({ default: module.MiniPlayer })))

const root = document.getElementById('root')
if (root) {
  const mini = new URLSearchParams(window.location.search).has('music-mini')
  createRoot(root).render(<Suspense fallback={null}>{mini ? <MiniPlayer /> : <App />}</Suspense>)
}
