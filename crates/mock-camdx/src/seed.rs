//! `seed/personas.json`: the single source for the mock services and the
//! demo. The api may load it through this module for `api seed`.

use std::collections::HashMap;
use std::path::Path;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use time::Date;

use domain::{
    Declaration, Enrollment, ExamResult, IdPoorRecord, LocalizedText, PersonName, RecordKind, Role,
    ScholarshipProgram,
};
use shared::Gender;

/// The seed file compiled into the binary, so it runs from any directory.
pub const EMBEDDED: &str = include_str!("../../../seed/personas.json");

/// How a ministry service misbehaves for a persona.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FailureMode {
    /// Hang longer than the client's timeout.
    Timeout,
    /// Answer `503 Service Unavailable`.
    Unavailable,
    /// Answer "no record".
    NotFound,
}

impl FailureMode {
    /// Parses the `?fail=` query flag (`timeout`, `503`, `unavailable`, `not_found`).
    pub fn from_flag(flag: &str) -> Option<Self> {
        match flag {
            "timeout" => Some(Self::Timeout),
            "503" | "unavailable" => Some(Self::Unavailable),
            "not_found" | "404" => Some(Self::NotFound),
            _ => None,
        }
    }
}

/// Fail the first `times` calls (every call if `times` is absent), then recover.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FailureRule {
    pub mode: FailureMode,
    #[serde(default)]
    pub times: Option<u32>,
}

/// The records each ministry holds for a persona (`null` = no record).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeedRecords {
    pub idpoor: Option<IdPoorRecord>,
    pub bacii: Option<ExamResult>,
    pub enrollment: Option<Enrollment>,
}

/// A demo applicant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeedPersona {
    pub key: String,
    /// One-line description for the demo operator.
    pub scenario: LocalizedText,
    /// CamDigiKey subject id.
    pub sub: String,
    /// Fictional national id.
    pub personal_id: String,
    /// The person to use in the official sandbox, if any.
    #[serde(default)]
    pub sandbox_person_id: Option<String>,
    pub name: PersonName,
    pub dob: Date,
    pub gender: Gender,
    pub province: LocalizedText,
    pub declaration: Declaration,
    pub records: SeedRecords,
    #[serde(default)]
    pub failures: HashMap<RecordKind, FailureRule>,
}

/// A committee login (demo accounts on the `.test` domain).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeedCommitteeUser {
    pub email: String,
    pub name: PersonName,
    pub role: Role,
    pub password: String,
}

/// The whole seed file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Seed {
    pub programs: Vec<ScholarshipProgram>,
    pub personas: Vec<SeedPersona>,
    pub committee: Vec<SeedCommitteeUser>,
}

/// Why the seed could not be loaded.
#[derive(Debug, Error)]
pub enum SeedError {
    #[error("cannot read seed file {path}: {source}")]
    Read {
        path: String,
        source: std::io::Error,
    },
    #[error("invalid seed JSON: {0}")]
    Parse(#[from] serde_json::Error),
}

impl Seed {
    /// Parses seed JSON.
    pub fn parse(json: &str) -> Result<Self, SeedError> {
        Ok(serde_json::from_str(json)?)
    }

    /// The embedded seed.
    pub fn embedded() -> Result<Self, SeedError> {
        Self::parse(EMBEDDED)
    }

    /// Loads `path`, or the embedded seed when `None`.
    pub fn load(path: Option<&Path>) -> Result<Self, SeedError> {
        match path {
            None => Self::embedded(),
            Some(p) => {
                let json = std::fs::read_to_string(p).map_err(|source| SeedError::Read {
                    path: p.display().to_string(),
                    source,
                })?;
                Self::parse(&json)
            }
        }
    }

    pub fn persona_by_personal_id(&self, personal_id: &str) -> Option<&SeedPersona> {
        self.personas.iter().find(|p| p.personal_id == personal_id)
    }

    pub fn persona_by_key(&self, key: &str) -> Option<&SeedPersona> {
        self.personas.iter().find(|p| p.key == key)
    }

    /// National id → sandbox person id, for `camdx::SandboxClient`.
    pub fn sandbox_person_ids(&self) -> HashMap<String, String> {
        self.personas
            .iter()
            .filter_map(|p| {
                p.sandbox_person_id
                    .clone()
                    .map(|s| (p.personal_id.clone(), s))
            })
            .collect()
    }
}
