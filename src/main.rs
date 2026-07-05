// woodlinktree — the Woodchuckers link-in-bio page as one static Rust binary.
// axum serves two prerendered pages (/ EN, /es ES) plus embedded assets.
// Everything (template, CSS, JS, images, fonts) is compiled into the binary
// via rust-embed / include_str!, so the runtime image needs nothing on disk.

use axum::{
    extract::Path,
    http::{header, HeaderValue, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::get,
    Router,
};
use minijinja::{context, Environment};
use qrcode::{EcLevel, QrCode};
use rust_embed::RustEmbed;
use serde::Serialize;
use std::sync::LazyLock;

#[derive(RustEmbed)]
#[folder = "assets/"]
struct Assets;

// ── Links data ─────────────────────────────────────────────────────────────
// Ported from the site's lib/links.ts. A link with `href` is an anchor
// (external opens a new tab); one with `copy` and no href copies its value to
// the clipboard on tap (Zelle / Apple Pay have no shareable URL).
//
// Payment handles are public on purpose, but money goes wherever these point.
// The placeholder filter drops any pay button whose routing is still a
// YOUR_* placeholder, so the page never shows a dead or misrouting pay link.
// Fill in the real cashtag / Zelle / Apple Pay handle and it reappears.

const PHONE_DISPLAY: &str = "(719) 756-2597";
const PHONE_HREF: &str = "tel:+17197562597";
const IG_HANDLE: &str = "@woodchuckertrees";
const IG_URL: &str = "https://www.instagram.com/woodchuckertrees/";
const FB_HANDLE: &str = "Woodchuckertrees";
const FB_URL: &str = "https://www.facebook.com/profile.php?id=61591722568759";
const TT_HANDLE: &str = "@woodchuckertres";
const TT_URL: &str = "https://www.tiktok.com/@woodchuckertres";
const ND_HANDLE: &str = "Colorado Springs";
const ND_URL: &str = "https://nextdoor.com/page/woodchuckers-colorado-springs-co/";

#[derive(Serialize, Clone)]
struct Link {
    label: &'static str,
    sub: Option<&'static str>,
    href: Option<&'static str>,
    external: bool,
    copy: Option<&'static str>,
}

fn is_placeholder(v: Option<&str>) -> bool {
    v.is_some_and(|v| v.contains("$YOUR_") || v.contains("YOUR_"))
}

struct Dict {
    lang: &'static str,
    meta_title: &'static str,
    tagline: &'static str,
    hero: [&'static str; 3],
    website: &'static str,
    website_sub: &'static str,
    estimate: &'static str,
    estimate_sub: &'static str,
    call_text: &'static str,
    instagram: &'static str,
    facebook: &'static str,
    tiktok: &'static str,
    nextdoor: &'static str,
    cashapp: &'static str,
    zelle: &'static str,
    applepay: &'static str,
    tap_copy: &'static str,
    copied: &'static str,
    site_href: &'static str,
    estimate_href: &'static str,
    toggle_label: &'static str,
    toggle_href: &'static str,
    footer: &'static str,
    scan_to_share: &'static str,
    qr_alt: &'static str,
}

const EN: Dict = Dict {
    lang: "en",
    meta_title: "Woodchuckers | Links",
    tagline: "Contract Tree Climber · Colorado Springs",
    hero: ["Every way", "to reach", "Woodchuckers."],
    website: "Visit the website",
    website_sub: "woodchuckertrees.com",
    estimate: "Get a day rate",
    estimate_sub: "For tree companies",
    call_text: "Call or text",
    instagram: "Follow on Instagram",
    facebook: "Follow on Facebook",
    tiktok: "Follow on TikTok",
    nextdoor: "Find us on Nextdoor",
    cashapp: "Pay with CashApp",
    zelle: "Pay with Zelle",
    applepay: "Pay with Apple Pay",
    tap_copy: "tap to copy",
    copied: "Copied",
    site_href: "https://woodchuckertrees.com/",
    estimate_href: "https://woodchuckertrees.com/contract-climbing",
    toggle_label: "Español",
    toggle_href: "/es",
    footer: "Woodchuckers · Contract tree climbing · Colorado Springs",
    scan_to_share: "Scan to share",
    qr_alt: "QR code to this page",
};

const ES: Dict = Dict {
    lang: "es",
    meta_title: "Woodchuckers | Enlaces",
    tagline: "Escalador de Árboles por Contrato · Colorado Springs",
    hero: ["Todas las formas", "de contactar a", "Woodchuckers."],
    website: "Visitar el sitio web",
    website_sub: "woodchuckertrees.com",
    estimate: "Ver la tarifa por día",
    estimate_sub: "Para empresas de árboles",
    call_text: "Llame o escriba",
    instagram: "Síguenos en Instagram",
    facebook: "Síguenos en Facebook",
    tiktok: "Síguenos en TikTok",
    nextdoor: "Encuéntranos en Nextdoor",
    cashapp: "Pagar con CashApp",
    zelle: "Pagar con Zelle",
    applepay: "Pagar con Apple Pay",
    tap_copy: "toque para copiar",
    copied: "Copiado",
    site_href: "https://woodchuckertrees.com/es",
    estimate_href: "https://woodchuckertrees.com/es/contract-climbing",
    toggle_label: "English",
    toggle_href: "/",
    footer: "Woodchuckers · Escalada de árboles por contrato · Colorado Springs",
    scan_to_share: "Escanee para compartir",
    qr_alt: "Código QR de esta página",
};

fn bio_links(t: &Dict) -> Vec<Link> {
    let all = vec![
        Link { label: t.instagram, sub: Some(IG_HANDLE), href: Some(IG_URL), external: true, copy: None },
        Link { label: t.facebook, sub: Some(FB_HANDLE), href: Some(FB_URL), external: true, copy: None },
        Link { label: t.tiktok, sub: Some(TT_HANDLE), href: Some(TT_URL), external: true, copy: None },
        Link { label: t.nextdoor, sub: Some(ND_HANDLE), href: Some(ND_URL), external: true, copy: None },
        Link { label: t.website, sub: Some(t.website_sub), href: Some(t.site_href), external: true, copy: None },
        Link { label: t.estimate, sub: Some(t.estimate_sub), href: Some(t.estimate_href), external: true, copy: None },
        Link { label: t.call_text, sub: Some(PHONE_DISPLAY), href: Some(PHONE_HREF), external: false, copy: None },
        Link { label: t.cashapp, sub: Some("$YOUR_CASHTAG"), href: Some("https://cash.app/$YOUR_CASHTAG"), external: true, copy: None },
        Link { label: t.zelle, sub: Some(t.tap_copy), href: None, external: false, copy: Some("YOUR_ZELLE_PHONE_OR_EMAIL") },
        Link { label: t.applepay, sub: Some(t.tap_copy), href: None, external: false, copy: Some("YOUR_APPLEPAY_PHONE_OR_EMAIL") },
    ];
    all.into_iter()
        .filter(|l| !is_placeholder(l.href) && !is_placeholder(l.sub) && !is_placeholder(l.copy))
        .collect()
}

// ── QR code ────────────────────────────────────────────────────────────────
// The page's own "scan to share" code, generated at startup from APP_BASE_URL
// so a domain change regenerates it — no stale committed PNG. ECC level H
// tolerates 30% damage, so the tree mark can sit in the middle (it covers
// ~5% of the symbol). Modules stay deep pine on white: scanners binarize on
// luminance, and mid-luminance safety orange would read as noise.

fn base_url() -> String {
    std::env::var("APP_BASE_URL").unwrap_or_else(|_| "https://woodchuckers-links.fly.dev/".into())
}

static QR_SVG: LazyLock<String> = LazyLock::new(|| qr_svg(&base_url()));

fn qr_svg(url: &str) -> String {
    let code = QrCode::with_error_correction_level(url.as_bytes(), EcLevel::H).expect("qr encodes");
    let n = code.width() as i32;
    // Quiet zone: 4 modules, the spec minimum. Tested with zbar: at 3 the
    // symbol stops decoding under rotation; at 4 it matches a plain
    // reference QR's tolerance (scans to ±17°, 160px, blur, noise).
    let quiet = 4;
    let side = n + quiet * 2;

    // Center window for the mark: an odd count of modules ≈ 22% of the width.
    let logo_modules = (n * 22 / 100) | 1;
    let lo = (n - logo_modules) / 2;
    let hi = lo + logo_modules;

    let mut s = String::with_capacity(48 * 1024);
    s.push_str(&format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {side} {side}" role="img" aria-label="QR">"#
    ));
    // White card with the brand corner radius; also the quiet zone.
    s.push_str(&format!(
        r##"<rect width="{side}" height="{side}" rx="2.5" fill="#ffffff"/>"##
    ));
    // The three finder patterns render as SOLID layered squares, never as
    // dots: scanners detect them by 1:1:3:1:1 dark/light runs, and the
    // micro-gaps between styled dots break those runs (verified with zbar).
    let finder = |s: &mut String, fx: i32, fy: i32| {
        let (fx, fy) = (fx + quiet, fy + quiet);
        s.push_str(&format!(
            r##"<rect x="{fx}" y="{fy}" width="7" height="7" rx="1.6" fill="#06160d"/><rect x="{x1}" y="{y1}" width="5" height="5" rx="1" fill="#ffffff"/><rect x="{x2}" y="{y2}" width="3" height="3" rx=".7" fill="#06160d"/>"##,
            x1 = fx + 1, y1 = fy + 1, x2 = fx + 2, y2 = fy + 2
        ));
    };
    finder(&mut s, 0, 0);
    finder(&mut s, n - 7, 0);
    finder(&mut s, 0, n - 7);

    let in_finder =
        |x: i32, y: i32| (x < 7 && y < 7) || (x >= n - 7 && y < 7) || (x < 7 && y >= n - 7);

    // Data modules as rounded dots, grouped under a single fill.
    s.push_str(r##"<g fill="#06160d">"##);
    for y in 0..n {
        for x in 0..n {
            let in_window = x >= lo && x < hi && y >= lo && y < hi;
            if in_window || in_finder(x, y) || code[(x as usize, y as usize)] != qrcode::Color::Dark
            {
                continue;
            }
            s.push_str(&format!(
                r#"<rect x="{}.03" y="{}.03" width=".94" height=".94" rx=".22"/>"#,
                x + quiet,
                y + quiet
            ));
        }
    }
    s.push_str("</g>");
    // The tree mark (assets/favicon.svg shapes, 64-unit box) scaled into the
    // window, framed on a white rounded square so it never touches modules.
    let frame = logo_modules as f32 + 0.6;
    let fx = lo as f32 + quiet as f32 - 0.3;
    let scale = logo_modules as f32 / 64.0;
    s.push_str(&format!(
        r##"<rect x="{fx}" y="{fx}" width="{frame}" height="{frame}" rx="1.2" fill="#ffffff"/>"##
    ));
    s.push_str(&format!(
        r##"<g transform="translate({tx} {tx}) scale({scale})"><rect width="64" height="64" rx="14" fill="#14532d"/><rect x="29.5" y="42" width="5" height="13" rx="1" fill="#7c4a1e"/><path d="M32 9 L43 27 H37.5 L46 41 H18 L26.5 27 H21 Z" fill="#f59e0b"/></g>"##,
        tx = lo as f32 + quiet as f32
    ));
    s.push_str("</svg>");
    s
}

async fn qr() -> Response {
    (
        [
            (header::CONTENT_TYPE, "image/svg+xml".to_string()),
            (header::CACHE_CONTROL, "public, max-age=604800".to_string()),
        ],
        QR_SVG.clone(),
    )
        .into_response()
}

// ── Rendering ──────────────────────────────────────────────────────────────
// The pages are fully static, so both locales render exactly once at startup.

static PAGES: LazyLock<[String; 2]> = LazyLock::new(|| {
    let mut env = Environment::new();
    env.add_template("links", include_str!("../templates/links.html"))
        .expect("links.html parses");
    let tmpl = env.get_template("links").expect("template registered");
    let render = |t: &Dict| {
        tmpl.render(context! {
            lang => t.lang,
            meta_title => t.meta_title,
            tagline => t.tagline,
            hero => t.hero,
            copied => t.copied,
            toggle_label => t.toggle_label,
            toggle_href => t.toggle_href,
            footer => t.footer,
            scan_to_share => t.scan_to_share,
            qr_alt => t.qr_alt,
            links => bio_links(t),
        })
        .expect("links.html renders")
    };
    [render(&EN), render(&ES)]
});

async fn page_en() -> Html<&'static str> {
    Html(PAGES[0].as_str())
}

async fn page_es() -> Html<&'static str> {
    Html(PAGES[1].as_str())
}

async fn healthz() -> &'static str {
    "ok"
}

async fn asset(Path(path): Path<String>) -> Response {
    match Assets::get(&path) {
        Some(file) => {
            let mime = mime_guess::from_path(&path).first_or_octet_stream();
            (
                [
                    (header::CONTENT_TYPE, mime.as_ref().to_string()),
                    // Assets only change when the binary does; a week is safe.
                    (header::CACHE_CONTROL, "public, max-age=604800".to_string()),
                ],
                file.data,
            )
                .into_response()
        }
        None => not_found().await.into_response(),
    }
}

async fn not_found() -> impl IntoResponse {
    (
        StatusCode::NOT_FOUND,
        Html(
            r#"<!doctype html><html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>404 | Woodchuckers</title><link rel="stylesheet" href="/assets/style.css">
<link rel="icon" href="/assets/favicon.svg" type="image/svg+xml"></head>
<body><main class="wrap"><section class="panel"><p class="tagline">Woodchuckers</p>
<h1>That branch doesn&rsquo;t exist</h1>
<a class="btn" href="/"><span class="btn-label">Back to the links</span></a>
</section></main></body></html>"#,
        ),
    )
}

// Same security posture as the main site: strict CSP (everything self-hosted,
// no inline styles or scripts), no framing, no sniffing. Fly terminates TLS.
async fn security_headers(req: axum::extract::Request, next: Next) -> Response {
    let mut res = next.run(req).await;
    let h = res.headers_mut();
    h.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(
            "default-src 'none'; img-src 'self'; style-src 'self'; script-src 'self'; \
             font-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'",
        ),
    );
    h.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    h.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    h.insert(header::REFERRER_POLICY, HeaderValue::from_static("strict-origin-when-cross-origin"));
    h.insert(
        header::STRICT_TRANSPORT_SECURITY,
        HeaderValue::from_static("max-age=63072000; includeSubDomains"),
    );
    h.insert(
        header::HeaderName::from_static("permissions-policy"),
        HeaderValue::from_static("camera=(), microphone=(), geolocation=()"),
    );
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    // Render both locales without serving anything: template bugs and
    // placeholder leaks fail here instead of at boot.
    #[test]
    fn pages_render_and_filter_placeholders() {
        let [en, es] = &*PAGES;
        for (page, lang) in [(en, "en"), (es, "es")] {
            assert!(page.contains(&format!("<html lang=\"{lang}\">")));
            assert!(page.contains("Woodchuckers"));
            assert!(page.contains(PHONE_DISPLAY));
            assert!(page.contains("tel:+17197562597"));
            assert!(!page.contains("YOUR_"), "placeholder leaked into {lang} page");
        }
        assert!(en.contains("Get a day rate"));
        assert!(es.contains("Ver la tarifa por día"));
        assert!(en.contains("https://www.instagram.com/woodchuckertrees/"));
        assert!(en.contains("Follow on Instagram") && es.contains("Síguenos en Instagram"));
        assert!(en.contains("https://www.facebook.com/profile.php?id=61591722568759"));
        assert!(en.contains("Follow on Facebook") && es.contains("Síguenos en Facebook"));
        assert!(en.contains("https://www.tiktok.com/@woodchuckertres"));
        assert!(en.contains("Follow on TikTok") && es.contains("Síguenos en TikTok"));
        assert!(en.contains("https://nextdoor.com/page/woodchuckers-colorado-springs-co/"));
        assert!(en.contains("Find us on Nextdoor") && es.contains("Encuéntranos en Nextdoor"));
        assert!(!en.contains("utm_source"), "tracking param leaked into a link");
        assert!(en.contains("/qr.svg") && es.contains("/qr.svg"));
        assert!(en.contains("Scan to share") && es.contains("Escanee para compartir"));
        // Pay buttons are all placeholders right now, so none may render.
        assert!(!en.contains("CashApp"));
    }

    #[test]
    fn qr_renders_with_mark_and_modules() {
        let svg = &*QR_SVG;
        assert!(svg.starts_with("<svg"));
        // the tree mark is embedded
        assert!(svg.contains("#f59e0b") && svg.contains("#14532d"));
        // plenty of dark modules survive the logo window
        assert!(svg.matches("<rect x=").count() > 300, "too few modules");
    }

    #[test]
    fn embedded_assets_present() {
        for path in [
            "style.css",
            "copy.js",
            "favicon.svg",
            "apple-touch-icon.png",
            "img/background.avif",
            "img/background.webp",
            "img/background.jpg",
            "fonts/big-shoulders-var.woff2",
            "fonts/archivo-var.woff2",
        ] {
            assert!(Assets::get(path).is_some(), "missing embedded asset {path}");
        }
    }
}

#[tokio::main]
async fn main() {
    // Render both pages up front so a template bug fails the boot, not a request.
    LazyLock::force(&PAGES);

    // `--dump en|es|qr` prints the rendered page (or the QR SVG) and exits
    // without binding a port — for inspecting the real served output offline.
    let argv: Vec<String> = std::env::args().collect();
    if argv.get(1).map(|s| s.as_str()) == Some("--dump") {
        match argv.get(2).map(|s| s.as_str()) {
            Some("qr") => print!("{}", &*QR_SVG),
            Some("es") => print!("{}", PAGES[1]),
            _ => print!("{}", PAGES[0]),
        }
        return;
    }

    let app = Router::new()
        .route("/", get(page_en))
        .route("/es", get(page_es))
        .route("/qr.svg", get(qr))
        .route("/assets/{*path}", get(asset))
        .route("/healthz", get(healthz))
        .fallback(not_found)
        .layer(middleware::from_fn(security_headers));

    let port: u16 = std::env::var("PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(8080);
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port))
        .await
        .expect("bind");
    println!("woodlinktree listening on :{port}");
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
        .expect("server");
}
