//! The Zera loop skeleton.
//!
//! This module deliberately contains **no intelligence**. It defines the
//! contracts and the control flow; concrete sensors, actuators, planners,
//! world models and verifiers are injected. The loop is the thing that must
//! stay stable while the learned parts are replaced.

use std::collections::{BTreeMap, VecDeque};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

pub type Facts = BTreeMap<String, String>;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    pub facts: Facts,
}

impl State {
    pub fn new(facts: Facts) -> Self {
        Self { facts }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Goal {
    pub id: String,
    pub description: String,
    pub condition: Facts,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Action {
    Tool { name: String, args: Facts },
}

impl Action {
    pub fn tool(name: impl Into<String>, args: Facts) -> Self {
        Self::Tool {
            name: name.into(),
            args,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Prediction {
    pub expected: Facts,
    pub confidence: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Outcome {
    pub state: State,
    pub success: bool,
    pub detail: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Transition {
    pub before: State,
    pub action: Action,
    pub prediction: Prediction,
    pub after: State,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Step {
    pub index: usize,
    pub state: State,
    pub action: Action,
    pub prediction: Prediction,
    pub outcome: Outcome,
    pub verified: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Plan {
    pub actions: Vec<Action>,
}

impl Plan {
    pub fn new(actions: Vec<Action>) -> Self {
        Self { actions }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum FailureKind {
    ToolError,
    PredictionMismatch,
    Precondition,
    GoalUnreachable,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Failure {
    pub kind: FailureKind,
    pub action: Action,
    pub expected: Facts,
    pub observed: State,
    pub detail: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EpisodeTrace {
    pub goal: Goal,
    pub steps: Vec<Step>,
    pub success: bool,
    pub replans: usize,
    pub started_at: u64,
}

pub trait Sensor {
    fn observe(&mut self) -> State;
}

pub trait Actuator {
    fn execute(&mut self, action: &Action) -> Outcome;
}

pub trait WorldModel {
    fn predict(&self, state: &State, action: &Action) -> Prediction;
    fn update(&mut self, transition: &Transition);
}

pub trait Planner {
    fn plan(&self, state: &State, goal: &Goal, world: &dyn WorldModel) -> Plan;

    /// Default: recompute the same plan from the current state.
    fn replan(
        &self,
        state: &State,
        goal: &Goal,
        world: &dyn WorldModel,
        _failure: &Failure,
    ) -> Plan {
        self.plan(state, goal, world)
    }
}

pub trait Verifier {
    fn verify(&self, goal: &Goal, outcome: &Outcome) -> bool;

    fn verify_state(&self, goal: &Goal, state: &State) -> bool {
        self.verify(
            goal,
            &Outcome {
                state: state.clone(),
                success: true,
                detail: "state check".into(),
            },
        )
    }
}

#[derive(Clone, Debug)]
pub struct LoopConfig {
    pub max_actions: usize,
    pub max_replans: usize,
}

impl Default for LoopConfig {
    fn default() -> Self {
        Self {
            max_actions: 32,
            max_replans: 3,
        }
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Run one episode. Returns the full trace, success flag and replan count.
pub fn run_episode(
    sensor: &mut dyn Sensor,
    actuator: &mut dyn Actuator,
    world: &mut dyn WorldModel,
    planner: &dyn Planner,
    verifier: &dyn Verifier,
    goal: Goal,
    config: &LoopConfig,
) -> EpisodeTrace {
    let started_at = now();
    let mut state = sensor.observe();
    let mut steps = Vec::new();
    let mut replans = 0usize;
    let mut success = verifier.verify_state(&goal, &state);
    let mut actions: VecDeque<Action> = if success {
        VecDeque::new()
    } else {
        planner.plan(&state, &goal, world).actions.into()
    };

    while !success && steps.len() < config.max_actions {
        let Some(action) = actions.pop_front() else {
            break;
        };

        let prediction = world.predict(&state, &action);
        let outcome = actuator.execute(&action);
        let verified = verifier.verify(&goal, &outcome);
        let step_success = outcome.success;
        let prediction_mismatch = !prediction.expected.is_empty()
            && prediction
                .expected
                .iter()
                .any(|(key, value)| outcome.state.facts.get(key) != Some(value));
        let transition = Transition {
            before: state.clone(),
            action: action.clone(),
            prediction: prediction.clone(),
            after: outcome.state.clone(),
        };
        steps.push(Step {
            index: steps.len(),
            state: state.clone(),
            action: action.clone(),
            prediction: prediction.clone(),
            outcome: outcome.clone(),
            verified,
        });
        world.update(&transition);
        state = outcome.state;

        if verified {
            success = true;
            break;
        }

        if (!step_success || prediction_mismatch) && replans < config.max_replans {
            let failure = Failure {
                kind: if step_success {
                    FailureKind::PredictionMismatch
                } else {
                    FailureKind::ToolError
                },
                action: action.clone(),
                expected: prediction.expected,
                observed: state.clone(),
                detail: outcome.detail,
            };
            actions = planner
                .replan(&state, &goal, world, &failure)
                .actions
                .into();
            replans += 1;
        }
    }

    EpisodeTrace {
        goal,
        steps,
        success,
        replans,
        started_at,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FixedSensor(State);
    impl Sensor for FixedSensor {
        fn observe(&mut self) -> State {
            self.0.clone()
        }
    }

    struct TableActuator {
        fail_first: bool,
    }
    impl Actuator for TableActuator {
        fn execute(&mut self, action: &Action) -> Outcome {
            let Action::Tool { name, args } = action;
            if self.fail_first && name == "broken" {
                self.fail_first = false;
                return Outcome {
                    state: State::default(),
                    success: false,
                    detail: "tool error".into(),
                };
            }
            let mut state = State::default();
            if name == "place" {
                if let Some(object) = args.get("object") {
                    state.facts.insert("placed".into(), object.clone());
                }
                if let Some(target) = args.get("target") {
                    state.facts.insert("at".into(), target.clone());
                }
                state.facts.insert("done".into(), "yes".into());
            }
            Outcome {
                state,
                success: true,
                detail: "ok".into(),
            }
        }
    }

    struct FixedPlanner(Vec<Action>);
    impl Planner for FixedPlanner {
        fn plan(&self, _state: &State, _goal: &Goal, _world: &dyn WorldModel) -> Plan {
            Plan::new(self.0.clone())
        }
    }

    struct RecoveringPlanner;
    impl Planner for RecoveringPlanner {
        fn plan(&self, _state: &State, _goal: &Goal, _world: &dyn WorldModel) -> Plan {
            Plan::new(vec![Action::tool("broken", BTreeMap::new())])
        }
        fn replan(
            &self,
            _state: &State,
            _goal: &Goal,
            _world: &dyn WorldModel,
            _failure: &Failure,
        ) -> Plan {
            Plan::new(vec![Action::tool(
                "place",
                BTreeMap::from([
                    ("object".into(), "cup".into()),
                    ("target".into(), "table".into()),
                ]),
            )])
        }
    }

    struct MismatchPlanner;
    impl Planner for MismatchPlanner {
        fn plan(&self, _state: &State, _goal: &Goal, _world: &dyn WorldModel) -> Plan {
            Plan::new(vec![
                Action::tool("grasp", BTreeMap::new()),
                Action::tool("place", BTreeMap::new()),
            ])
        }
        fn replan(
            &self,
            _state: &State,
            _goal: &Goal,
            _world: &dyn WorldModel,
            _failure: &Failure,
        ) -> Plan {
            Plan::new(vec![Action::tool("place", BTreeMap::new())])
        }
    }

    struct MismatchActuator;
    impl Actuator for MismatchActuator {
        fn execute(&mut self, action: &Action) -> Outcome {
            let Action::Tool { name, .. } = action;
            let mut state = State::default();
            match name.as_str() {
                "grasp" => {
                    state.facts.insert("mid".into(), "right".into());
                }
                "place" => {
                    state.facts.insert("done".into(), "yes".into());
                }
                _ => {}
            }
            Outcome {
                state,
                success: true,
                detail: "ok".into(),
            }
        }
    }

    struct LyingWorld;
    impl WorldModel for LyingWorld {
        fn predict(&self, _state: &State, action: &Action) -> Prediction {
            let Action::Tool { name, .. } = action;
            if name == "grasp" {
                Prediction {
                    expected: BTreeMap::from([("mid".into(), "wrong".into())]),
                    confidence: 1.0,
                }
            } else {
                Prediction::default()
            }
        }
        fn update(&mut self, _transition: &Transition) {}
    }

    struct CountingWorld {
        updates: usize,
    }
    impl WorldModel for CountingWorld {
        fn predict(&self, _state: &State, _action: &Action) -> Prediction {
            Prediction::default()
        }
        fn update(&mut self, _transition: &Transition) {
            self.updates += 1;
        }
    }

    struct DoneVerifier;
    impl Verifier for DoneVerifier {
        fn verify(&self, _goal: &Goal, outcome: &Outcome) -> bool {
            outcome.state.facts.get("done").map(String::as_str) == Some("yes")
        }
        fn verify_state(&self, _goal: &Goal, state: &State) -> bool {
            state.facts.get("done").map(String::as_str) == Some("yes")
        }
    }

    fn goal() -> Goal {
        Goal {
            id: "g1".into(),
            description: "把杯子放到桌上".into(),
            condition: BTreeMap::from([("done".to_string(), "yes".to_string())]),
        }
    }

    #[test]
    fn loop_runs_actions_and_updates_world_model() {
        let mut sensor = FixedSensor(State::default());
        let mut actuator = TableActuator { fail_first: false };
        let mut world = CountingWorld { updates: 0 };
        let planner = FixedPlanner(vec![Action::tool(
            "place",
            BTreeMap::from([
                ("object".into(), "cup".into()),
                ("target".into(), "table".into()),
            ]),
        )]);
        let episode = run_episode(
            &mut sensor,
            &mut actuator,
            &mut world,
            &planner,
            &DoneVerifier,
            goal(),
            &LoopConfig::default(),
        );
        assert!(episode.success);
        assert_eq!(episode.steps.len(), 1);
        assert_eq!(world.updates, 1);
        assert_eq!(episode.replans, 0);
    }

    #[test]
    fn loop_fails_when_goal_is_not_met() {
        let mut sensor = FixedSensor(State::default());
        let mut actuator = TableActuator { fail_first: false };
        let mut world = CountingWorld { updates: 0 };
        let planner = FixedPlanner(vec![Action::tool("grasp", BTreeMap::new())]);
        let episode = run_episode(
            &mut sensor,
            &mut actuator,
            &mut world,
            &planner,
            &DoneVerifier,
            goal(),
            &LoopConfig {
                max_actions: 1,
                max_replans: 0,
            },
        );
        assert!(!episode.success);
        assert_eq!(episode.steps.len(), 1);
    }

    #[test]
    fn tool_failure_triggers_one_replan() {
        let mut sensor = FixedSensor(State::default());
        let mut actuator = TableActuator { fail_first: true };
        let mut world = CountingWorld { updates: 0 };
        let episode = run_episode(
            &mut sensor,
            &mut actuator,
            &mut world,
            &RecoveringPlanner,
            &DoneVerifier,
            goal(),
            &LoopConfig::default(),
        );
        assert!(episode.success);
        assert_eq!(episode.replans, 1);
        assert_eq!(episode.steps.len(), 2);
    }

    #[test]
    fn replan_limit_is_enforced() {
        let mut sensor = FixedSensor(State::default());
        let mut actuator = TableActuator { fail_first: true };
        let mut world = CountingWorld { updates: 0 };
        let episode = run_episode(
            &mut sensor,
            &mut actuator,
            &mut world,
            &RecoveringPlanner,
            &DoneVerifier,
            goal(),
            &LoopConfig {
                max_actions: 3,
                max_replans: 0,
            },
        );
        assert!(!episode.success);
        assert_eq!(episode.replans, 0);
        assert_eq!(episode.steps.len(), 1);
    }

    #[test]
    fn prediction_mismatch_triggers_replan() {
        let mut sensor = FixedSensor(State::default());
        let mut actuator = MismatchActuator;
        let mut world = LyingWorld;
        let episode = run_episode(
            &mut sensor,
            &mut actuator,
            &mut world,
            &MismatchPlanner,
            &DoneVerifier,
            goal(),
            &LoopConfig::default(),
        );
        assert!(episode.success);
        assert_eq!(episode.replans, 1);
        assert_eq!(episode.steps.len(), 2);
    }

    #[test]
    fn three_step_plan_succeeds() {
        let mut sensor = FixedSensor(State::default());
        let mut actuator = TableActuator { fail_first: false };
        let mut world = CountingWorld { updates: 0 };
        let planner = FixedPlanner(vec![
            Action::tool("grasp", BTreeMap::new()),
            Action::tool("move", BTreeMap::new()),
            Action::tool("place", BTreeMap::new()),
        ]);
        let episode = run_episode(
            &mut sensor,
            &mut actuator,
            &mut world,
            &planner,
            &DoneVerifier,
            goal(),
            &LoopConfig::default(),
        );
        assert!(episode.success);
        assert_eq!(episode.steps.len(), 3);
        assert_eq!(episode.replans, 0);
    }
}
