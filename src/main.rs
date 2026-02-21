use axum::{routing::get, Router, Json};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::time::{interval, Duration};

#[derive(Debug, Deserialize, Clone)]
struct Config {
    #[serde(default = "default_node_name")]
    node_name: String,
    #[serde(default = "default_show_uptime")]
    show_uptime: bool,
    #[serde(default)]
    process_list: Vec<String>,
    #[serde(default)]
    aggregate_list: Vec<String>,
    #[serde(default = "default_aggregate_run")]
    aggregate_run: u64,
}

fn default_node_name() -> String {
    hostname::get()
        .ok()
        .and_then(|h| h.to_str().map(String::from))
        .unwrap_or_else(|| "unknown".to_string())
        .split('.')
        .next()
        .unwrap_or("unknown")
        .to_string()
}

fn default_show_uptime() -> bool {
    true
}

fn default_aggregate_run() -> u64 {
    300
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct NodeInfo {
    node_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    uptime: Option<String>,
    #[serde(skip_serializing_if = "HashMap::is_empty")]
    #[serde(default)]
    processes: HashMap<String, String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[serde(default)]
    processes_not_found: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    status: Option<String>,
}

#[derive(Debug, Serialize)]
struct AggregateInfo {
    nodes: Vec<NodeInfo>,
}

type AggregateCache = Arc<RwLock<Vec<NodeInfo>>>;

fn get_uptime() -> Option<(String, f64)> {
    fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|content| {
            content.split_whitespace().next().and_then(|s| {
                s.parse::<f64>().ok().map(|seconds| {
                    let days = (seconds / 86400.0) as u64;
                    let hours = ((seconds % 86400.0) / 3600.0) as u64;
                    let mins = ((seconds % 3600.0) / 60.0) as u64;
                    (format!("{}d {}h {}m", days, hours, mins), seconds)
                })
            })
        })
}

fn find_process_pids(process_names: &[String]) -> (HashMap<String, String>, Vec<String>) {
    let mut result = HashMap::new();
    let mut not_found = Vec::new();
    
    for name in process_names {
        if let Ok(output) = std::process::Command::new("pgrep")
            .arg("-x")
            .arg(name)
            .output()
        {
            if output.status.success() {
                if let Some(first_pid) = String::from_utf8_lossy(&output.stdout)
                    .lines()
                    .next()
                {
                    if !first_pid.is_empty() {
                        result.insert(name.clone(), first_pid.to_string());
                    } else {
                        not_found.push(name.clone());
                    }
                }
            } else {
                not_found.push(name.clone());
            }
        } else {
            not_found.push(name.clone());
        }
    }
    
    (result, not_found)
}

async fn get_node_info(config: Arc<Config>) -> NodeInfo {
    let (uptime, uptime_seconds) = if config.show_uptime {
        get_uptime().map(|(s, sec)| (Some(s), sec)).unwrap_or((None, 0.0))
    } else {
        (None, 0.0)
    };
    
    let (processes, processes_not_found) = if !config.process_list.is_empty() {
        find_process_pids(&config.process_list)
    } else {
        (HashMap::new(), Vec::new())
    };
    
    // Determine status
    let status = if !processes_not_found.is_empty() {
        Some("PROC_NOT_FOUND".to_string())
    } else if uptime_seconds > 0.0 && uptime_seconds > (60.0 * 86400.0) {
        Some("UPTIME_WARNING".to_string())
    } else {
        None
    };
    
    NodeInfo {
        node_name: config.node_name.clone(),
        uptime,
        processes,
        processes_not_found,
        status,
    }
}

async fn root_handler(
    axum::extract::State(state): axum::extract::State<Arc<Config>>,
) -> Json<NodeInfo> {
    Json(get_node_info(state).await)
}



async fn aggregate_poller(config: Arc<Config>, cache: AggregateCache) {
    let mut ticker = interval(Duration::from_secs(config.aggregate_run));
    
    loop {
        ticker.tick().await;
        
        let mut nodes = Vec::new();
        
        // Include self
        nodes.push(get_node_info(config.clone()).await);
        
        // Poll other nodes
        for url in &config.aggregate_list {
            let full_url = if url.starts_with("http://") || url.starts_with("https://") {
                url.clone()
            } else {
                format!("http://{}:7111", url)
            };
            
            match reqwest::get(&full_url).await {
                Ok(response) => {
                    match response.json::<NodeInfo>().await {
                        Ok(node_info) => {
                            nodes.push(node_info);
                        }
                        Err(_) => {
                            // Response received but couldn't parse JSON
                            nodes.push(NodeInfo {
                                node_name: url.clone(),
                                uptime: None,
                                processes: HashMap::new(),
                                processes_not_found: Vec::new(),
                                status: Some("FAILURE".to_string()),
                            });
                        }
                    }
                }
                Err(_) => {
                    // Connection failed
                    nodes.push(NodeInfo {
                        node_name: url.clone(),
                        uptime: None,
                        processes: HashMap::new(),
                        processes_not_found: Vec::new(),
                        status: Some("UNREACHABLE".to_string()),
                    });
                }
            }
        }
        
        *cache.write().await = nodes;
    }
}

#[tokio::main]
async fn main() {
    let config_path = std::env::var("FLUFFER_CONFIG")
        .unwrap_or_else(|_| "/etc/fluffer/config.toml".to_string());
    
    let config_content = fs::read_to_string(&config_path)
        .unwrap_or_else(|_| String::new());
    
    let mut config: Config = toml::from_str(&config_content)
        .unwrap_or_else(|_| Config {
            node_name: default_node_name(),
            show_uptime: true,
            process_list: vec![],
            aggregate_list: vec![],
            aggregate_run: 300,
        });
    
    if config.aggregate_run < 10 {
        config.aggregate_run = 10;
    } else if config.aggregate_run > 3600 {
        config.aggregate_run = 3600;
    }
    
    let config = Arc::new(config);
    let is_aggregator = !config.aggregate_list.is_empty();
    
    let app = if is_aggregator {
        let cache: AggregateCache = Arc::new(RwLock::new(Vec::new()));
        
        let poller_config = config.clone();
        let poller_cache = cache.clone();
        tokio::spawn(async move {
            aggregate_poller(poller_config, poller_cache).await;
        });
        
        #[derive(Clone)]
        struct AppState {
            config: Arc<Config>,
            cache: AggregateCache,
        }
        
        let state = AppState {
            config: config.clone(),
            cache,
        };
        
        async fn root_with_cache(
            axum::extract::State(state): axum::extract::State<AppState>,
        ) -> Json<NodeInfo> {
            Json(get_node_info(state.config).await)
        }
        
        async fn aggregate_with_state(
            axum::extract::State(state): axum::extract::State<AppState>,
        ) -> Json<AggregateInfo> {
            let nodes = state.cache.read().await.clone();
            Json(AggregateInfo { nodes })
        }
        
        async fn summary_with_state(
            axum::extract::State(state): axum::extract::State<AppState>,
        ) -> String {
            let nodes = state.cache.read().await;
            
            // Check if all nodes are OK
            let all_ok = nodes.iter().all(|node| node.status.is_none());
            
            let overall_status = if all_ok {
                "ALL: OK"
            } else {
                "ALL: DEGRADED"
            };
            
            let node_statuses: Vec<String> = nodes
                .iter()
                .map(|node| {
                    let status = node.status.as_deref().unwrap_or("OK");
                    format!("{}: {}", node.node_name, status)
                })
                .collect();
            
            format!("{}\n{}", overall_status, node_statuses.join("\n"))
        }
        
        Router::new()
            .route("/", get(root_with_cache))
            .route("/aggregate", get(aggregate_with_state))
            .route("/summary", get(summary_with_state))
            .with_state(state)
    } else {
        Router::new()
            .route("/", get(root_handler))
            .with_state(config.clone())
    };
    
    let port = std::env::var("FLUFFER_PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(7111);
    
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    
    println!("Fluffer listening on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
