import { useSyncExternalStore } from "react"

// A per-device choice: whether sound is welcome depends on where the device is, so it
// is kept in this browser rather than synced with the account.
const STORAGE_KEY = "celebration_sound"
const listeners = new Set<() => void>()

export function isCelebrationSoundOn(): boolean {
  return localStorage.getItem(STORAGE_KEY) !== "off"
}

export function setCelebrationSoundOn(on: boolean): void {
  localStorage.setItem(STORAGE_KEY, on ? "on" : "off")
  listeners.forEach((notify) => notify())
}

function subscribe(notify: () => void) {
  listeners.add(notify)
  return () => listeners.delete(notify)
}

export function useCelebrationSound(): [boolean, (on: boolean) => void] {
  const on = useSyncExternalStore(subscribe, isCelebrationSoundOn)
  return [on, setCelebrationSoundOn]
}
