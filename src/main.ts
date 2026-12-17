/**
 * Premium desktop splash — then opens the live TidyFlow web app.
 * Restores the last workspace URL so closing the app does not force logout/login.
 */

const DEFAULT_ORIGIN = "https://app.tidyflowapp.com"
const LAST_URL_KEY = "tidyflow-desktop-last-url"

const configured =
  (typeof window !== "undefined" &&
    (window as any).__TIDYFLOW_DESKTOP__?.appUrl) ||
  (import.meta as any).env?.VITE_TIDYFLOW_URL ||
  DEFAULT_ORIGIN

function resolveLaunchUrl(): string {
  let base = String(configured || DEFAULT_ORIGIN)
  try {
    const saved = localStorage.getItem(LAST_URL_KEY)
    if (saved && /^https:\/\/(app\.)?tidyflowapp\.com\//i.test(saved)) {
      // Prefer last in-app page over a forced /login
      if (!/\/login\/?$/i.test(saved)) base = saved
    }
  } catch {
    /* ignore */
  }

  try {
    const u = new URL(base, DEFAULT_ORIGIN)
    // If someone configured bare /login and we have a token, go to app root instead
    if (/\/login\/?$/i.test(u.pathname)) {
      try {
        const token =
          localStorage.getItem("authToken") || sessionStorage.getItem("authToken")
        if (token) {
          u.pathname = "/"
          u.search = ""
          u.hash = ""
        }
      } catch {
        /* ignore */
      }
    }
    u.searchParams.set("tf_desktop", "1")
    return u.toString()
  } catch {
    return `${DEFAULT_ORIGIN}/?tf_desktop=1`
  }
}

const STEPS = [
  "Preparing secure session",
  "Restoring your workspace",
  "Opening TidyFlow",
]

const root = document.querySelector("#app")
if (root) {
  root.innerHTML = `
    <main class="splash">
      <div class="splash__aurora" aria-hidden="true"></div>
      <div class="splash__orb splash__orb--a" aria-hidden="true"></div>
      <div class="splash__orb splash__orb--b" aria-hidden="true"></div>
      <div class="splash__card">
        <div class="splash__mark" aria-hidden="true">
          <img src="/brand-mark.png" alt="" onerror="this.style.display='none'" />
          <span class="splash__fallback">TF</span>
          <i class="splash__ring"></i>
        </div>
        <p class="splash__kicker">TIDYFLOW DESKTOP</p>
        <h1>Welcome back</h1>
        <p class="splash__sub">
          Loading your live workspace with a focused desktop experience.
        </p>
        <div class="splash__progress" role="progressbar" aria-valuemin="0" aria-valuemax="100" aria-valuenow="12">
          <div class="splash__progress-track"><i id="splash-fill"></i></div>
          <p class="splash__step" id="splash-step">${STEPS[0]}</p>
        </div>
        <div class="splash__dots" aria-hidden="true">
          <span></span><span></span><span></span>
        </div>
        <p class="splash__hint">Connecting to app.tidyflowapp.com</p>
      </div>
    </main>
  `
}

const fill = document.getElementById("splash-fill") as HTMLElement | null
const stepEl = document.getElementById("splash-step")
let progress = 8
let stepIdx = 0

const tick = window.setInterval(() => {
  progress = Math.min(96, progress + 7 + Math.random() * 8)
  if (fill) fill.style.width = `${progress}%`
  if (progress > 35 && stepIdx < 1) {
    stepIdx = 1
    if (stepEl) stepEl.textContent = STEPS[1]
  }
  if (progress > 70 && stepIdx < 2) {
    stepIdx = 2
    if (stepEl) stepEl.textContent = STEPS[2]
  }
}, 180)

window.setTimeout(() => {
  window.clearInterval(tick)
  if (fill) fill.style.width = "100%"
  if (stepEl) stepEl.textContent = STEPS[2]
  window.setTimeout(() => {
    window.location.replace(resolveLaunchUrl())
  }, 220)
}, 1800)
