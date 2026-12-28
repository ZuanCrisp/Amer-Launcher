/**
 * Amer's opening, about two seconds: the glass, then the name. It stands in for Tequila's own film (splash.ts and
 * logo3d.ts there) and keeps its rules: any click or key ends it at once, and it is gone when a game starts or the
 * window is hidden. With reduced motion it only fades.
 */

let cut: (() => void) | null = null
let played = false

/** The opening: once per start of the launcher. */
export function playSignatureSplash(host: HTMLElement, logoUrl: string, backdropUrl?: string): void {
  if (!played) open(host, logoUrl, backdropUrl)
}

/** The same on demand, as often as asked for. */
export function replaySignatureSplash(host: HTMLElement, logoUrl: string, backdropUrl?: string): void {
  cut?.()
  open(host, logoUrl, backdropUrl)
}

function open(host: HTMLElement, logoUrl: string, backdropUrl?: string): void {
  const root = document.documentElement
  if (root.dataset.gameRunning === 'true') return
  played = true

  const splash = document.createElement('div')
  splash.id = 'teq-splash'
  splash.className = 'teq-splash amer-splash'
  splash.dataset.mode = 'still'
  splash.setAttribute('role', 'presentation')
  const picture = backdropUrl ? ` style="background-image:url('${backdropUrl}')"` : ''
  splash.innerHTML = `<div class="teq-splash-backdrop"${picture}></div><div class="teq-splash-vignette"></div>
    <div class="amer-splash-stage"><div class="teq-splash-glow" aria-hidden="true"></div>
      <img class="amer-splash-logo" src="${logoUrl}" alt="Amer Tequila" draggable="false" />
      <span class="amer-splash-line" aria-hidden="true"></span></div>
    <div class="teq-splash-skip">Click anywhere to skip</div>`

  let timer = 0
  let leaving = false
  const onKey = (event: KeyboardEvent): void => {
    if (['Shift', 'Control', 'Alt', 'AltGraph', 'Meta'].includes(event.key)) return
    // The key must not press a button behind the film as well. Shortcuts pass.
    if (!event.ctrlKey && !event.altKey && !event.metaKey) event.preventDefault()
    event.stopImmediatePropagation()
    skip()
  }
  const onHidden = (): void => {
    if (document.hidden) remove()
  }
  const game = new MutationObserver(() => {
    if (root.dataset.gameRunning === 'true') remove()
  })

  function remove(): void {
    window.clearTimeout(timer)
    leaving = true
    window.removeEventListener('keydown', onKey, true)
    document.removeEventListener('visibilitychange', onHidden)
    game.disconnect()
    splash.remove()
    if (cut === remove) cut = null
  }

  function leave(look: 'is-skip' | 'is-leaving', after: number): void {
    if (leaving) return
    leaving = true
    window.removeEventListener('keydown', onKey, true)
    window.clearTimeout(timer)
    splash.classList.add(look)
    timer = window.setTimeout(remove, after)
  }

  function skip(): void {
    leave('is-skip', 150)
  }

  window.addEventListener('keydown', onKey, true)
  splash.addEventListener('pointerdown', skip)
  document.addEventListener('visibilitychange', onHidden)
  game.observe(root, { attributes: true, attributeFilter: ['data-game-running'] })
  cut = remove
  host.appendChild(splash)
  timer = window.setTimeout(() => leave('is-leaving', 380), 1900)
}
