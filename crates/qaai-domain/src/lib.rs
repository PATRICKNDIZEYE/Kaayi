use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use url::Url;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub default_start_url: Url,
    pub created_at: DateTime<Utc>,
}

impl Project {
    pub fn new(input: CreateProjectRequest) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: input.name,
            slug: normalize_slug(&input.slug),
            default_start_url: input.default_start_url,
            created_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateProjectRequest {
    pub name: String,
    pub slug: String,
    pub default_start_url: Url,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestRun {
    pub id: Uuid,
    pub project_id: Uuid,
    pub environment_name: String,
    pub start_url: Url,
    pub actor_role: String,
    pub mode: RunMode,
    pub status: RunStatus,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
}

impl TestRun {
    pub fn queue(input: CreateTestRunRequest) -> Self {
        Self {
            id: Uuid::new_v4(),
            project_id: input.project_id,
            environment_name: input.environment_name,
            start_url: input.start_url,
            actor_role: input.actor_role,
            mode: input.mode,
            status: RunStatus::Queued,
            notes: input.notes,
            created_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateTestRunRequest {
    pub project_id: Uuid,
    pub environment_name: String,
    pub start_url: Url,
    pub actor_role: String,
    pub mode: RunMode,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunMode {
    Smoke,
    Regression,
    Uat,
    ExploratoryAssist,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunStatus {
    Queued,
    Running,
    Passed,
    Failed,
    NeedsReview,
}

fn normalize_slug(input: &str) -> String {
    input
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|ch| match ch {
            'a'..='z' | '0'..='9' => ch,
            _ => '-',
        })
        .collect::<String>()
        .split('-')
        .filter(|segment| !segment.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

#[cfg(test)]
mod tests {
    use super::normalize_slug;

    #[test]
    fn normalizes_slug_input() {
        assert_eq!(normalize_slug("  Admin Portal QA  "), "admin-portal-qa");
        assert_eq!(normalize_slug("qa__runner"), "qa-runner");
    }
}
