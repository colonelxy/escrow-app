# Harold Achiando — Personal Site

Both files, personalized. Replace the two files in your `colonelxy.github.io` repo and you're live.

---

## File 1 — `index.html`

```html
<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>Harold Achiando — Smart Contract Security Auditor</title>
  <meta name="description" content="Harold Achiando — smart contract security auditor specializing in Solana, AI agents, and RWA. Audit portfolio, methodology, and reproducible findings.">
  <meta name="theme-color" content="#0d1117">

  <!-- Open Graph -->
  <meta property="og:title" content="Harold Achiando — Smart Contract Security Auditor">
  <meta property="og:description" content="Solana · AI Agents · RWA — audit portfolio and reproducible findings.">
  <meta property="og:type" content="website">
  <meta property="og:url" content="https://colonelxy.github.io">
  <meta property="og:image" content="https://colonelxy.github.io/og-image.png">
  <meta name="twitter:card" content="summary_large_image">
  <meta name="twitter:site" content="@colonelxy">
  <meta name="twitter:creator" content="@colonelxy">

  <!-- Favicon (inline SVG) -->
  <link rel="icon" href="data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 100 100'><rect width='100' height='100' rx='22' fill='%230d1117'/><text x='50' y='70' font-size='62' font-family='monospace' font-weight='bold' fill='%23a371f7' text-anchor='middle'>◈</text></svg>">

  <!-- Fonts -->
  <link rel="preconnect" href="https://fonts.googleapis.com">
  <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
  <link href="https://fonts.googleapis.com/css2?family=JetBrains+Mono:wght@400;500;600&display=swap" rel="stylesheet">

  <link rel="stylesheet" href="style.css">
</head>
<body>

  <!-- ═══════════════════════════════════════════════
       HEADER
       ═══════════════════════════════════════════════ -->
  <header class="site-header">
    <div class="container header-inner">
      <a href="#" class="brand">Harold Achiando</a>
      <nav class="nav">
        <a href="#findings">Findings</a>
        <a href="#domains">Domains</a>
        <a href="#methodology">Methodology</a>
        <a href="#contact">Contact</a>
      </nav>
    </div>
  </header>

  <main>

    <!-- ═══════════════════════════════════════════════
         HERO
         ═══════════════════════════════════════════════ -->
    <section class="hero">
      <div class="hero-grid" aria-hidden="true"></div>
      <div class="container hero-inner">
        <p class="eyebrow">
          <span class="status-dot"></span>
          Smart Contract Security Auditor
        </p>

        <h1 class="hero-title">
          Harold&nbsp;Achiando
        </h1>

        <p class="hero-subtitle">
          <span>Solana</span>
          <span class="sep">·</span>
          <span>AI Agents</span>
          <span class="sep">·</span>
          <span>RWA</span>
        </p>

        <p class="hero-lead">
          I audit Solana programs where the trust boundary has moved —
          into <strong>autonomous agents</strong> that hold signing authority,
          and into <strong>RWA tokens</strong> built on Token-2022 extensions.
          Account validation, checked arithmetic, and CPI safety are the floor,
          not the ceiling.
        </p>

        <div class="hero-cta">
          <a href="https://github.com/colonelxy/audit-portfolio" class="btn btn-primary">
            View audit portfolio
            <span class="arrow">→</span>
          </a>
          <a href="#contact" class="btn btn-ghost">
            Get in touch
          </a>
        </div>
      </div>
    </section>

    <!-- ═══════════════════════════════════════════════
         FEATURED FINDINGS
         ═══════════════════════════════════════════════ -->
    <section id="findings" class="section">
      <div class="container">
        <div class="section-head">
          <p class="section-eyebrow">// 01</p>
          <h2 class="section-title">Featured findings</h2>
          <p class="section-desc">
            The ones I'd want a reviewer to read first. Each with a reproducible proof of concept.
          </p>
        </div>

        <div class="findings-grid">

          <a class="finding-card" href="https://github.com/colonelxy/audit-portfolio/tree/main/competitive-audits/2027-03-arena-vault">
            <div class="finding-head">
              <span class="sev sev-high">High</span>
              <span class="finding-target">Arena · vault</span>
            </div>
            <h3 class="finding-title">Missing PDA validation on withdraw</h3>
            <p class="finding-desc">
              Any signer can drain any vault by passing a vault account belonging to a different user.
            </p>
            <div class="finding-foot">
              <span class="mono">2027-03</span>
              <span class="link-arrow">PoC →</span>
            </div>
          </a>

          <a class="finding-card" href="https://github.com/colonelxy/audit-portfolio/tree/main/shadow-audits/2027-04-agent-policy">
            <div class="finding-head">
              <span class="sev sev-high">High</span>
              <span class="finding-target">Shadow · agent-policy</span>
            </div>
            <h3 class="finding-title">No deterministic gate between LLM output and CPI</h3>
            <p class="finding-desc">
              Agent's proposed action reaches the on-chain program without an independent verifier.
            </p>
            <div class="finding-foot">
              <span class="mono">2027-04</span>
              <span class="link-arrow">Report →</span>
            </div>
          </a>

          <a class="finding-card" href="https://github.com/colonelxy/audit-portfolio/tree/main/shadow-audits/2027-02-rwa-mint">
            <div class="finding-head">
              <span class="sev sev-medium">Medium</span>
              <span class="finding-target">Shadow · rwa-mint</span>
            </div>
            <h3 class="finding-title">Permanent delegate not checked on thaw</h3>
            <p class="finding-desc">
              Issuer can reclaim any holder's tokens despite "self-custody" marketing claims.
            </p>
            <div class="finding-foot">
              <span class="mono">2027-02</span>
              <span class="link-arrow">Report →</span>
            </div>
          </a>

          <a class="finding-card" href="https://github.com/colonelxy/audit-portfolio/tree/main/competitive-audits/2027-05-arena-lend">
            <div class="finding-head">
              <span class="sev sev-medium">Medium</span>
              <span class="finding-target">Arena · lend</span>
            </div>
            <h3 class="finding-title">Rounding direction favors withdrawer</h3>
            <p class="finding-desc">
              One-unit dust per withdrawal is exploitable at scale against the lending pool.
            </p>
            <div class="finding-foot">
              <span class="mono">2027-05</span>
              <span class="link-arrow">PoC →</span>
            </div>
          </a>

        </div>
      </div>
    </section>

    <!-- ═══════════════════════════════════════════════
         DOMAINS
         ═══════════════════════════════════════════════ -->
    <section id="domains" class="section">
      <div class="container">
        <div class="section-head">
          <p class="section-eyebrow">// 02</p>
          <h2 class="section-title">What I audit</h2>
          <p class="section-desc">
            Three domains, one methodology: read the code, challenge the assumptions, prove the gap.
          </p>
        </div>

        <div class="domains-grid">

          <div class="domain">
            <div class="domain-icon" aria-hidden="true">
              <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
                <path d="M12 2L2 7l10 5 10-5-10-5z"/>
                <path d="M2 17l10 5 10-5"/>
                <path d="M2 12l10 5 10-5"/>
              </svg>
            </div>
            <h3 class="domain-title">Solana</h3>
            <p class="domain-desc">
              Anchor and native Rust. Account-first state machines, PDA validation,
              checked arithmetic, CPI safety — the audit surface a Solana program lives or dies on.
            </p>
          </div>

          <div class="domain">
            <div class="domain-icon" aria-hidden="true">
              <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
                <circle cx="12" cy="5" r="2"/>
                <circle cx="5" cy="19" r="2"/>
                <circle cx="19" cy="19" r="2"/>
                <path d="M12 7v6M12 13l-5 4M12 13l5 4"/>
              </svg>
            </div>
            <h3 class="domain-title">AI Agents</h3>
            <p class="domain-desc">
              Protocols where an LLM holds signing authority or triggers on-chain execution.
              Policy gates, prompt injection, memory persistence — the new trust boundary.
            </p>
          </div>

          <div class="domain">
            <div class="domain-icon" aria-hidden="true">
              <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
                <rect x="4" y="10" width="16" height="11" rx="2"/>
                <path d="M8 10V7a4 4 0 018 0v3"/>
                <circle cx="12" cy="15.5" r="1.5" fill="currentColor"/>
              </svg>
            </div>
            <h3 class="domain-title">RWA</h3>
            <p class="domain-desc">
              Token-2022 extensions, MPL-3643, and the off-chain assumptions that
              on-chain code cannot enforce. Permanent delegate, freeze authority,
              transfer hooks — audited both in code and in legal reality.
            </p>
          </div>

        </div>
      </div>
    </section>

    <!-- ═══════════════════════════════════════════════
         METHODOLOGY
         ═══════════════════════════════════════════════ -->
    <section id="methodology" class="section">
      <div class="container">
        <div class="section-head">
          <p class="section-eyebrow">// 03</p>
          <h2 class="section-title">Methodology</h2>
          <p class="section-desc">
            The three documents that make this portfolio specialist, not generalist.
          </p>
        </div>

        <div class="methodology-list">

          <a class="methodology-item" href="https://github.com/colonelxy/audit-portfolio/blob/main/methodology/solana-checklist.md">
            <div class="methodology-info">
              <span class="methodology-tag">Solana</span>
              <h3 class="methodology-title">Solana audit checklist</h3>
              <p class="methodology-desc">
                10 questions per handler — accounts, signers, PDAs, arithmetic,
                failure paths, CPI, state consistency, compute, RWA, agents.
              </p>
            </div>
            <span class="methodology-arrow">→</span>
          </a>

          <a class="methodology-item" href="https://github.com/colonelxy/audit-portfolio/blob/main/methodology/agent-security-framework.md">
            <div class="methodology-info">
              <span class="methodology-tag">Agents</span>
              <h3 class="methodology-title">Agent security framework</h3>
              <p class="methodology-desc">
                LLM → tool → program → state. Prompt injection surfaces, policy gates,
                memory persistence — what a pure smart-contract audit misses.
              </p>
            </div>
            <span class="methodology-arrow">→</span>
          </a>

          <a class="methodology-item" href="https://github.com/colonelxy/audit-portfolio/blob/main/methodology/rwa-token2022-controls.md">
            <div class="methodology-info">
              <span class="methodology-tag">RWA</span>
              <h3 class="methodology-title">RWA / Token-2022 control matrix</h3>
              <p class="methodology-desc">
                Permanent delegate, freeze authority, transfer hook, confidential transfers —
                who can call, what state changes, what assumption breaks.
              </p>
            </div>
            <span class="methodology-arrow">→</span>
          </a>

        </div>
      </div>
    </section>

    <!-- ═══════════════════════════════════════════════
         CONTACT
         ═══════════════════════════════════════════════ -->
    <section id="contact" class="section section-contact">
      <div class="container">
        <div class="contact-card">
          <div class="contact-copy">
            <p class="section-eyebrow">// 04</p>
            <h2 class="section-title">Get in touch</h2>
            <p class="section-desc">
              Available for Solana program audits, agent-driven protocol reviews,
              and RWA / Token-2022 token reviews.
            </p>
          </div>

          <div class="contact-links">
            <a href="mailto:harold2@proton.me" class="contact-link">
              <span class="contact-label">email</span>
              <span class="contact-value">harold2@proton.me</span>
            </a>
            <a href="https://x.com/colonelxy" class="contact-link" target="_blank" rel="noopener">
              <span class="contact-label">x</span>
              <span class="contact-value">@colonelxy</span>
            </a>
            <a href="https://github.com/colonelxy" class="contact-link" target="_blank" rel="noopener">
              <span class="contact-label">github</span>
              <span class="contact-value">colonelxy</span>
            </a>
            <a href="https://www.linkedin.com/in/colonelxy" class="contact-link" target="_blank" rel="noopener">
              <span class="contact-label">linkedin</span>
              <span class="contact-value">colonelxy</span>
            </a>
          </div>
        </div>
      </div>
    </section>

  </main>

  <!-- ═══════════════════════════════════════════════
       FOOTER
       ═══════════════════════════════════════════════ -->
  <footer class="site-footer">
    <div class="container footer-inner">
      <p>© 2026 Harold Achiando. A living index — every folder is a promise.</p>
      <p class="footer-meta">Built for GitHub Pages · No trackers · No cookies</p>
    </div>
  </footer>

</body>
</html>
```

---

## File 2 — `style.css`

Unchanged from the previous version — the styling has no placeholders. Keep it as-is:

```css
/* ═══════════════════════════════════════════════
   TOKENS
   ═══════════════════════════════════════════════ */
:root {
  --bg:            #0d1117;
  --bg-elevated:   #161b22;
  --bg-hover:      #1c2129;
  --border:        #30363d;
  --border-hover:  #484f58;

  --text:          #e6edf3;
  --text-muted:    #8b949e;
  --text-dim:      #6e7681;

  --accent:        #a371f7;
  --accent-dim:    rgba(163, 113, 247, 0.15);
  --accent-glow:   rgba(163, 113, 247, 0.35);

  --green:         #3fb950;
  --green-dim:     rgba(63, 185, 80, 0.15);
  --red:           #f85149;
  --red-dim:       rgba(248, 81, 73, 0.15);
  --orange:        #db6d28;
  --orange-dim:    rgba(219, 109, 40, 0.15);
  --yellow:        #d29922;
  --yellow-dim:    rgba(210, 153, 34, 0.15);
  --blue:          #58a6ff;

  --mono: ui-monospace, "JetBrains Mono", "SF Mono", Menlo, Consolas, monospace;
  --sans: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif;

  --radius: 8px;
  --radius-lg: 12px;
  --max-w: 960px;
}

/* ═══════════════════════════════════════════════
   RESET / BASE
   ═══════════════════════════════════════════════ */
*, *::before, *::after {
  box-sizing: border-box;
  margin: 0;
  padding: 0;
}

html {
  scroll-behavior: smooth;
  -webkit-text-size-adjust: 100%;
}

body {
  font-family: var(--sans);
  background: var(--bg);
  color: var(--text);
  font-size: 16px;
  line-height: 1.6;
  -webkit-font-smoothing: antialiased;
  -moz-osx-font-smoothing: grayscale;
  min-height: 100vh;
  overflow-x: hidden;
}

a {
  color: inherit;
  text-decoration: none;
}

strong {
  color: var(--text);
  font-weight: 600;
}

.container {
  max-width: var(--max-w);
  margin: 0 auto;
  padding: 0 2rem;
}

.mono {
  font-family: var(--mono);
  font-size: 0.875rem;
  color: var(--text-muted);
  letter-spacing: 0.02em;
}

/* ═══════════════════════════════════════════════
   HEADER
   ═══════════════════════════════════════════════ */
.site-header {
  position: sticky;
  top: 0;
  z-index: 50;
  background: rgba(13, 17, 23, 0.85);
  backdrop-filter: blur(12px);
  -webkit-backdrop-filter: blur(12px);
  border-bottom: 1px solid var(--border);
}

.header-inner {
  display: flex;
  align-items: center;
  justify-content: space-between;
  height: 60px;
}

.brand {
  font-family: var(--mono);
  font-size: 0.9rem;
  font-weight: 600;
  color: var(--text);
  letter-spacing: 0.02em;
  transition: color 0.2s ease;
}

.brand:hover {
  color: var(--accent);
}

.nav {
  display: flex;
  gap: 1.75rem;
}

.nav a {
  font-size: 0.875rem;
  color: var(--text-muted);
  transition: color 0.2s ease;
  font-weight: 500;
}

.nav a:hover {
  color: var(--text);
}

/* ═══════════════════════════════════════════════
   HERO
   ═══════════════════════════════════════════════ */
.hero {
  position: relative;
  padding: 7rem 0 5rem;
  overflow: hidden;
}

.hero-grid {
  position: absolute;
  inset: 0;
  background-image:
    linear-gradient(rgba(255, 255, 255, 0.025) 1px, transparent 1px),
    linear-gradient(90deg, rgba(255, 255, 255, 0.025) 1px, transparent 1px);
  background-size: 48px 48px;
  -webkit-mask-image: radial-gradient(ellipse 80% 60% at 50% 30%, black 20%, transparent 75%);
  mask-image: radial-gradient(ellipse 80% 60% at 50% 30%, black 20%, transparent 75%);
  pointer-events: none;
  z-index: 0;
}

.hero::before {
  content: '';
  position: absolute;
  top: -200px;
  left: 50%;
  transform: translateX(-50%);
  width: 700px;
  height: 700px;
  background: radial-gradient(circle, rgba(163, 113, 247, 0.12), transparent 65%);
  pointer-events: none;
  z-index: 0;
  animation: glow-drift 15s ease-in-out infinite alternate;
}

@keyframes glow-drift {
  from { transform: translateX(-50%) translateY(0); opacity: 0.7; }
  to   { transform: translateX(-50%) translateY(30px); opacity: 1; }
}

.hero-inner {
  position: relative;
  z-index: 1;
}

.eyebrow {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  font-family: var(--mono);
  font-size: 0.75rem;
  font-weight: 500;
  text-transform: uppercase;
  letter-spacing: 0.12em;
  color: var(--text-muted);
  margin-bottom: 1.5rem;
}

.status-dot {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: var(--green);
  box-shadow: 0 0 0 0 rgba(63, 185, 80, 0.6);
  animation: pulse 2.2s ease-out infinite;
}

@keyframes pulse {
  0%   { box-shadow: 0 0 0 0 rgba(63, 185, 80, 0.5); }
  70%  { box-shadow: 0 0 0 8px rgba(63, 185, 80, 0); }
  100% { box-shadow: 0 0 0 0 rgba(63, 185, 80, 0); }
}

.hero-title {
  font-size: clamp(2.5rem, 6vw, 4.25rem);
  font-weight: 700;
  letter-spacing: -0.03em;
  line-height: 1.05;
  color: var(--text);
  margin-bottom: 1rem;
}

.hero-subtitle {
  font-family: var(--mono);
  font-size: clamp(0.95rem, 1.5vw, 1.125rem);
  color: var(--accent);
  font-weight: 500;
  letter-spacing: 0.03em;
  margin-bottom: 2rem;
}

.hero-subtitle .sep {
  color: var(--text-dim);
  margin: 0 0.5rem;
}

.hero-lead {
  font-size: 1.0625rem;
  color: var(--text-muted);
  max-width: 620px;
  line-height: 1.75;
  margin-bottom: 2.5rem;
}

.hero-lead strong {
  color: var(--text);
}

.hero-cta {
  display: flex;
  gap: 0.75rem;
  flex-wrap: wrap;
}

/* ═══════════════════════════════════════════════
   BUTTONS
   ═══════════════════════════════════════════════ */
.btn {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.75rem 1.25rem;
  font-size: 0.9375rem;
  font-weight: 500;
  border-radius: var(--radius);
  border: 1px solid var(--border);
  transition: all 0.2s ease;
  font-family: var(--sans);
  cursor: pointer;
  white-space: nowrap;
}

.btn-primary {
  background: var(--accent);
  color: #ffffff;
  border-color: var(--accent);
}

.btn-primary:hover {
  background: #b78cff;
  border-color: #b78cff;
  transform: translateY(-1px);
  box-shadow: 0 8px 20px rgba(163, 113, 247, 0.3);
}

.btn-primary .arrow {
  transition: transform 0.2s ease;
}

.btn-primary:hover .arrow {
  transform: translateX(3px);
}

.btn-ghost {
  background: transparent;
  color: var(--text);
  border-color: var(--border);
}

.btn-ghost:hover {
  background: var(--bg-elevated);
  border-color: var(--border-hover);
}

/* ═══════════════════════════════════════════════
   SECTION PATTERN
   ═══════════════════════════════════════════════ */
.section {
  padding: 5rem 0;
  border-top: 1px solid var(--border);
}

.section-head {
  margin-bottom: 3rem;
  max-width: 640px;
}

.section-eyebrow {
  font-family: var(--mono);
  font-size: 0.8125rem;
  font-weight: 500;
  color: var(--accent);
  margin-bottom: 0.75rem;
  letter-spacing: 0.04em;
}

.section-title {
  font-size: clamp(1.75rem, 3vw, 2.25rem);
  font-weight: 700;
  letter-spacing: -0.02em;
  color: var(--text);
  margin-bottom: 0.75rem;
  line-height: 1.2;
}

.section-desc {
  font-size: 1rem;
  color: var(--text-muted);
  line-height: 1.65;
}

/* ═══════════════════════════════════════════════
   FINDINGS
   ═══════════════════════════════════════════════ */
.findings-grid {
  display: grid;
  grid-template-columns: repeat(2, 1fr);
  gap: 1rem;
}

.finding-card {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
  background: var(--bg-elevated);
  border: 1px solid var(--border);
  border-radius: var(--radius-lg);
  padding: 1.5rem;
  min-height: 210px;
  transition: all 0.25s cubic-bezier(0.4, 0, 0.2, 1);
  position: relative;
  overflow: hidden;
}

.finding-card::before {
  content: '';
  position: absolute;
  top: 0;
  left: 0;
  right: 0;
  height: 1px;
  background: linear-gradient(90deg, transparent, var(--accent), transparent);
  opacity: 0;
  transition: opacity 0.25s ease;
}

.finding-card:hover {
  border-color: var(--accent);
  transform: translateY(-2px);
  background: var(--bg-hover);
  box-shadow: 0 10px 30px rgba(0, 0, 0, 0.4);
}

.finding-card:hover::before {
  opacity: 1;
}

.finding-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
  flex-wrap: wrap;
}

.sev {
  font-family: var(--mono);
  font-size: 0.6875rem;
  font-weight: 600;
  letter-spacing: 0.06em;
  text-transform: uppercase;
  padding: 0.25rem 0.625rem;
  border-radius: 4px;
  border: 1px solid;
}

.sev-high {
  background: var(--orange-dim);
  color: var(--orange);
  border-color: rgba(219, 109, 40, 0.3);
}

.sev-medium {
  background: var(--yellow-dim);
  color: var(--yellow);
  border-color: rgba(210, 153, 34, 0.3);
}

.sev-critical {
  background: var(--red-dim);
  color: var(--red);
  border-color: rgba(248, 81, 73, 0.3);
}

.finding-target {
  font-family: var(--mono);
  font-size: 0.8125rem;
  color: var(--text-muted);
  letter-spacing: 0.01em;
}

.finding-title {
  font-size: 1.0625rem;
  font-weight: 600;
  line-height: 1.4;
  color: var(--text);
  letter-spacing: -0.01em;
}

.finding-desc {
  font-size: 0.9375rem;
  color: var(--text-muted);
  line-height: 1.6;
  flex-grow: 1;
}

.finding-foot {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding-top: 0.75rem;
  border-top: 1px solid var(--border);
  margin-top: 0.25rem;
}

.link-arrow {
  font-family: var(--mono);
  font-size: 0.8125rem;
  color: var(--accent);
  font-weight: 500;
  transition: transform 0.2s ease;
}

.finding-card:hover .link-arrow {
  transform: translateX(3px);
}

/* ═══════════════════════════════════════════════
   DOMAINS
   ═══════════════════════════════════════════════ */
.domains-grid {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 1rem;
}

.domain {
  background: var(--bg-elevated);
  border: 1px solid var(--border);
  border-radius: var(--radius-lg);
  padding: 1.75rem;
  transition: all 0.25s ease;
}

.domain:hover {
  border-color: var(--border-hover);
  transform: translateY(-2px);
}

.domain-icon {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 40px;
  height: 40px;
  border-radius: var(--radius);
  background: var(--accent-dim);
  color: var(--accent);
  margin-bottom: 1rem;
  border: 1px solid rgba(163, 113, 247, 0.2);
}

.domain-title {
  font-size: 1.125rem;
  font-weight: 600;
  color: var(--text);
  margin-bottom: 0.5rem;
  letter-spacing: -0.01em;
}

.domain-desc {
  font-size: 0.9375rem;
  color: var(--text-muted);
  line-height: 1.65;
}

/* ═══════════════════════════════════════════════
   METHODOLOGY
   ═══════════════════════════════════════════════ */
.methodology-list {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}

.methodology-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1.5rem;
  padding: 1.5rem 1.75rem;
  background: var(--bg-elevated);
  border: 1px solid var(--border);
  border-radius: var(--radius-lg);
  transition: all 0.25s ease;
}

.methodology-item:hover {
  border-color: var(--accent);
  background: var(--bg-hover);
  transform: translateX(4px);
}

.methodology-info {
  flex-grow: 1;
  min-width: 0;
}

.methodology-tag {
  display: inline-block;
  font-family: var(--mono);
  font-size: 0.6875rem;
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.08em;
  color: var(--accent);
  background: var(--accent-dim);
  padding: 0.1875rem 0.5rem;
  border-radius: 4px;
  margin-bottom: 0.625rem;
}

.methodology-title {
  font-size: 1.0625rem;
  font-weight: 600;
  color: var(--text);
  margin-bottom: 0.375rem;
  letter-spacing: -0.01em;
}

.methodology-desc {
  font-size: 0.9375rem;
  color: var(--text-muted);
  line-height: 1.55;
}

.methodology-arrow {
  font-family: var(--mono);
  font-size: 1.25rem;
  color: var(--accent);
  flex-shrink: 0;
  transition: transform 0.2s ease;
}

.methodology-item:hover .methodology-arrow {
  transform: translateX(4px);
}

/* ═══════════════════════════════════════════════
   CONTACT
   ═══════════════════════════════════════════════ */
.section-contact {
  padding-bottom: 6rem;
}

.contact-card {
  background: var(--bg-elevated);
  border: 1px solid var(--border);
  border-radius: var(--radius-lg);
  padding: 2.5rem;
  display: grid;
  grid-template-columns: 1.2fr 1fr;
  gap: 3rem;
  align-items: center;
  position: relative;
  overflow: hidden;
}

.contact-card::before {
  content: '';
  position: absolute;
  top: -100px;
  right: -100px;
  width: 300px;
  height: 300px;
  background: radial-gradient(circle, rgba(163, 113, 247, 0.08), transparent 70%);
  pointer-events: none;
}

.contact-copy .section-title {
  margin-bottom: 0.75rem;
}

.contact-links {
  display: flex;
  flex-direction: column;
  gap: 0.875rem;
  position: relative;
  z-index: 1;
}

.contact-link {
  display: flex;
  align-items: center;
  gap: 1rem;
  padding: 0.875rem 1rem;
  background: var(--bg);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  transition: all 0.2s ease;
}

.contact-link:hover {
  border-color: var(--accent);
  background: var(--bg-hover);
}

.contact-label {
  font-family: var(--mono);
  font-size: 0.75rem;
  font-weight: 500;
  text-transform: uppercase;
  letter-spacing: 0.08em;
  color: var(--text-dim);
  min-width: 60px;
}

.contact-value {
  font-family: var(--mono);
  font-size: 0.875rem;
  color: var(--text);
  font-weight: 500;
}

/* ═══════════════════════════════════════════════
   FOOTER
   ═══════════════════════════════════════════════ */
.site-footer {
  border-top: 1px solid var(--border);
  padding: 2rem 0;
  background: var(--bg-elevated);
}

.footer-inner {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  flex-wrap: wrap;
}

.footer-inner p {
  font-size: 0.875rem;
  color: var(--text-muted);
}

.footer-meta {
  font-family: var(--mono);
  font-size: 0.8125rem !important;
  color: var(--text-dim) !important;
}

/* ═══════════════════════════════════════════════
   RESPONSIVE
   ═══════════════════════════════════════════════ */
@media (max-width: 820px) {
  .findings-grid {
    grid-template-columns: 1fr;
  }

  .domains-grid {
    grid-template-columns: 1fr;
  }

  .contact-card {
    grid-template-columns: 1fr;
    gap: 2rem;
    padding: 2rem;
  }

  .methodology-item {
    flex-direction: column;
    align-items: flex-start;
    gap: 0.75rem;
    padding: 1.25rem 1.5rem;
  }

  .methodology-arrow {
    align-self: flex-end;
  }
}

@media (max-width: 640px) {
  .container {
    padding: 0 1.25rem;
  }

  .hero {
    padding: 4rem 0 3rem;
  }

  .section {
    padding: 3.5rem 0;
  }

  .site-header {
    position: static;
  }

  .nav {
    gap: 1rem;
  }

  .nav a {
    font-size: 0.8125rem;
  }

  .header-inner {
    height: 52px;
  }

  .hero-cta {
    flex-direction: column;
    align-items: stretch;
  }

  .btn {
    justify-content: center;
  }

  .contact-card {
    padding: 1.5rem;
  }

  .contact-link {
    padding: 0.75rem 0.875rem;
  }

  .contact-label {
    min-width: 50px;
    font-size: 0.6875rem;
  }

  .contact-value {
    font-size: 0.8125rem;
  }

  .footer-inner {
    flex-direction: column;
    align-items: flex-start;
    gap: 0.5rem;
  }
}

/* ═══════════════════════════════════════════════
   REDUCED MOTION
   ═══════════════════════════════════════════════ */
@media (prefers-reduced-motion: reduce) {
  *, *::before, *::after {
    animation-duration: 0.01ms !important;
    animation-iteration-count: 1 !important;
    transition-duration: 0.01ms !important;
  }
  html {
    scroll-behavior: auto;
  }
}
```

---

## File 3 — `robots.txt`

```
User-agent: *
Allow: /

Sitemap: https://colonelxy.github.io/sitemap.xml
```

---

## File 4 — `sitemap.xml`

```xml
<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
  <url>
    <loc>https://colonelxy.github.io/</loc>
    <lastmod>2026-12-16</lastmod>
    <changefreq>monthly</changefreq>
    <priority>1.0</priority>
  </url>
</urlset>
```

---

## Deploy in 4 commands

```bash
# 1. Create the repo on GitHub named exactly: colonelxy.github.io
# 2. Clone it
git clone https://github.com/colonelxy/colonelxy.github.io.git
cd colonelxy.github.io

# 3. Drop the four files above into the root (index.html, style.css, robots.txt, sitemap.xml)

# 4. Push
git add .
git commit -m "initial site"
git push origin main
```

Live at **https://colonelxy.github.io** in ~60 seconds. No settings toggles needed — GitHub auto-detects `colonelxy.github.io` repos.

---

## One thing to check: LinkedIn URL

Your LinkedIn URL is likely `https://www.linkedin.com/in/colonelxy` — but LinkedIn sometimes appends a numeric suffix or uses a different slug than your handle. **Open your profile and copy the URL from the browser**, then verify the `contact-link` in `index.html` matches exactly. If it's different (e.g., `harold-achiando` instead of `colonelxy`), update that one line:

```html
<a href="https://www.linkedin.com/in/YOUR-ACTUAL-SLUG" class="contact-link" target="_blank" rel="noopener">
```

---

## After deploy — the 30-second test

Open **https://colonelxy.github.io** on your phone. Ask yourself:

1. **Does the name show up first?** — "Harold Achiando" should be the largest thing on screen. ✓
2. **Are the three domains visible without scrolling?** — "Solana · AI Agents · RWA" in the purple mono line. ✓
3. **Is the portfolio link obvious?** — the purple "View audit portfolio →" button. ✓

If yes to all three, the site is doing its job.

---

## Optional: custom domain later

If you buy `haroldachiando.xyz` (or `.dev`), the swap takes 5 minutes:

1. Add a `CNAME` file at the repo root with just:
   ```
   haroldachiando.xyz
   ```
2. Replace `colonelxy.github.io` with `haroldachiando.xyz` in:
   - `<meta property="og:url">` and `<meta property="og:image">` in `index.html`
   - `robots.txt`
   - `sitemap.xml`
3. In **Settings → Pages → Custom domain**, enter `haroldachiando.xyz` and save.
4. At your DNS provider: A records to GitHub Pages' four IPs, or CNAME `www` → `colonelxy.github.io`.
5. Wait for HTTPS to provision, then enable **Enforce HTTPS**.

Everything else stays the same. The site works identically on either URL.
