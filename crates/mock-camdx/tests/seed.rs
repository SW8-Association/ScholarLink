//! `seed/personas.json` must match `domain::fixtures` exactly, so the demo,
//! the mock and the domain tests all describe the same people.
#![allow(clippy::unwrap_used)]

use domain::{RecordKind, Role, fixtures};
use mock_camdx::Seed;
use mock_camdx::seed::FailureMode;

#[test]
fn seed_parses_and_matches_domain_fixtures() {
    let seed = Seed::embedded().unwrap();
    assert_eq!(seed.programs, vec![fixtures::moeys_program()]);

    let expected = fixtures::personas();
    assert_eq!(seed.personas.len(), expected.len());
    for fx in &expected {
        let p = seed.persona_by_key(fx.key).unwrap();
        assert_eq!(p.name, fx.name, "{}", fx.key);
        assert_eq!(p.province, fx.province, "{}", fx.key);
        assert_eq!(p.declaration, fx.declaration, "{}", fx.key);
        assert_eq!(
            p.records.bacii.as_ref(),
            fx.evidence.exam.data(),
            "{}",
            fx.key
        );
        assert_eq!(
            p.records.enrollment.as_ref(),
            fx.evidence.enrollment.data(),
            "{}",
            fx.key
        );
        // Vichea's fixture starts unavailable; the seed holds the record the
        // ministry returns once it recovers.
        if fx.key == "vichea" {
            assert_eq!(
                p.records.idpoor.as_ref(),
                fixtures::vichea_recovered().evidence.idpoor.data()
            );
        } else {
            assert_eq!(
                p.records.idpoor.as_ref(),
                fx.evidence.idpoor.data(),
                "{}",
                fx.key
            );
        }
    }
}

#[test]
fn seed_has_unique_ids_and_the_demo_failure() {
    let seed = Seed::embedded().unwrap();
    let mut ids: Vec<_> = seed.personas.iter().map(|p| &p.personal_id).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), seed.personas.len());
    let mut subs: Vec<_> = seed.personas.iter().map(|p| &p.sub).collect();
    subs.sort();
    subs.dedup();
    assert_eq!(subs.len(), seed.personas.len());

    let vichea = seed.persona_by_key("vichea").unwrap();
    let rule = vichea.failures[&RecordKind::IdPoor];
    assert_eq!(rule.mode, FailureMode::Timeout);
    assert_eq!(rule.times, Some(2));
    assert!(
        seed.personas
            .iter()
            .filter(|p| p.key != "vichea")
            .all(|p| p.failures.is_empty())
    );

    let roles: Vec<_> = seed
        .committee
        .iter()
        .map(|u| (u.email.as_str(), u.role))
        .collect();
    assert_eq!(
        roles,
        vec![
            ("reviewer@scholarlink.test", Role::Reviewer),
            ("chair@scholarlink.test", Role::Chair)
        ]
    );
    assert_eq!(
        seed.sandbox_person_ids()
            .get("120845123")
            .map(String::as_str),
        Some("PERSON-0048")
    );
}
