//! Loopback HTTP daemon for the Zera infant.
//!
//! The daemon owns the agent state; the teaching console is a thin client.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;
use tower_http::cors::CorsLayer;
use zera_core::{Action, Agent, ApiResponse, CommandOutcome};

#[derive(Clone)]
struct AppState {
    agent: Arc<Mutex<Agent>>,
}

#[derive(Debug, Deserialize)]
struct WordBody {
    word: String,
    #[serde(default)]
    features: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
struct TextBody {
    text: String,
}

#[derive(Debug, Deserialize)]
struct ActionBody {
    phrase: String,
    tool: String,
    #[serde(default = "default_object_arg")]
    object_arg: String,
}

fn default_object_arg() -> String {
    "object".to_string()
}

#[derive(Debug, Deserialize)]
struct DemoStep {
    tool: String,
    #[serde(default)]
    args: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
struct SkillBody {
    name: String,
    #[serde(default)]
    demo: Vec<DemoStep>,
    #[serde(default)]
    params: BTreeMap<String, String>,
    #[serde(default)]
    postcondition: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
struct SkillRunBody {
    name: String,
    #[serde(default)]
    bindings: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
struct PrepareBody {
    name: String,
    #[serde(default)]
    bindings: BTreeMap<String, String>,
    #[serde(default)]
    state: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
struct PlanBody {
    #[serde(default)]
    state: BTreeMap<String, String>,
    #[serde(default)]
    goal: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
struct SkillDemosBody {
    name: String,
    #[serde(default)]
    demos: Vec<Vec<DemoStep>>,
    #[serde(default)]
    postcondition: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
struct TraceDemoBody {
    #[serde(default)]
    before: BTreeMap<String, String>,
    #[serde(default)]
    actions: Vec<DemoStep>,
    #[serde(default)]
    after: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
struct SkillTracesBody {
    name: String,
    #[serde(default)]
    demos: Vec<TraceDemoBody>,
    #[serde(default)]
    postcondition: BTreeMap<String, String>,
}

async fn status(State(state): State<AppState>) -> Json<ApiResponse> {
    let agent = state.agent.lock().expect("agent lock");
    Json(ApiResponse::ok(
        "ok",
        Some(json!({
            "status": agent.status(),
            "dir": agent.store.dir().display().to_string(),
        })),
    ))
}

async fn teach(State(state): State<AppState>, Json(body): Json<WordBody>) -> Json<ApiResponse> {
    let mut agent = state.agent.lock().expect("agent lock");
    match agent.teach_word(&body.word, body.features) {
        Ok(outcome) => Json(ApiResponse::ok(
            if outcome.created {
                "学会了新词"
            } else {
                "更新了已知词"
            },
            Some(json!(outcome)),
        )),
        Err(err) => Json(ApiResponse::error(err.to_string())),
    }
}

async fn teach_action(
    State(state): State<AppState>,
    Json(body): Json<ActionBody>,
) -> Json<ApiResponse> {
    let mut agent = state.agent.lock().expect("agent lock");
    match agent.teach_action(&body.phrase, &body.tool, &body.object_arg) {
        Ok(outcome) => Json(ApiResponse::ok("学会了动作", Some(json!(outcome)))),
        Err(err) => Json(ApiResponse::error(err.to_string())),
    }
}

async fn teach_skill(
    State(state): State<AppState>,
    Json(body): Json<SkillBody>,
) -> Json<ApiResponse> {
    let demo = body
        .demo
        .into_iter()
        .map(|step| Action::tool(step.tool, step.args))
        .collect::<Vec<_>>();
    let parameterize = body
        .params
        .iter()
        .map(|(arg, param)| (arg.as_str(), param.as_str()))
        .collect::<Vec<_>>();
    let mut agent = state.agent.lock().expect("agent lock");
    match agent.teach_skill(&body.name, demo, &parameterize, body.postcondition) {
        Ok(skill) => Json(ApiResponse::ok("学会了技能", Some(json!(skill)))),
        Err(err) => Json(ApiResponse::error(err.to_string())),
    }
}

async fn teach_skill_demos(
    State(state): State<AppState>,
    Json(body): Json<SkillDemosBody>,
) -> Json<ApiResponse> {
    let demos = body
        .demos
        .into_iter()
        .map(|demo| {
            demo.into_iter()
                .map(|step| Action::tool(step.tool, step.args))
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let mut agent = state.agent.lock().expect("agent lock");
    match agent.teach_skill_from_demos(&body.name, demos, body.postcondition) {
        Ok(skill) => Json(ApiResponse::ok("从示范归纳了技能", Some(json!(skill)))),
        Err(err) => Json(ApiResponse::error(err.to_string())),
    }
}

async fn teach_skill_traces(
    State(state): State<AppState>,
    Json(body): Json<SkillTracesBody>,
) -> Json<ApiResponse> {
    let demos = body
        .demos
        .into_iter()
        .map(|demo| zera_core::SkillDemo {
            before: demo.before,
            actions: demo
                .actions
                .into_iter()
                .map(|step| Action::tool(step.tool, step.args))
                .collect(),
            after: demo.after,
        })
        .collect::<Vec<_>>();
    let mut agent = state.agent.lock().expect("agent lock");
    match agent.teach_skill_from_traces(&body.name, demos, body.postcondition) {
        Ok(skill) => Json(ApiResponse::ok(
            "从带状态的示范归纳了技能",
            Some(json!(skill)),
        )),
        Err(err) => Json(ApiResponse::error(err.to_string())),
    }
}

async fn plan_skill(
    State(state): State<AppState>,
    Json(body): Json<PlanBody>,
) -> Json<ApiResponse> {
    let agent = state.agent.lock().expect("agent lock");
    let planner = zera_core::SkillPlanner::new(agent.memory.skills.clone());
    let world = zera_core::SymbolicWorldModel::default();
    let goal = zera_core::Goal {
        id: "api".into(),
        description: "API goal".into(),
        condition: body.goal,
    };
    match planner.best_match(&zera_core::State::new(body.state), &goal, &world) {
        Some(matched) => Json(ApiResponse::ok("找到可执行技能", Some(json!(matched)))),
        None => Json(ApiResponse::error("没有技能能同时满足目标与前置条件")),
    }
}

async fn prepare_skill(
    State(state): State<AppState>,
    Json(body): Json<PrepareBody>,
) -> Json<ApiResponse> {
    let agent = state.agent.lock().expect("agent lock");
    match agent.prepare_skill(&body.name, &body.bindings, &body.state) {
        Ok(prepared) => Json(ApiResponse::ok("技能可执行", Some(json!(prepared)))),
        Err(err) => Json(ApiResponse::error(err.to_string())),
    }
}

async fn instantiate_skill(
    State(state): State<AppState>,
    Json(body): Json<SkillRunBody>,
) -> Json<ApiResponse> {
    let agent = state.agent.lock().expect("agent lock");
    match agent.instantiate_skill(&body.name, &body.bindings) {
        Some((actions, postcondition)) => Json(ApiResponse::ok(
            "技能已实例化",
            Some(json!({ "actions": actions, "postcondition": postcondition })),
        )),
        None => Json(ApiResponse::error("没有这个技能")),
    }
}

async fn correct(State(state): State<AppState>, Json(body): Json<WordBody>) -> Json<ApiResponse> {
    let mut agent = state.agent.lock().expect("agent lock");
    match agent.correct(&body.word, body.features) {
        Ok(Some(concept)) => Json(ApiResponse::ok("已纠正", Some(json!(concept)))),
        Ok(None) => Json(ApiResponse::error("这个词我还没学过")),
        Err(err) => Json(ApiResponse::error(err.to_string())),
    }
}

async fn ask(State(state): State<AppState>, Json(body): Json<WordBody>) -> Json<ApiResponse> {
    let agent = state.agent.lock().expect("agent lock");
    match agent.ask(&body.word) {
        Some(concept) => Json(ApiResponse::ok("我记得", Some(json!(concept)))),
        None => Json(ApiResponse::error("这个词我还没学过")),
    }
}

async fn command(State(state): State<AppState>, Json(body): Json<TextBody>) -> Json<ApiResponse> {
    let agent = state.agent.lock().expect("agent lock");
    let outcome: CommandOutcome = agent.command(&body.text);
    let message = match &outcome {
        CommandOutcome::Action { verb, object, .. } => format!("执行：{verb}{object}"),
        CommandOutcome::UnknownWord { word } => format!("我不认识「{word}」"),
        CommandOutcome::NeedClarification { message } => message.clone(),
    };
    Json(ApiResponse::ok(message, Some(json!(outcome))))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "data".to_string());
    let agent = Agent::load_or_birth(&dir)?;
    let state = AppState {
        agent: Arc::new(Mutex::new(agent)),
    };

    let app = Router::new()
        .route("/api/status", get(status))
        .route("/api/teach", post(teach))
        .route("/api/teach_action", post(teach_action))
        .route("/api/teach_skill", post(teach_skill))
        .route("/api/teach_skill_demos", post(teach_skill_demos))
        .route("/api/teach_skill_traces", post(teach_skill_traces))
        .route("/api/instantiate_skill", post(instantiate_skill))
        .route("/api/prepare_skill", post(prepare_skill))
        .route("/api/plan_skill", post(plan_skill))
        .route("/api/correct", post(correct))
        .route("/api/ask", post(ask))
        .route("/api/command", post(command))
        .layer(CorsLayer::permissive())
        .with_state(state);

    let addr = "127.0.0.1:8787";
    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!("zera daemon listening on http://{addr} (data: {dir})");
    axum::serve(listener, app).await?;
    Ok(())
}
