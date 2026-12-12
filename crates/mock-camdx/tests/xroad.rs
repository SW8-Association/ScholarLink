//! The X-Road client (`camdx::XRoadRestClient`) against an in-process
//! mock-camdx: every persona, every failure mode, and the X-Road conventions.
#![allow(clippy::unwrap_used, clippy::many_single_char_names)]

use std::time::Duration;

use camdx::{DataExchange, Subject, XRoadConfig, XRoadRestClient};
use domain::{
    ConsentId, Evidence, Flag, Lookup, LookupState, PersonalId, PriorityBand, RecordKind,
    UnavailableReason, evaluate, fixtures,
};
use mock_camdx::{MockConfig, RunningMock, Seed, start};
use uuid::Uuid;

async fn mock() -> RunningMock {
    start(MockConfig::for_tests(), Seed::embedded().unwrap())
        .await
        .unwrap()
}

fn client(base_url: &str) -> XRoadRestClient {
    let mut cfg = XRoadConfig::new(base_url);
    cfg.timeout = Duration::from_millis(300);
    XRoadRestClient::new(cfg).unwrap()
}

fn subject(key: &str) -> Subject {
    let seed = Seed::embedded().unwrap();
    Subject::new(PersonalId::new(
        seed.persona_by_key(key).unwrap().personal_id.clone(),
    ))
}

fn consent() -> ConsentId {
    ConsentId(Uuid::now_v7())
}

async fn evidence(c: &XRoadRestClient, key: &str) -> Evidence {
    let s = subject(key);
    let k = consent();
    let (idpoor, exam, enrollment) = tokio::join!(
        c.idpoor(&s, &k),
        c.bacii(&s, &k, 2026),
        c.enrollment(&s, &k)
    );
    Evidence {
        idpoor,
        exam,
        enrollment,
    }
}

#[tokio::test]
async fn every_persona_returns_the_seeded_records_and_expected_evaluation() {
    let m = mock().await;
    let c = client(&m.base_url);
    let program = fixtures::moeys_program();

    for fx in fixtures::personas() {
        let ev = evidence(&c, fx.key).await;
        assert_eq!(ev.exam.data(), fx.evidence.exam.data(), "{}", fx.key);
        assert_eq!(
            ev.enrollment.data(),
            fx.evidence.enrollment.data(),
            "{}",
            fx.key
        );
        let got = evaluate(&program, &fx.declaration, &ev, fixtures::TODAY);
        let want = evaluate(&program, &fx.declaration, &fx.evidence, fixtures::TODAY);
        assert_eq!(got.flags, want.flags, "{}", fx.key);
        assert_eq!(got.priority, want.priority, "{}", fx.key);
        for record in [&ev.exam.source(), &ev.enrollment.source()] {
            assert!(record.service.starts_with("CAMDX-DEV/GOV/MOEYS/"));
        }
    }
}

#[tokio::test]
async fn verified_records_carry_distinct_xroad_message_ids() {
    let m = mock().await;
    let c = client(&m.base_url);
    let ev = evidence(&c, "sophea").await;
    let ids: Vec<&str> = [
        ev.idpoor.xroad_id(),
        ev.exam.xroad_id(),
        ev.enrollment.xroad_id(),
    ]
    .into_iter()
    .map(Option::unwrap)
    .collect();
    for id in &ids {
        assert!(Uuid::parse_str(id).is_ok(), "{id}");
    }
    assert_ne!(ids[0], ids[1]);
    assert_ne!(ids[1], ids[2]);
    assert_eq!(ev.idpoor.state(), LookupState::Verified);
    assert_eq!(
        ev.idpoor.source().service,
        "CAMDX-DEV/GOV/MOP/IDPOOR/household-status"
    );
}

#[tokio::test]
async fn dara_is_not_in_idpoor_and_gets_flagged() {
    let m = mock().await;
    let c = client(&m.base_url);
    let ev = evidence(&c, "dara").await;
    assert!(matches!(ev.idpoor, Lookup::NotFound { .. }));
    let e = evaluate(
        &fixtures::moeys_program(),
        &fixtures::dara().declaration,
        &ev,
        fixtures::TODAY,
    );
    assert_eq!(e.flags, vec![Flag::SelfDeclaredLowIncomeButNotInIdPoor]);
}

#[tokio::test]
async fn vichea_times_out_twice_then_recovers() {
    let m = mock().await;
    let c = client(&m.base_url);
    let s = subject("vichea");
    for attempt in 1..=2 {
        let l = c.idpoor(&s, &consent()).await;
        assert!(
            matches!(
                l,
                Lookup::Unavailable {
                    reason: UnavailableReason::Timeout,
                    retry_after_secs: Some(_),
                    ..
                }
            ),
            "attempt {attempt}: {l:?}"
        );
    }
    let l = c.idpoor(&s, &consent()).await;
    assert_eq!(
        l.data(),
        fixtures::vichea_recovered().evidence.idpoor.data()
    );

    let mut ev = evidence(&c, "vichea").await;
    ev.idpoor = l;
    let e = evaluate(
        &fixtures::moeys_program(),
        &fixtures::vichea().declaration,
        &ev,
        fixtures::TODAY,
    );
    assert!(e.all_clear(), "{e:?}");
    assert_eq!(e.priority, PriorityBand::Medium);

    // `just seed` resets the failure counters, so the demo can run again.
    m.state.reset();
    assert_eq!(
        c.idpoor(&s, &consent()).await.state(),
        LookupState::Unavailable
    );
}

#[tokio::test]
async fn a_service_outage_is_unavailable_and_retryable_until_it_comes_back() {
    let m = mock().await;
    let c = client(&m.base_url);
    let http = reqwest::Client::new();
    let down = http
        .post(format!("{}/admin/services/idpoor/down", m.base_url))
        .send()
        .await
        .unwrap();
    assert!(down.status().is_success());

    let l = c.idpoor(&subject("sophea"), &consent()).await;
    assert_eq!(
        l,
        Lookup::Unavailable {
            source: RecordKind::IdPoor.default_source(),
            reason: UnavailableReason::ServiceError,
            retry_after_secs: Some(5),
        }
    );
    // Other ministries are unaffected.
    assert_eq!(
        c.bacii(&subject("sophea"), &consent(), 2026).await.state(),
        LookupState::Verified
    );

    http.post(format!("{}/admin/services/idpoor/up", m.base_url))
        .send()
        .await
        .unwrap();
    assert_eq!(
        c.idpoor(&subject("sophea"), &consent()).await.state(),
        LookupState::Verified
    );
}

#[tokio::test]
async fn unknown_people_and_wrong_exam_years_are_not_found() {
    let m = mock().await;
    let c = client(&m.base_url);
    let nobody = Subject::new(PersonalId::new("999999999"));
    let k = consent();
    assert_eq!(c.idpoor(&nobody, &k).await.state(), LookupState::NotFound);
    assert_eq!(
        c.bacii(&nobody, &k, 2026).await.state(),
        LookupState::NotFound
    );
    assert_eq!(
        c.enrollment(&nobody, &k).await.state(),
        LookupState::NotFound
    );
    assert_eq!(
        c.bacii(&subject("sophea"), &k, 2019).await.state(),
        LookupState::NotFound
    );
}

#[tokio::test]
async fn query_flags_inject_failures() {
    let m = mock().await;
    let http = reqwest::Client::builder()
        .timeout(Duration::from_millis(300))
        .build()
        .unwrap();
    let url = |fail: &str| {
        format!(
            "{}/r1/CAMDX-DEV/GOV/MOEYS/EXAM/bacii-result?personal_id=120845123&year=2026&fail={fail}",
            m.base_url
        )
    };
    let get = |u: String| {
        http.get(u)
            .header("X-Road-Client", camdx::XROAD_CLIENT_ID)
            .header("X-ScholarLink-Consent", Uuid::now_v7().to_string())
            .send()
    };
    let r = get(url("503")).await.unwrap();
    assert_eq!(r.status(), 503);
    assert_eq!(r.headers()["retry-after"], "5");
    assert_eq!(
        r.headers()["x-road-error"],
        "Server.ServerProxy.ServiceUnavailable"
    );
    let r = get(url("not_found")).await.unwrap();
    assert_eq!(r.status(), 200);
    assert_eq!(
        r.json::<serde_json::Value>().await.unwrap(),
        serde_json::json!({ "found": false })
    );
    let err = get(url("timeout")).await.unwrap_err();
    assert!(err.is_timeout());
}

#[tokio::test]
async fn xroad_headers_are_enforced_and_returned() {
    let m = mock().await;
    let http = reqwest::Client::new();
    let url = format!(
        "{}/r1/CAMDX-DEV/GOV/MOP/IDPOOR/household-status?personal_id=120845123",
        m.base_url
    );

    // Missing X-Road-Client: 401 with an X-Road error.
    let r = http
        .get(&url)
        .header("X-ScholarLink-Consent", Uuid::now_v7().to_string())
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 401);
    assert_eq!(
        r.headers()["x-road-error"],
        "Client.InvalidClientIdentifier"
    );
    let body: serde_json::Value = r.json().await.unwrap();
    assert_eq!(body["type"], "Client.InvalidClientIdentifier");

    // Missing consent: 403.
    let r = http
        .get(&url)
        .header("X-Road-Client", camdx::XROAD_CLIENT_ID)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 403);
    assert_eq!(r.headers()["x-road-error"], "Client.ConsentMissing");

    // Unknown service: 404.
    let r = http
        .get(format!(
            "{}/r1/CAMDX-DEV/GOV/MOP/IDPOOR/everything",
            m.base_url
        ))
        .header("X-Road-Client", camdx::XROAD_CLIENT_ID)
        .header("X-ScholarLink-Consent", Uuid::now_v7().to_string())
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 404);
    assert_eq!(
        r.headers()["x-road-error"],
        "Server.ServerProxy.UnknownService"
    );

    // A good call echoes the request id and names the service.
    let r = http
        .get(&url)
        .header("X-Road-Client", camdx::XROAD_CLIENT_ID)
        .header("X-ScholarLink-Consent", Uuid::now_v7().to_string())
        .header("X-Road-Request-Id", "req-42")
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    assert_eq!(r.headers()["x-road-request-id"], "req-42");
    assert_eq!(
        r.headers()["x-road-service"],
        "CAMDX-DEV/GOV/MOP/IDPOOR/household-status"
    );
    assert_eq!(r.headers()["x-road-client"], camdx::XROAD_CLIENT_ID);
    assert!(Uuid::parse_str(r.headers()["x-road-id"].to_str().unwrap()).is_ok());
}

#[tokio::test]
async fn a_client_with_the_wrong_member_id_gets_bad_response_not_blame() {
    let m = mock().await;
    let mut cfg = XRoadConfig::new(&m.base_url);
    cfg.client_id = "CAMDX-DEV/COM/SOMEONE-ELSE/APP".into();
    let c = XRoadRestClient::new(cfg).unwrap();
    let l = c.idpoor(&subject("sophea"), &consent()).await;
    assert!(matches!(
        l,
        Lookup::Unavailable {
            reason: UnavailableReason::BadResponse,
            ..
        }
    ));
}

#[tokio::test]
async fn ping_reports_reachability() {
    let m = mock().await;
    assert!(client(&m.base_url).ping().await.is_ok());
    assert!(client("http://127.0.0.1:9").ping().await.is_err());
    let l = client("http://127.0.0.1:9")
        .idpoor(&subject("sophea"), &consent())
        .await;
    assert!(matches!(
        l,
        Lookup::Unavailable {
            reason: UnavailableReason::ServiceError,
            ..
        }
    ));
}
