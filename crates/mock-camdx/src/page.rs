//! HTML for the simulated CamDigiKey pages. Seen in the demo: on-brand
//! (ink navy, warm paper, signal orange for the action), Khmer-first, and
//! clearly labelled as a simulation so it can never pass for the real service.

use std::fmt::Write as _;

use domain::Lang;

use crate::seed::SeedPersona;

/// Hidden parameters carried from the authorize request into the forms.
#[derive(Debug, Clone)]
pub struct AuthorizeParams {
    pub client_id: String,
    pub redirect_uri: String,
    pub state: String,
    pub nonce: Option<String>,
    pub lang: Lang,
}

/// Escapes text for HTML content and attribute values.
pub fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

/// Percent-encodes a query value.
fn enc(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(b));
        } else {
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

struct Copy {
    title: &'static str,
    badge: &'static str,
    heading: &'static str,
    lede: &'static str,
    claim_name: &'static str,
    claim_dob: &'static str,
    claim_id: &'static str,
    qr_title: &'static str,
    qr_note: &'static str,
    people: &'static str,
    approve_as: &'static str,
    cancel: &'static str,
    footer: &'static str,
    other_lang: &'static str,
    error_title: &'static str,
    error_body: &'static str,
}

const KM: Copy = Copy {
    title: "ចូលដោយប្រើ CamDigiKey (ការធ្វើត្រាប់)",
    badge: "ការធ្វើត្រាប់",
    heading: "បញ្ជាក់ថាជាអ្នក",
    lede: "ScholarLink សុំបញ្ជាក់អត្តសញ្ញាណរបស់អ្នក។ ប្រសិនបើអ្នកយល់ព្រម ScholarLink នឹងទទួលបាន៖",
    claim_name: "ឈ្មោះរបស់អ្នកជាអក្សរខ្មែរ និងអក្សរឡាតាំង",
    claim_dob: "ថ្ងៃខែឆ្នាំកំណើត និងភេទ",
    claim_id: "លេខអត្តសញ្ញាណប័ណ្ណ",
    qr_title: "ស្កេនជាមួយកម្មវិធី CamDigiKey",
    qr_note: "ការចូលតាម QR មិនមានក្នុងការធ្វើត្រាប់នេះទេ។ សូមជ្រើសរើសអ្នកប្រើខាងក្រោម។",
    people: "ជ្រើសរើសអ្នកប្រើសាកល្បង",
    approve_as: "យល់ព្រមជា",
    cancel: "បោះបង់ ហើយត្រឡប់ទៅ ScholarLink",
    footer: "នេះជាការធ្វើត្រាប់សម្រាប់ CamDX Hackathon ២០២៦។ វាមិនមែនជា CamDigiKey ពិតប្រាកដទេ ហើយមិនមានទិន្នន័យពិតទេ។",
    other_lang: "English",
    error_title: "តំណចូលនេះមិនត្រឹមត្រូវ",
    error_body: "កម្មវិធីដែលបញ្ជូនអ្នកមកទីនេះមិនបានចុះឈ្មោះជាមួយការធ្វើត្រាប់នេះទេ។ សូមត្រឡប់ទៅវិញ ហើយព្យាយាមម្តងទៀត។",
};

const EN: Copy = Copy {
    title: "Sign in with CamDigiKey (simulation)",
    badge: "Simulation",
    heading: "Confirm it’s you",
    lede: "ScholarLink is asking to confirm who you are. If you approve, ScholarLink will receive:",
    claim_name: "Your name in Khmer and Latin script",
    claim_dob: "Your date of birth and gender",
    claim_id: "Your ID card number",
    qr_title: "Scan with the CamDigiKey app",
    qr_note: "QR sign-in isn’t part of this simulation. Choose a person below.",
    people: "Choose a demo person",
    approve_as: "Approve as",
    cancel: "Cancel and return to ScholarLink",
    footer: "This is a simulation for the CamDX Hackathon 2026. It is not the real CamDigiKey and holds no real data.",
    other_lang: "ខ្មែរ",
    error_title: "This sign-in link isn’t valid",
    error_body: "The app that sent you here isn’t registered with this simulator. Go back and try again.",
};

const fn copy(lang: Lang) -> &'static Copy {
    match lang {
        Lang::Km => &KM,
        Lang::En => &EN,
    }
}

// Lucide icons (ISC licence), 24px grid, 2px stroke.
const ICON_SHIELD: &str = r#"<svg class="icon" viewBox="0 0 24 24" aria-hidden="true"><path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/><path d="m9 12 2 2 4-4"/></svg>"#;
const ICON_CHECK: &str =
    r#"<svg class="icon" viewBox="0 0 24 24" aria-hidden="true"><path d="M20 6 9 17l-5-5"/></svg>"#;
const ICON_CHEVRON: &str =
    r#"<svg class="icon" viewBox="0 0 24 24" aria-hidden="true"><path d="m9 18 6-6-6-6"/></svg>"#;
const ICON_INFO: &str = r#"<svg class="icon" viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="10"/><path d="M12 16v-4"/><path d="M12 8h.01"/></svg>"#;
const ICON_QR: &str = r#"<svg class="icon" viewBox="0 0 24 24" aria-hidden="true"><rect width="5" height="5" x="3" y="3" rx="1"/><rect width="5" height="5" x="16" y="3" rx="1"/><rect width="5" height="5" x="3" y="16" rx="1"/><path d="M21 16h-3a2 2 0 0 0-2 2v3"/><path d="M21 21v.01"/><path d="M12 7v3a2 2 0 0 1-2 2H7"/><path d="M3 12h.01"/><path d="M12 3h.01"/><path d="M12 16v.01"/><path d="M16 12h1"/><path d="M21 12v.01"/><path d="M12 21v-1"/></svg>"#;

const STYLE: &str = r#"
@font-face { font-family: "Kantumruy Pro"; font-style: normal; font-weight: 300 700; font-display: swap;
  src: url(/assets/fonts/KantumruyPro-khmer.woff2) format("woff2"); unicode-range: U+1780-17FF, U+19E0-19FF, U+200C-200D, U+25CC; }
@font-face { font-family: "Kantumruy Pro"; font-style: normal; font-weight: 300 700; font-display: swap;
  src: url(/assets/fonts/KantumruyPro-latin-ext.woff2) format("woff2"); unicode-range: U+0100-02BA, U+02BD-02C5, U+02C7-02CC, U+02CE-02D7, U+02DD-02FF, U+1E00-1E9F, U+2020, U+20A0-20AB, U+20AD-20C4, U+2113, U+2C60-2C7F, U+A720-A7FF; }
@font-face { font-family: "Kantumruy Pro"; font-style: normal; font-weight: 300 700; font-display: swap;
  src: url(/assets/fonts/KantumruyPro-latin.woff2) format("woff2"); unicode-range: U+0000-00FF, U+0131, U+0152-0153, U+02BB-02BC, U+02C6, U+02DA, U+02DC, U+2000-206F, U+20AC, U+2122, U+2212, U+FEFF, U+FFFD; }
:root {
  --ink: #13213f; --ink-muted: #4a5266; --paper: #f5f3ee; --surface: #fffdf9;
  --line: #d6d1c5; --line-strong: #a8a294; --orange: #e8833a; --orange-text: #a84e0b; --orange-wash: #fdf1e6;
  --radius: 12px; --ease-out: cubic-bezier(0.16, 1, 0.3, 1);
  color-scheme: light;
}
* { box-sizing: border-box; }
html { -webkit-text-size-adjust: 100%; }
body { margin: 0; background: var(--paper); color: var(--ink);
  font-family: "Kantumruy Pro", "Noto Sans Khmer", system-ui, sans-serif; font-size: 1rem; line-height: 1.7; }
::selection { background: #f6d3b5; color: var(--ink); }
.icon { width: 1.25em; height: 1.25em; flex: none; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
a { color: var(--ink); text-underline-offset: 0.2em; }
:focus-visible { outline: 3px solid var(--ink); outline-offset: 2px; border-radius: 4px; }
.bar { display: flex; align-items: center; justify-content: space-between; gap: 1rem;
  padding: 0.75rem 1.25rem; border-bottom: 1px solid var(--line); }
.brand { display: flex; align-items: center; gap: 0.5rem; font-weight: 600; }
.brand .icon { width: 1.5rem; height: 1.5rem; }
.badge { font-size: 0.8125rem; font-weight: 600; line-height: 1.6; color: var(--orange-text);
  border: 1px solid currentColor; border-radius: 999px; padding: 0.0625rem 0.625rem; }
.lang { display: inline-flex; align-items: center; min-height: 48px; padding: 0 0.25rem; font-weight: 500; }
.layout { max-width: 68rem; margin: 0 auto; padding: 1.75rem 1.25rem 2.5rem; display: grid; gap: 2.5rem; }
h1 { font-size: 1.75rem; line-height: 1.35; font-weight: 600; margin: 0 0 0.75rem; text-wrap: balance; }
h2 { font-size: 1.125rem; line-height: 1.5; font-weight: 600; margin: 0 0 1rem; }
:lang(km) h1, :lang(km) h2 { line-height: 1.6; }
.lede { margin: 0 0 1rem; max-width: 34rem; }
.claims { list-style: none; margin: 0 0 2rem; padding: 0; display: grid; gap: 0.5rem; }
.claims li { display: flex; gap: 0.625rem; align-items: flex-start; }
.claims .icon { margin-top: 0.3em; width: 1.125rem; height: 1.125rem; }
.qr { display: flex; gap: 1rem; align-items: center; padding-top: 1.5rem; border-top: 1px solid var(--line); }
.qr-box { width: 5.5rem; height: 5.5rem; flex: none; display: grid; place-items: center;
  border: 1.5px dashed var(--line-strong); border-radius: var(--radius); color: var(--ink-muted); }
.qr-box .icon { width: 2.25rem; height: 2.25rem; stroke-width: 1.5; }
.qr h2 { font-size: 1rem; margin: 0 0 0.25rem; }
.qr p { margin: 0; color: var(--ink-muted); font-size: 0.9375rem; }
.persona-list { list-style: none; margin: 0 0 1.25rem; padding: 0; display: grid; gap: 0.75rem; }
.persona-list form { margin: 0; }
.persona { width: 100%; min-height: 4.5rem; display: grid; grid-template-columns: 1fr auto;
  grid-template-areas: "who act" "meta act"; column-gap: 1rem; align-items: center; text-align: left;
  font: inherit; color: inherit; cursor: pointer; padding: 0.875rem 1rem;
  background: var(--surface); border: 1px solid var(--line); border-radius: var(--radius);
  transition: border-color 180ms var(--ease-out), background-color 180ms var(--ease-out); }
.persona:hover { border-color: var(--orange); background: var(--orange-wash); }
.persona:active { background: #fbe6d3; }
.persona:focus-visible { outline-offset: 3px; border-radius: var(--radius); }
.who { grid-area: who; display: flex; flex-wrap: wrap; align-items: baseline; column-gap: 0.625rem; }
.name { font-size: 1.125rem; font-weight: 600; }
.alt { font-size: 0.9375rem; color: var(--ink-muted); }
.meta { grid-area: meta; font-size: 0.875rem; color: var(--ink-muted); }
.act { grid-area: act; display: inline-flex; align-items: center; gap: 0.25rem;
  font-size: 0.9375rem; font-weight: 600; color: var(--orange-text); white-space: nowrap; }
.cancel { font: inherit; color: var(--ink); background: none; border: 0; padding: 0 0.25rem; min-height: 48px;
  text-decoration: underline; text-underline-offset: 0.2em; cursor: pointer; }
.note { max-width: 68rem; margin: 0 auto; padding: 1.25rem 1.25rem 2rem; display: flex; gap: 0.625rem;
  color: var(--ink-muted); font-size: 0.875rem; border-top: 1px solid var(--line); }
.note p { margin: 0; max-width: 46rem; }
.note .icon { margin-top: 0.25em; width: 1.125rem; height: 1.125rem; }
.error { max-width: 34rem; }
@media (max-width: 33.75rem) {
  .persona { grid-template-areas: "who act" "meta meta"; align-items: start; row-gap: 0.125rem; }
  .act { padding-top: 0.125rem; }
}
@media (max-width: 21.25rem) {
  .persona { grid-template-columns: 1fr; grid-template-areas: "who" "meta" "act"; }
}
@media (min-width: 54rem) {
  .layout { grid-template-columns: minmax(0, 5fr) minmax(0, 6fr); column-gap: 4rem; padding-top: 3rem; }
  h1 { font-size: 2.25rem; }
  .people h2 { margin-top: 0.625rem; }
}
@media (prefers-reduced-motion: reduce) { .persona { transition: none; } }
"#;

fn shell(lang: Lang, title: &str, switch_href: &str, body: &str) -> String {
    let c = copy(lang);
    let other = match lang {
        Lang::Km => Lang::En,
        Lang::En => Lang::Km,
    };
    format!(
        r#"<!doctype html>
<html lang="{tag}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="robots" content="noindex">
<title>{title}</title>
<link rel="preload" href="/assets/fonts/KantumruyPro-khmer.woff2" as="font" type="font/woff2" crossorigin>
<style>{STYLE}</style>
</head>
<body>
<header class="bar">
  <div class="brand">{ICON_SHIELD}<span>CamDigiKey</span><span class="badge">{badge}</span></div>
  <a class="lang" href="{switch_href}" hreflang="{other_tag}" lang="{other_tag}">{other_lang}</a>
</header>
{body}
<footer class="note">{ICON_INFO}<p>{footer}</p></footer>
</body>
</html>"#,
        tag = lang.tag(),
        title = esc(title),
        badge = esc(c.badge),
        other_tag = other.tag(),
        other_lang = esc(c.other_lang),
        switch_href = esc(switch_href),
        footer = esc(c.footer),
    )
}

fn hidden_fields(p: &AuthorizeParams) -> String {
    format!(
        r#"<input type="hidden" name="client_id" value="{}"><input type="hidden" name="redirect_uri" value="{}"><input type="hidden" name="state" value="{}"><input type="hidden" name="nonce" value="{}"><input type="hidden" name="lang" value="{}">"#,
        esc(&p.client_id),
        esc(&p.redirect_uri),
        esc(&p.state),
        esc(p.nonce.as_deref().unwrap_or("")),
        p.lang.tag(),
    )
}

/// The given name: the last word of a "Family Given" name.
fn given_name(full: &str) -> &str {
    full.split_whitespace().last().unwrap_or(full)
}

/// The persona picker shown at `/oauth/authorize`.
pub fn authorize_page(p: &AuthorizeParams, personas: &[SeedPersona]) -> String {
    let c = copy(p.lang);
    let other = match p.lang {
        Lang::Km => Lang::En,
        Lang::En => Lang::Km,
    };
    let switch_href = format!(
        "/oauth/authorize?response_type=code&client_id={}&redirect_uri={}&state={}&nonce={}&ui_locales={}",
        enc(&p.client_id),
        enc(&p.redirect_uri),
        enc(&p.state),
        enc(p.nonce.as_deref().unwrap_or("")),
        other.tag()
    );
    let hidden = hidden_fields(p);

    let mut rows = String::new();
    for persona in personas {
        let (primary, primary_lang, secondary, secondary_lang) = match p.lang {
            Lang::Km => (&persona.name.km, "km", &persona.name.en, "en"),
            Lang::En => (&persona.name.en, "en", &persona.name.km, "km"),
        };
        let _ = write!(
            rows,
            r#"<li><form method="post" action="/oauth/approve">{hidden}<button class="persona" type="submit" name="persona" value="{key}">
  <span class="who"><span class="name" lang="{primary_lang}">{primary}</span><span class="alt" lang="{secondary_lang}">{secondary}</span></span>
  <span class="meta">{province} · {scenario}</span>
  <span class="act">{approve} {given}{ICON_CHEVRON}</span>
</button></form></li>
"#,
            key = esc(&persona.key),
            primary = esc(primary),
            secondary = esc(secondary),
            province = esc(persona.province.get(p.lang)),
            scenario = esc(persona.scenario.get(p.lang)),
            approve = esc(c.approve_as),
            given = esc(given_name(primary)),
        );
    }

    let body = format!(
        r#"<main class="layout">
<section class="request" aria-labelledby="heading">
  <h1 id="heading">{heading}</h1>
  <p class="lede">{lede}</p>
  <ul class="claims">
    <li>{ICON_CHECK}<span>{claim_name}</span></li>
    <li>{ICON_CHECK}<span>{claim_dob}</span></li>
    <li>{ICON_CHECK}<span>{claim_id}</span></li>
  </ul>
  <div class="qr">
    <div class="qr-box">{ICON_QR}</div>
    <div><h2>{qr_title}</h2><p>{qr_note}</p></div>
  </div>
</section>
<section class="people" aria-labelledby="people-heading">
  <h2 id="people-heading">{people}</h2>
  <ul class="persona-list">
{rows}  </ul>
  <form method="post" action="/oauth/deny">{hidden}<button class="cancel" type="submit">{cancel}</button></form>
</section>
</main>"#,
        heading = esc(c.heading),
        lede = esc(c.lede),
        claim_name = esc(c.claim_name),
        claim_dob = esc(c.claim_dob),
        claim_id = esc(c.claim_id),
        qr_title = esc(c.qr_title),
        qr_note = esc(c.qr_note),
        people = esc(c.people),
        cancel = esc(c.cancel),
    );
    shell(p.lang, c.title, &switch_href, &body)
}

/// Shown when the authorize request is not from a registered client.
pub fn error_page(lang: Lang) -> String {
    let c = copy(lang);
    let other = match lang {
        Lang::Km => Lang::En,
        Lang::En => Lang::Km,
    };
    let body = format!(
        r#"<main class="layout"><section class="error" role="alert"><h1>{}</h1><p class="lede">{}</p></section></main>"#,
        esc(c.error_title),
        esc(c.error_body)
    );
    shell(
        lang,
        c.error_title,
        &format!("?ui_locales={}", other.tag()),
        &body,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_html_and_encodes_queries() {
        assert_eq!(
            esc(r#"<a href="x">&'"#),
            "&lt;a href=&quot;x&quot;&gt;&amp;&#39;"
        );
        assert_eq!(enc("http://a b/c?d=e"), "http%3A%2F%2Fa%20b%2Fc%3Fd%3De");
    }

    #[test]
    fn given_name_is_the_last_word() {
        assert_eq!(given_name("Chan Sophea"), "Sophea");
        assert_eq!(given_name("ចាន់ សុភា"), "សុភា");
        assert_eq!(given_name("Sophea"), "Sophea");
    }
}
