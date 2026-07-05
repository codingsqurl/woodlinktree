# woodlinktree

The Woodchuckers link-in-bio page as one static Rust binary. Bilingual
(`/` EN, `/es` ES), brand-matched to [woodchuckertrees.com](https://woodchuckertrees.com):
same pine-glass look, safety-orange accents, Archivo + Big Shoulders faces.

## Stack

| Layer     | Choice                                                          |
| --------- | --------------------------------------------------------------- |
| Language  | Rust (edition 2021)                                              |
| Server    | axum                                                             |
| Templates | minijinja — both pages render once at startup                    |
| Assets    | rust-embed — CSS, JS, images, fonts compiled into the binary     |
| Deploy    | Fly.io single tiny machine, stops when idle (`fly.toml`)         |

No database, no email, no outbound calls — the standard stack's lettre/reqwest
are deliberately absent because nothing here sends or fetches anything.

## Routes

| Route             | What                                             |
| ----------------- | ------------------------------------------------ |
| `/`               | links page, English                              |
| `/es`             | links page, Spanish                              |
| `/qr.svg`         | the page's own QR code (see below)               |
| `/assets/{path}`  | embedded static assets, 1-week cache             |
| `/healthz`        | plain `ok` for the Fly check                     |
| anything else     | themed 404                                       |

## QR code

`/qr.svg` is generated at startup from `APP_BASE_URL` (set in `fly.toml`), so
moving to a custom domain regenerates it on the next deploy — no stale
committed image. Branded: solid rounded finder patterns, dotted pine data
modules, the tree mark centered (ECC level H absorbs it). Scannability is
verified against a real decoder — the shape choices are load-bearing:
finder patterns must stay solid (dot-styling them breaks the 1:1:3:1:1 run
detection) and the quiet zone must stay ≥4 modules (at 3, rotated scans die).
Verify after changes: render to PNG and run `zbarimg` on it, including a
±17° rotated copy. Print use: the SVG is vector — export at any size.

## Links data

Lives in `src/main.rs` (`bio_links`), ported from the site's `lib/links.ts`
including the placeholder filter: any payment button whose routing is still a
`YOUR_*` placeholder is dropped before render, so the page never shows a dead
or misrouting pay link. Fill in the real CashApp / Zelle / Apple Pay handles
and the buttons reappear. Copy-to-clipboard is the only JavaScript on the page.

## Running (KING runs this)

```sh
cargo run             # http://localhost:8080  (PORT env overrides)
cargo test            # renders both pages + checks embedded assets, no server
```

## Deploy

```sh
fly launch --no-deploy   # first time only, app name woodchuckers-links
fly deploy
```

## Notes

- Fonts are the same variable woff2 subsets the main site self-hosts
  (Archivo + Big Shoulders, SIL Open Font License). Copied from the site's
  build output so the two properties render identically.
- Security headers match the site's posture: strict CSP with everything
  self-hosted, `frame-ancestors 'none'`, nosniff, HSTS. No inline styles or
  scripts anywhere, so the CSP needs no nonces.
- Background image ships as AVIF/WebP/JPEG `image-set`, identical to the site.
