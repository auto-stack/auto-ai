//! PLAN-984 B-AI: isolated real `aaid` daemon + controlled local OpenAI
//! upstream integration tests.
//!
//! Never reads `~/.config/autoos/ai-daemon.at` or any production key vault:
//! every test writes a temporary `ai-daemon.at` pointing only at a local
//! `127.0.0.1:0` axum mock upstream with a dummy API key and spawns the real
//! compiled `aaid` binary (`CARGO_BIN_EXE_aaid`) on an ephemeral port.

use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use auto_ai_client::{AiClient, ClientError, CompletionRequest};
use axum::body::Body;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use serde_json::{json, Value};

struct MockState {
    in_flight: AtomicUsize,
    peak_in_flight: AtomicUsize,
    delay_ms: u64,
}

impl MockState {
    fn new(delay_ms: u64) -> Arc<Self> {
        Arc::new(Self {
            in_flight: AtomicUsize::new(0),
            peak_in_flight: AtomicUsize::new(0),
            delay_ms,
        })
    }
}

struct InFlightGuard(Arc<MockState>);
impl Drop for InFlightGuard {
    fn drop(&mut self) {
        self.0.in_flight.fetch_sub(1, Ordering::SeqCst);
    }
}

async fn mock_openai_completions(
    State(state): State<Arc<MockState>>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    // Verify the daemon sent our isolated dummy key, never a production key.
    let auth = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if auth != "Bearer isolated-test-key" {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({"error": {"message": format!("unexpected auth header: {auth}")}})),
        )
            .into_response();
    }

    let cur = state.in_flight.fetch_add(1, Ordering::SeqCst) + 1;
    state.peak_in_flight.fetch_max(cur, Ordering::SeqCst);
    let _guard = InFlightGuard(state.clone());

    let prompt = body["messages"]
        .as_array()
        .and_then(|arr| arr.last())
        .and_then(|m| m["content"].as_str())
        .unwrap_or("")
        .to_string();
    let stream = body["stream"].as_bool().unwrap_or(false);

    if prompt.contains("trigger-error") {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": {"message": "controlled upstream failure"}})),
        )
            .into_response();
    }

    if state.delay_ms > 0 {
        tokio::time::sleep(Duration::from_millis(state.delay_ms)).await;
    }

    if stream {
        let hold_open = prompt.contains("hold-open");
        let sse_stream = async_stream::stream! {
            let _keep_guard = _guard;
            if hold_open {
                let first = json!({
                    "id": "chatcmpl-hold",
                    "object": "chat.completion.chunk",
                    "model": "mock-model",
                    "choices": [{"index": 0, "delta": {"content": "partial-"}, "finish_reason": null}]
                });
                yield Ok::<_, std::io::Error>(format!("data: {first}\n\n"));
                // Hold open until the client cancels the request.
                tokio::time::sleep(Duration::from_secs(30)).await;
                return;
            }
            let c1 = json!({
                "id": "chatcmpl-stream",
                "object": "chat.completion.chunk",
                "model": "mock-model",
                "choices": [{"index": 0, "delta": {"content": "hello "}, "finish_reason": null}]
            });
            let c2 = json!({
                "id": "chatcmpl-stream",
                "object": "chat.completion.chunk",
                "model": "mock-model",
                "choices": [{"index": 0, "delta": {"content": "world"}, "finish_reason": "stop"}],
                "usage": {"prompt_tokens": 12, "completion_tokens": 8, "total_tokens": 20}
            });
            yield Ok::<_, std::io::Error>(format!("data: {c1}\n\n"));
            tokio::time::sleep(Duration::from_millis(20)).await;
            yield Ok::<_, std::io::Error>(format!("data: {c2}\n\n"));
            yield Ok::<_, std::io::Error>("data: [DONE]\n\n".to_string());
        };
        return Response::builder()
            .status(StatusCode::OK)
            .header("content-type", "text/event-stream")
            .body(Body::from_stream(sse_stream))
            .unwrap();
    }

    let reply = format!("reply:{prompt}");
    Json(json!({
        "id": "chatcmpl-sync",
        "object": "chat.completion",
        "model": "mock-model",
        "choices": [{
            "index": 0,
            "message": {"role": "assistant", "content": reply},
            "finish_reason": "stop"
        }],
        "usage": {"prompt_tokens": 10, "completion_tokens": 5, "total_tokens": 15}
    }))
    .into_response()
}

async fn start_mock_upstream(state: Arc<MockState>) -> (String, tokio::task::JoinHandle<()>) {
    let app = Router::new()
        .route("/chat/completions", post(mock_openai_completions))
        .with_state(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind mock upstream");
    let addr = listener.local_addr().expect("mock addr");
    let handle = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (format!("http://{addr}"), handle)
}

fn free_local_port() -> u16 {
    let sock = std::net::TcpListener::bind("127.0.0.1:0").expect("bind free port");
    sock.local_addr().expect("addr").port()
}

struct IsolatedDaemon {
    child: Child,
    url: String,
    cfg_path: PathBuf,
    log_path: PathBuf,
}

impl Drop for IsolatedDaemon {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_file(&self.cfg_path);
        let _ = std::fs::remove_file(&self.log_path);
    }
}

async fn spawn_isolated_daemon(
    tag: &str,
    upstream_base: &str,
    max_concurrency: usize,
) -> IsolatedDaemon {
    let port = free_local_port();
    let listen = format!("127.0.0.1:{port}");
    let cfg_path =
        std::env::temp_dir().join(format!("p984-aaid-{tag}-{}-{port}.at", std::process::id()));
    let log_path =
        std::env::temp_dir().join(format!("p984-aaid-{tag}-{}-{port}.log", std::process::id()));
    let cfg_text = format!(
        "daemon {{\n\
         \tlisten_addr : \"{listen}\"\n\
         \tidle_timeout_min : 5\n\
         \tlog_level : warn\n\
         \tdefault_provider : mock\n\
         \tdefault_model : \"mock-model\"\n\
         \tmock {{\n\
         \t\tkind : openai\n\
         \t\tbase_url : \"{upstream_base}\"\n\
         \t\tapi_key : \"isolated-test-key\"\n\
         \t\tmodels : [\"mock-model\"]\n\
         \t\tmax_concurrency : {max_concurrency}\n\
         \t}}\n\
         }}\n"
    );
    std::fs::write(&cfg_path, cfg_text).expect("write temp daemon config");

    let child = Command::new(env!("CARGO_BIN_EXE_aaid"))
        .arg("--config")
        .arg(&cfg_path)
        .arg("--listen")
        .arg(&listen)
        .arg("--log-level")
        .arg("warn")
        // Nothing of the caller's environment may reach the isolated daemon:
        // no provider key, no proxy, and no RUST_LOG (it wins over
        // --log-level and would flood the log).
        .env_remove("OPENAI_API_KEY")
        .env_remove("ANTHROPIC_API_KEY")
        .env_remove("ANTHROPIC_AUTH_TOKEN")
        .env_remove("ZHIPU_API_KEY")
        .env_remove("OPENAI_BASE_URL")
        .env_remove("ANTHROPIC_BASE_URL")
        .env_remove("HTTP_PROXY")
        .env_remove("HTTPS_PROXY")
        .env_remove("ALL_PROXY")
        .env_remove("http_proxy")
        .env_remove("https_proxy")
        .env_remove("all_proxy")
        .env_remove("RUST_LOG")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        // A file, not a pipe: a pipe nobody reads fills up and blocks the
        // daemon. The file is read only when start-up fails.
        .stderr(Stdio::from(
            std::fs::File::create(&log_path).expect("log file"),
        ))
        .spawn()
        .expect("spawn isolated aaid binary");

    let url = format!("http://{listen}");
    let mut daemon = IsolatedDaemon {
        child,
        url: url.clone(),
        cfg_path,
        log_path,
    };

    let http = reqwest::Client::new();
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    loop {
        if let Ok(resp) = http.get(format!("{url}/v1/status")).send().await {
            if resp.status().is_success() {
                break;
            }
        }
        if tokio::time::Instant::now() >= deadline {
            let log = std::fs::read_to_string(&daemon.log_path).unwrap_or_default();
            let alive = daemon.child.try_wait().ok().flatten().is_none();
            panic!("isolated aaid failed to become ready at {url} (still running: {alive}); its log:\n{log}");
        }
        tokio::time::sleep(Duration::from_millis(40)).await;
    }
    daemon
}

#[tokio::test]
async fn isolated_daemon_streams_chunks_and_records_usage() {
    let mock_state = MockState::new(0);
    let (upstream_url, upstream_task) = start_mock_upstream(mock_state).await;
    let daemon = spawn_isolated_daemon("stream", &upstream_url, 2).await;

    let client = AiClient::with_url(&daemon.url);
    let deltas = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let deltas_cb = deltas.clone();
    let req = CompletionRequest::single("mock-model", "say-hello");
    let resp = client
        .complete_stream(&req, move |ev| {
            if ev.get("type").and_then(|v| v.as_str()) == Some("delta") {
                if let Some(t) = ev.get("text").and_then(|v| v.as_str()) {
                    deltas_cb.lock().unwrap().push(t.to_string());
                }
            }
        })
        .await
        .expect("streaming completion succeeds");

    assert_eq!(resp.content, "hello world");
    let got_deltas = deltas.lock().unwrap().clone();
    assert_eq!(got_deltas, vec!["hello ", "world"]);

    // Verify usage recorded on the isolated daemon via GET /v1/usage.
    let usage_json: Value = reqwest::Client::new()
        .get(format!("{}/v1/usage", daemon.url))
        .send()
        .await
        .expect("GET /v1/usage")
        .json()
        .await
        .expect("usage json");
    let entry = usage_json["usage"]
        .as_array()
        .and_then(|arr| arr.iter().find(|o| o["app"] == "auto-ai-client"))
        .expect("auto-ai-client usage entry must be recorded");
    assert_eq!(entry["requests"], 1, "usage: {usage_json}");
    assert_eq!(entry["input_tokens"], 12, "usage: {usage_json}");
    assert_eq!(entry["output_tokens"], 8, "usage: {usage_json}");
    assert_eq!(entry["total_tokens"], 20, "usage: {usage_json}");

    upstream_task.abort();
}

#[tokio::test]
async fn isolated_daemon_handles_cancellation_and_recovers() {
    let mock_state = MockState::new(0);
    let (upstream_url, upstream_task) = start_mock_upstream(mock_state.clone()).await;
    // max_concurrency = 1 proves that cancelling the first stream actually
    // releases its permit so the follow-up request does not stall.
    let daemon = spawn_isolated_daemon("cancel", &upstream_url, 1).await;

    let (first_tx, first_rx) = tokio::sync::oneshot::channel::<String>();
    let first_tx = Arc::new(std::sync::Mutex::new(Some(first_tx)));
    let url_for_task = daemon.url.clone();
    let stream_task = tokio::spawn(async move {
        let client = AiClient::with_url(url_for_task);
        let req = CompletionRequest::single("mock-model", "hold-open");
        let _ = client
            .complete_stream(&req, move |ev| {
                if ev.get("type").and_then(|v| v.as_str()) == Some("delta") {
                    if let Some(t) = ev.get("text").and_then(|v| v.as_str()) {
                        if let Some(tx) = first_tx.lock().unwrap().take() {
                            let _ = tx.send(t.to_string());
                        }
                    }
                }
            })
            .await;
    });

    let first_chunk = tokio::time::timeout(Duration::from_secs(5), first_rx)
        .await
        .expect("first chunk arrives promptly")
        .expect("channel ok");
    assert_eq!(first_chunk, "partial-");

    assert_eq!(
        mock_state.in_flight.load(Ordering::SeqCst),
        1,
        "the held-open upstream call is in flight"
    );

    // Cancel the in-flight streaming request.
    stream_task.abort();
    let _ = stream_task.await;

    // The daemon drops the upstream call as well as its own permit.
    let settle = tokio::time::Instant::now() + Duration::from_secs(5);
    while mock_state.in_flight.load(Ordering::SeqCst) != 0 {
        assert!(
            tokio::time::Instant::now() < settle,
            "the cancelled stream's upstream call was not released"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    // Immediately issue a follow-up request to the SAME isolated daemon.
    let client = AiClient::with_url(&daemon.url);
    let follow = tokio::time::timeout(
        Duration::from_secs(5),
        client.complete(&CompletionRequest::single("mock-model", "after-cancel")),
    )
    .await
    .expect("follow-up must not stall after cancel")
    .expect("follow-up succeeds");
    assert_eq!(follow.content, "reply:after-cancel");

    upstream_task.abort();
}

#[tokio::test]
async fn isolated_daemon_arbitrates_concurrency_and_surfaces_upstream_errors() {
    let mock_state = MockState::new(150);
    let (upstream_url, upstream_task) = start_mock_upstream(mock_state.clone()).await;
    let daemon = spawn_isolated_daemon("conc", &upstream_url, 1).await;

    let c1 = AiClient::with_url(&daemon.url);
    let c2 = AiClient::with_url(&daemon.url);
    let req_a = CompletionRequest::single("mock-model", "job-a");
    let req_b = CompletionRequest::single("mock-model", "job-b");
    let (r1, r2) = tokio::join!(c1.complete(&req_a), c2.complete(&req_b));
    assert_eq!(r1.expect("job-a").content, "reply:job-a");
    assert_eq!(r2.expect("job-b").content, "reply:job-b");
    assert_eq!(
        mock_state.peak_in_flight.load(Ordering::SeqCst),
        1,
        "max_concurrency=1 must serialize upstream calls"
    );

    // Controlled upstream HTTP 500 surfaces as ClientError::Api (not panic/fake ok).
    let err = c1
        .complete(&CompletionRequest::single("mock-model", "trigger-error"))
        .await
        .expect_err("upstream 500 must error");
    match err {
        ClientError::Api(msg) => assert!(
            msg.contains("500") || msg.contains("controlled upstream failure"),
            "unexpected error text: {msg}"
        ),
        other => panic!("expected ClientError::Api, got {other:?}"),
    }

    // Daemon stays healthy and records the 2 successful requests (not the failed one).
    let ok = c1
        .complete(&CompletionRequest::single(
            "mock-model",
            "healthy-after-500",
        ))
        .await
        .expect("daemon stays healthy after upstream error");
    assert_eq!(ok.content, "reply:healthy-after-500");

    let usage_json: Value = reqwest::Client::new()
        .get(format!("{}/v1/usage", daemon.url))
        .send()
        .await
        .expect("GET /v1/usage")
        .json()
        .await
        .expect("usage json");
    let entry = usage_json["usage"]
        .as_array()
        .and_then(|arr| arr.iter().find(|o| o["app"] == "auto-ai-client"))
        .expect("usage entry");
    assert_eq!(
        entry["requests"], 3,
        "3 succeeded calls recorded: {usage_json}"
    );
    assert_eq!(entry["input_tokens"], 30, "usage: {usage_json}");
    assert_eq!(entry["output_tokens"], 15, "usage: {usage_json}");

    upstream_task.abort();
}
