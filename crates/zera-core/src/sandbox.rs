//! A tiny file sandbox for real tool calls.
//!
//! It only exposes three tools — `write_file`, `read_file`, `make_dir` — and
//! rejects absolute paths, `..`, and any path that escapes the sandbox root.
//! This is deliberately small: it proves the loop can drive a real actuator
//! without giving the agent a shell.

use std::fs;
use std::path::{Component, Path, PathBuf};

use crate::runtime::{Action, Actuator, Facts, Outcome, State};

#[derive(Clone, Debug)]
pub struct FileSandbox {
    root: PathBuf,
}

impl FileSandbox {
    pub fn new(root: impl AsRef<Path>) -> std::io::Result<Self> {
        let root = root.as_ref().to_path_buf();
        fs::create_dir_all(&root)?;
        Ok(Self {
            root: root.canonicalize()?,
        })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn resolve(&self, relative: &str) -> Option<PathBuf> {
        let path = Path::new(relative);
        if path.is_absolute() {
            return None;
        }
        if path
            .components()
            .any(|component| matches!(component, Component::ParentDir | Component::RootDir))
        {
            return None;
        }
        let joined = self.root.join(path);
        if joined.starts_with(&self.root) {
            Some(joined)
        } else {
            None
        }
    }

    fn failure(_action: &Action, detail: impl Into<String>) -> Outcome {
        Outcome {
            state: State::default(),
            success: false,
            detail: detail.into(),
        }
    }
}

impl Actuator for FileSandbox {
    fn execute(&mut self, action: &Action) -> Outcome {
        let Action::Tool { name, args } = action;
        match name.as_str() {
            "write_file" => {
                let Some(path) = args.get("path").and_then(|p| self.resolve(p)) else {
                    return Self::failure(action, "invalid path");
                };
                let content = args.get("content").cloned().unwrap_or_default();
                if let Some(parent) = path.parent() {
                    if let Err(err) = fs::create_dir_all(parent) {
                        return Self::failure(action, format!("mkdir failed: {err}"));
                    }
                }
                if let Err(err) = fs::write(&path, content) {
                    return Self::failure(action, format!("write failed: {err}"));
                }
                let mut facts = Facts::new();
                facts.insert(
                    format!("exists:{}", args.get("path").cloned().unwrap_or_default()),
                    "true".into(),
                );
                Outcome {
                    state: State::new(facts),
                    success: true,
                    detail: "written".into(),
                }
            }
            "make_dir" => {
                let Some(path) = args.get("path").and_then(|p| self.resolve(p)) else {
                    return Self::failure(action, "invalid path");
                };
                if let Err(err) = fs::create_dir_all(&path) {
                    return Self::failure(action, format!("mkdir failed: {err}"));
                }
                let mut facts = Facts::new();
                facts.insert(
                    format!("exists:{}", args.get("path").cloned().unwrap_or_default()),
                    "true".into(),
                );
                Outcome {
                    state: State::new(facts),
                    success: true,
                    detail: "created".into(),
                }
            }
            "read_file" => {
                let Some(path) = args.get("path").and_then(|p| self.resolve(p)) else {
                    return Self::failure(action, "invalid path");
                };
                match fs::read_to_string(&path) {
                    Ok(content) => {
                        let mut facts = Facts::new();
                        facts.insert(
                            format!("content:{}", args.get("path").cloned().unwrap_or_default()),
                            content.clone(),
                        );
                        Outcome {
                            state: State::new(facts),
                            success: true,
                            detail: content,
                        }
                    }
                    Err(err) => Self::failure(action, format!("read failed: {err}")),
                }
            }
            _ => Self::failure(action, format!("unknown tool: {name}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::{
        run_episode, Goal, LoopConfig, Plan, Planner, Prediction, Sensor, Transition, Verifier,
        WorldModel,
    };
    use std::collections::BTreeMap;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_root(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("zera-sandbox-{tag}-{}-{nanos}", std::process::id()))
    }

    #[test]
    fn writes_and_reads_inside_the_root() {
        let root = temp_root("rw");
        let mut sandbox = FileSandbox::new(&root).unwrap();
        let write = Action::tool(
            "write_file",
            BTreeMap::from([
                ("path".into(), "notes/a.txt".into()),
                ("content".into(), "hello zera".into()),
            ]),
        );
        let outcome = sandbox.execute(&write);
        assert!(outcome.success);
        assert_eq!(
            fs::read_to_string(root.join("notes/a.txt")).unwrap(),
            "hello zera"
        );

        let read = Action::tool(
            "read_file",
            BTreeMap::from([("path".into(), "notes/a.txt".into())]),
        );
        assert_eq!(sandbox.execute(&read).detail, "hello zera");
    }

    #[test]
    fn rejects_traversal_and_absolute_paths() {
        let root = temp_root("traversal");
        let mut sandbox = FileSandbox::new(&root).unwrap();
        for path in ["../escape.txt", "/etc/passwd", "a/../../escape.txt"] {
            let action = Action::tool(
                "write_file",
                BTreeMap::from([
                    ("path".into(), path.into()),
                    ("content".into(), "nope".into()),
                ]),
            );
            let outcome = sandbox.execute(&action);
            assert!(!outcome.success, "path should be rejected: {path}");
        }
    }

    struct EmptySensor;
    impl Sensor for EmptySensor {
        fn observe(&mut self) -> State {
            State::default()
        }
    }

    struct NoopWorld;
    impl WorldModel for NoopWorld {
        fn predict(&self, _state: &State, _action: &Action) -> Prediction {
            Prediction::default()
        }
        fn update(&mut self, _transition: &Transition) {}
    }

    struct FixedPlanner(Vec<Action>);
    impl Planner for FixedPlanner {
        fn plan(&self, _state: &State, _goal: &Goal, _world: &dyn WorldModel) -> Plan {
            Plan::new(self.0.clone())
        }
    }

    struct ExistsVerifier;
    impl Verifier for ExistsVerifier {
        fn verify(&self, goal: &Goal, outcome: &Outcome) -> bool {
            goal.condition
                .iter()
                .all(|(key, value)| outcome.state.facts.get(key) == Some(value))
        }
    }

    #[test]
    fn the_loop_can_drive_a_real_file_tool() {
        let root = temp_root("loop");
        let mut sandbox = FileSandbox::new(&root).unwrap();
        let action = Action::tool(
            "write_file",
            BTreeMap::from([
                ("path".into(), "notes/hello.txt".into()),
                ("content".into(), "written by the loop".into()),
            ]),
        );
        let goal = Goal {
            id: "file-goal".into(),
            description: "create notes/hello.txt".into(),
            condition: BTreeMap::from([("exists:notes/hello.txt".into(), "true".into())]),
        };
        let episode = run_episode(
            &mut EmptySensor,
            &mut sandbox,
            &mut NoopWorld,
            &FixedPlanner(vec![action]),
            &ExistsVerifier,
            goal,
            &LoopConfig::default(),
        );
        assert!(episode.success);
        assert_eq!(
            fs::read_to_string(root.join("notes/hello.txt")).unwrap(),
            "written by the loop"
        );
    }
}
