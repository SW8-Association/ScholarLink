//! The CamDigiKey client (`identity::CamDigiKeyClient`) against the
//! simulated CamDigiKey in mock-camdx: the full sign-in flow and its failures.
#![allow(clippy::unwrap_used)]

use std::time::Duration;

use domain::Lang;
use identity::{
    AuthorizeRequest, CamDigiKeyClient, CamDigiKeyConfig, IdentityError, IdentityProvider,
};
use mock_camdx::{MockConfig, RunningMock, Seed, start};
use reqwest::Url;
use reqwest::redirect::Policy;
use shared::Gender;

const REDIRECT: &str = "http://127.0.0.1:9/callback";

async fn mock() -> RunningMock {
    start(MockConfig::for_tests(), Seed::embedded().unwrap())
        .await
        .unwrap()
}

fn idp(m: &RunningMock, secret: &str) -> CamDigiKeyClient {
    CamDigiKeyClient::new(CamDigiKeyConfig {
        public_base_url: m.base_url.clone(),
        backchannel_base_url: m.base_url.clone(),
        issuer: m.base_url.clone(),
        client_id: "scholarlink-test".into(),
        client_secret: None,
        redirect_uri: REDIRECT.into(),
        id_token_secret: secret.into(),
        timeout: Duration::from_secs(3),
    })
    .unwrap()
}

fn browser() -> reqwest::Client {
    reqwest::Client::builder()
        .redirect(Policy::none())
        .build()
        .unwrap()
}

/// Opens the authorize page and approves as `persona`, returning `(code, state)`.
async fn approve_as(m: &RunningMock, persona: &str, nonce: &str) -> (String, String) {
    let client = idp(m, "test-secret");
    let url = client.authorize_url(&AuthorizeRequest {
        state: "st-1".into(),
        nonce: nonce.into(),
        lang: Lang::Km,
    });
    let page = browser().get(&url).send().await.unwrap();
    assert_eq!(page.status(), 200);
    let html = page.text().await.unwrap();
    assert!(html.contains(r#"<html lang="km">"#));
    assert!(html.contains("ការធ្វើត្រាប់"), "labelled as a simulation");
    assert!(html.contains("ចាន់ សុភា"));
    assert!(html.contains(r#"value="sophea""#));

    let resp = browser()
        .post(format!("{}/oauth/approve", m.base_url))
        .form(&[
            ("persona", persona),
            ("client_id", "scholarlink-test"),
            ("redirect_uri", REDIRECT),
            ("state", "st-1"),
            ("nonce", nonce),
            ("lang", "km"),
        ])
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 303);
    let location = Url::parse(resp.headers()["location"].to_str().unwrap()).unwrap();
    assert!(location.as_str().starts_with(REDIRECT));
    let get = |k: &str| {
        location
            .query_pairs()
            .find(|(key, _)| key == k)
            .map(|(_, v)| v.into_owned())
            .unwrap()
    };
    (get("code"), get("state"))
}

#[tokio::test]
async fn sophea_signs_in_and_the_identity_is_verified() {
    let m = mock().await;
    let (code, state) = approve_as(&m, "sophea", "nonce-1").await;
    assert_eq!(state, "st-1");
    let id = idp(&m, "test-secret")
        .exchange_code(&code, Some("nonce-1"))
        .await
        .unwrap();
    assert_eq!(id.sub, "cdk-0001-sophea");
    assert_eq!(id.personal_id.expose(), "120845123");
    assert_eq!(id.name.km, "ចាន់ សុភា");
    assert_eq!(id.name.en, "Chan Sophea");
    assert_eq!(id.dob, time::macros::date!(2008 - 04 - 14));
    assert_eq!(id.gender, Gender::Female);
    assert_eq!(format!("{:?}", id.personal_id), "PersonalId(•••• 5123)");
}

#[tokio::test]
async fn codes_are_single_use() {
    let m = mock().await;
    let (code, _) = approve_as(&m, "dara", "n").await;
    let client = idp(&m, "test-secret");
    assert!(client.exchange_code(&code, Some("n")).await.is_ok());
    assert_eq!(
        client.exchange_code(&code, Some("n")).await,
        Err(IdentityError::Rejected("invalid_grant".into()))
    );
    assert_eq!(
        client.exchange_code("made-up", None).await,
        Err(IdentityError::Rejected("invalid_grant".into()))
    );
}

#[tokio::test]
async fn nonce_and_signature_are_checked() {
    let m = mock().await;
    let (code, _) = approve_as(&m, "bopha", "right").await;
    assert_eq!(
        idp(&m, "test-secret")
            .exchange_code(&code, Some("wrong"))
            .await,
        Err(IdentityError::NonceMismatch)
    );
    let (code, _) = approve_as(&m, "bopha", "right").await;
    assert!(matches!(
        idp(&m, "a-different-key")
            .exchange_code(&code, Some("right"))
            .await,
        Err(IdentityError::InvalidToken(_))
    ));
}

#[tokio::test]
async fn unregistered_clients_and_redirects_get_an_error_page_not_a_redirect() {
    let m = mock().await;
    let b = browser();
    for query in [
        "response_type=code&client_id=evil&redirect_uri=http%3A%2F%2F127.0.0.1%3A9%2Fcallback&state=s",
        "response_type=code&client_id=scholarlink-test&redirect_uri=https%3A%2F%2Fevil.example%2Fcb&state=s",
        "response_type=token&client_id=scholarlink-test&redirect_uri=http%3A%2F%2F127.0.0.1%3A9%2Fcallback&state=s",
    ] {
        let r = b
            .get(format!("{}/oauth/authorize?{query}", m.base_url))
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), 400, "{query}");
        assert!(r.headers().get("location").is_none());
    }
    let r = b
        .post(format!("{}/oauth/approve", m.base_url))
        .form(&[
            ("persona", "sophea"),
            ("client_id", "scholarlink-test"),
            ("redirect_uri", "https://evil.example/cb"),
            ("state", "s"),
        ])
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 400);
}

#[tokio::test]
async fn cancelling_redirects_back_with_access_denied() {
    let m = mock().await;
    let r = browser()
        .post(format!("{}/oauth/deny", m.base_url))
        .form(&[
            ("client_id", "scholarlink-test"),
            ("redirect_uri", REDIRECT),
            ("state", "st-9"),
        ])
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 303);
    let loc = r.headers()["location"].to_str().unwrap();
    assert_eq!(
        loc,
        "http://127.0.0.1:9/callback?error=access_denied&state=st-9"
    );
}

#[tokio::test]
async fn the_page_switches_language_and_serves_its_fonts() {
    let m = mock().await;
    let url = idp(&m, "test-secret").authorize_url(&AuthorizeRequest {
        state: "s".into(),
        nonce: "n".into(),
        lang: Lang::En,
    });
    let html = browser()
        .get(&url)
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(html.contains(r#"<html lang="en">"#));
    assert!(html.contains("Confirm it’s you"));
    assert!(html.contains("Approve as Sophea"));
    assert!(html.contains("It is not the real CamDigiKey"));
    assert!(html.contains("ui_locales=km"), "offers Khmer");

    let font = browser()
        .get(format!(
            "{}/assets/fonts/KantumruyPro-khmer.woff2",
            m.base_url
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(font.status(), 200);
    assert_eq!(font.headers()["content-type"], "font/woff2");

    let disco: serde_json::Value = browser()
        .get(format!("{}/.well-known/openid-configuration", m.base_url))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(disco["issuer"], m.base_url);
}

#[tokio::test]
async fn persona_names_are_escaped_in_the_page() {
    let mut seed = Seed::embedded().unwrap();
    seed.personas[0].name.en = "<script>alert(1)</script> Sophea".into();
    let m = start(MockConfig::for_tests(), seed).await.unwrap();
    let url = idp(&m, "test-secret").authorize_url(&AuthorizeRequest {
        state: "\"><b>".into(),
        nonce: "n".into(),
        lang: Lang::En,
    });
    let html = browser()
        .get(&url)
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(!html.contains("<script>alert(1)"));
    assert!(html.contains("&lt;script&gt;"));
    assert!(!html.contains(r#""><b>"#));
}
