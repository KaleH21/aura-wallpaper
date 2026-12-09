import { useCallback, useEffect, useRef, useState } from 'react'
import { desktop, type UpdateStatus } from '../services/desktop'

export function useUpdates(onAvailable: (version: string) => void) {
  const [result, setResult] = useState<UpdateStatus>()
  const [busy, setBusy] = useState<'check' | 'install'>()
  const [failed, setFailed] = useState(false)
  const operation = useRef(false)

  const check = useCallback(async (automatic = false) => {
    if (operation.current) return
    operation.current = true
    setBusy('check')
    setFailed(false)
    try {
      const next = await desktop.checkUpdate()
      setResult(next)
      if (automatic && next.status === 'available') onAvailable(next.version)
    } catch {
      setResult(undefined)
      setFailed(true)
    } finally {
      operation.current = false
      setBusy(undefined)
    }
  }, [onAvailable])

  useEffect(() => {
    const timer = window.setTimeout(() => void check(true), 3000)
    return () => window.clearTimeout(timer)
  }, [check])

  async function install() {
    if (operation.current || result?.status !== 'available') return
    operation.current = true
    setBusy('install')
    setFailed(false)
    try {
      await desktop.installUpdate(result.version)
    } catch {
      setResult(undefined)
      setFailed(true)
    } finally {
      operation.current = false
      setBusy(undefined)
    }
  }

  return { result, busy, failed, check, install }
}
