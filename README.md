# woodlinktree

The standalone Woodchuckers link-in-bio page. Static HTML + CSS + one tiny
script. No framework, no build step, no dependencies.

Design is distilled from the main site (the woodchuckers Next.js port): same
pine palette, same self-hosted Archivo / Big Shoulders faces, the same
Liquid-Glass panel material as the site heroes, and the same link buttons as
the site's `/links` page. English at `/`, Spanish at `/es/`.

## Layout

```
index.html        English page
es/index.html     Spanish page
css/style.css     all styling (tokens + glass recipe from the main site)
js/links.js       tap-to-copy for payment handles (page works with JS off)
img/              backdrop (avif/webp/jpg), icons, og image, QR
fonts/            self-hosted woff2 (Archivo variable, Big Shoulders 800)
```

Total payload on a cold load is roughly 130KB with the AVIF backdrop. There
is nothing to install and nothing to compile.

## Serving

Any static file server pointed at the repo root. Paths are root-relative
(`/css/...`, `/img/...`), so the site must live at the root of its domain,
not under a subpath. Preview locally with any static server on a spare port.

## Editing the links

The buttons live directly in both `index.html` and `es/index.html` — edit the
anchor, keep the `link-label` / `link-sub` spans. Every change goes in BOTH
languages.

### Payment buttons (CashApp / Zelle / Apple Pay)

Same launch-safe rule as `lib/links.ts` in the main repo: a button with a
placeholder handle never ships. The payment buttons are parked inside an HTML
comment in both pages. To go live, replace `$YOUR_CASHTAG` /
`YOUR_ZELLE_PHONE_OR_EMAIL` / `YOUR_APPLEPAY_PHONE_OR_EMAIL` with the real
values and move the block out of the comment. Zelle and Apple Pay have no
shareable URL, so those are `<button data-copy="...">` — `js/links.js` copies
the handle to the clipboard on tap.

## Known follow-ups

- `img/qr-links.png` was copied from the main site and encodes the main
  site's `/links` URL. Once this page has its own domain, regenerate the QR
  to point here.
- The `og:image` URL is root-relative; most scrapers want an absolute URL.
  Set the final domain and prefix it when the site has a home.
