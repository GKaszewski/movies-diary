import confetti from "canvas-confetti"

const COLORS = ["#facc15", "#fde68a", "#38bdf8", "#f472b6", "#ffffff"]
const FULL_BURST = 140
const REDUCED_BURST = 50

function prefersReducedMotion(): boolean {
  return window.matchMedia("(prefers-reduced-motion: reduce)").matches
}

// Set by lib/effects.ts on devices that struggle with heavy effects.
function hasReducedEffects(): boolean {
  return document.documentElement.dataset.effects === "reduced"
}

/** Two crossing bursts from the bottom corners; nothing when the user asked for less motion. */
export function burstConfetti(): void {
  if (prefersReducedMotion()) return
  const particleCount = hasReducedEffects() ? REDUCED_BURST : FULL_BURST
  const shared = {
    particleCount: particleCount / 2,
    spread: 70,
    startVelocity: 55,
    ticks: 180,
    colors: COLORS,
    zIndex: 9999,
  }
  void confetti({ ...shared, angle: 60, origin: { x: 0, y: 0.9 } })
  void confetti({ ...shared, angle: 120, origin: { x: 1, y: 0.9 } })
}
