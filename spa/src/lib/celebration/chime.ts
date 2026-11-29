// A short rising "ta-da" synthesized with Web Audio, so no audio file ships.
// Browsers allow it here because it always follows the user's own tap.

type Note = { frequency: number; startsAt: number; lasts: number }

const TA_DA: Note[] = [
  { frequency: 659.25, startsAt: 0, lasts: 0.18 }, // E5
  { frequency: 987.77, startsAt: 0.12, lasts: 0.45 }, // B5
]
const PEAK_GAIN = 0.18
const ATTACK_SECONDS = 0.02

let context: AudioContext | null = null

function audioContext(): AudioContext | null {
  if (typeof window === "undefined" || !("AudioContext" in window)) return null
  context ??= new AudioContext()
  return context
}

function playNote(ctx: AudioContext, note: Note) {
  const start = ctx.currentTime + note.startsAt
  const oscillator = ctx.createOscillator()
  const gain = ctx.createGain()
  oscillator.type = "triangle"
  oscillator.frequency.value = note.frequency
  gain.gain.setValueAtTime(0, start)
  gain.gain.linearRampToValueAtTime(PEAK_GAIN, start + ATTACK_SECONDS)
  gain.gain.exponentialRampToValueAtTime(0.0001, start + note.lasts)
  oscillator.connect(gain).connect(ctx.destination)
  oscillator.start(start)
  oscillator.stop(start + note.lasts)
}

export function playChime(): void {
  const ctx = audioContext()
  if (!ctx) return
  void ctx.resume().then(() => TA_DA.forEach((note) => playNote(ctx, note)))
}
