use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock, RwLock};
use std::time::Duration;

use serde::Deserialize;

const GRAPHQL_API: &str = "https://pahkat.uit.no/graphql";
const REFRESH_INTERVAL: Duration = Duration::from_secs(60 * 60);
const MIN_RETRY_DELAY: Duration = Duration::from_secs(5);
const MAX_RETRY_DELAY: Duration = Duration::from_secs(60 * 5);

const QUERY_MAIN: &str = r#"query FetchAll {
  repo(id: "main") {
    url
    name
    description
    packages {
      ... on PackageDescriptor {
        id
        name
        description
        tags
        release {
          version
          channel
          authors
          license
          licenseUrl
          target {
            platform
            arch
          }
        }
      }
    }
  }
}"#;

#[derive(Clone, Debug, Deserialize)]
pub struct PahkatTarget {
    pub platform: String,
    pub arch: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PahkatRelease {
    pub version: String,
    pub channel: Option<String>,
    #[serde(default)]
    pub authors: Vec<String>,
    pub license: Option<String>,
    #[serde(rename = "licenseUrl")]
    pub license_url: Option<String>,
    #[serde(default)]
    pub target: Vec<PahkatTarget>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PahkatPackage {
    pub id: String,
    #[serde(default)]
    pub name: BTreeMap<String, String>,
    #[serde(default)]
    pub description: BTreeMap<String, String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub release: Vec<PahkatRelease>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PahkatRepo {
    pub url: String,
    #[serde(default)]
    pub name: BTreeMap<String, String>,
    #[serde(default)]
    pub description: BTreeMap<String, String>,
    #[serde(default)]
    pub packages: Vec<PahkatPackage>,
}

#[derive(Deserialize)]
struct GraphQlResponse {
    data: Option<GraphQlData>,
    errors: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct GraphQlData {
    repo: Option<PahkatRepo>,
}

fn cache() -> &'static RwLock<Option<Arc<PahkatRepo>>> {
    static CACHE: OnceLock<RwLock<Option<Arc<PahkatRepo>>>> = OnceLock::new();
    CACHE.get_or_init(|| RwLock::new(None))
}

pub fn get_cached_pahkat_repo() -> Option<Arc<PahkatRepo>> {
    cache().read().ok().and_then(|g| g.clone())
}

async fn fetch_pahkat_repo() -> Result<PahkatRepo, String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())?;
    let resp = client
        .post(GRAPHQL_API)
        .header("Accept", "application/json")
        .json(&serde_json::json!({ "query": QUERY_MAIN }))
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !resp.status().is_success() {
        return Err(format!("Pahkat API status {}", resp.status()));
    }

    let body: GraphQlResponse = resp.json().await.map_err(|e| e.to_string())?;
    if let Some(errs) = body.errors {
        return Err(format!("Pahkat GraphQL errors: {errs}"));
    }
    body.data
        .and_then(|d| d.repo)
        .ok_or_else(|| "missing repo in Pahkat response".to_owned())
}

pub async fn init_pahkat() {
    match fetch_pahkat_repo().await {
        Ok(repo) => {
            tracing::info!("Loaded {} Pahkat packages", repo.packages.len());
            if let Ok(mut guard) = cache().write() {
                *guard = Some(Arc::new(repo));
            }
        }
        Err(err) => {
            tracing::warn!("Initial Pahkat fetch failed (continuing with static resources): {err}");
        }
    }

    tokio::spawn(async move {
        let mut retry_delay = MIN_RETRY_DELAY;
        loop {
            let sleep_for = if get_cached_pahkat_repo().is_some() {
                REFRESH_INTERVAL
            } else {
                retry_delay
            };
            tokio::time::sleep(sleep_for).await;
            match fetch_pahkat_repo().await {
                Ok(repo) => {
                    tracing::info!("Refreshed {} Pahkat packages", repo.packages.len());
                    if let Ok(mut guard) = cache().write() {
                        *guard = Some(Arc::new(repo));
                    }
                    retry_delay = MIN_RETRY_DELAY;
                }
                Err(err) => {
                    tracing::warn!("Pahkat refresh failed: {err}");
                    retry_delay = (retry_delay * 2).min(MAX_RETRY_DELAY);
                }
            }
        }
    });
}
