use std::{collections::HashMap, sync::Arc};

use qaai_config::Settings;
use qaai_domain::{CreateProjectRequest, CreateTestRunRequest, Project, TestRun};
use tokio::sync::RwLock;
use uuid::Uuid;

#[derive(Clone)]
pub struct AppState {
    settings: Settings,
    projects: Arc<RwLock<HashMap<Uuid, Project>>>,
    test_runs: Arc<RwLock<HashMap<Uuid, TestRun>>>,
}

impl AppState {
    pub fn new(settings: Settings) -> Self {
        Self {
            settings,
            projects: Arc::new(RwLock::new(HashMap::new())),
            test_runs: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    pub async fn list_projects(&self) -> Vec<Project> {
        let store = self.projects.read().await;
        let mut items: Vec<_> = store.values().cloned().collect();
        items.sort_by_key(|item| item.created_at);
        items
    }

    pub async fn create_project(&self, input: CreateProjectRequest) -> Project {
        let project = Project::new(input);
        self.projects
            .write()
            .await
            .insert(project.id, project.clone());
        project
    }

    pub async fn list_test_runs(&self) -> Vec<TestRun> {
        let store = self.test_runs.read().await;
        let mut items: Vec<_> = store.values().cloned().collect();
        items.sort_by_key(|item| item.created_at);
        items.reverse();
        items
    }

    pub async fn create_test_run(
        &self,
        input: CreateTestRunRequest,
    ) -> Result<TestRun, StateError> {
        let project_exists = self.projects.read().await.contains_key(&input.project_id);
        if !project_exists {
            return Err(StateError::ProjectNotFound(input.project_id));
        }

        let run = TestRun::queue(input);
        self.test_runs.write().await.insert(run.id, run.clone());
        Ok(run)
    }
}

#[derive(Debug)]
pub enum StateError {
    ProjectNotFound(Uuid),
}
