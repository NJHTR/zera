//! Skills induced from demonstrations.
//!
//! A skill is a parameterised program (a sequence of tool calls) with a
//! postcondition. Parameters are explicit holes supplied by the teacher's
//! demonstration, e.g. `grasp(object=$object)` + `place(object=$object,
//! target=$target)`.

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use crate::runtime::{Action, Facts};

#[derive(Debug, Error)]
pub enum InduceError {
    #[error("need at least two demonstrations")]
    NotEnoughDemos,
    #[error("demonstrations must not be empty")]
    EmptyDemo,
    #[error("demonstrations have different lengths")]
    LengthMismatch,
    #[error("step {step}: tool differs across demonstrations")]
    ToolMismatch { step: usize },
    #[error("step {step}: argument keys differ across demonstrations")]
    ArgsMismatch { step: usize },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillStep {
    pub tool: String,
    pub args: Facts,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Skill {
    pub id: u64,
    pub name: String,
    pub params: Vec<String>,
    pub steps: Vec<SkillStep>,
    #[serde(default)]
    pub precondition: Facts,
    pub postcondition: Facts,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SkillDemo {
    pub before: Facts,
    pub actions: Vec<Action>,
    pub after: Facts,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SkillLibrary {
    pub skills: Vec<Skill>,
    #[serde(default)]
    pub next_id: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PreparedSkill {
    pub actions: Vec<Action>,
    pub precondition: Facts,
    pub postcondition: Facts,
}

#[derive(Debug, Error)]
pub enum PrepareError {
    #[error("precondition not met: {missing:?}")]
    Precondition { missing: Facts },
}

fn substitute(value: &str, bindings: &Facts) -> String {
    if let Some(name) = value.strip_prefix('$') {
        bindings
            .get(name)
            .cloned()
            .unwrap_or_else(|| value.to_string())
    } else {
        value.to_string()
    }
}

fn substitute_facts(facts: &Facts, bindings: &Facts) -> Facts {
    facts
        .iter()
        .map(|(k, v)| (substitute(k, bindings), substitute(v, bindings)))
        .collect()
}

impl Skill {
    pub fn instantiate(&self, bindings: &Facts) -> Vec<Action> {
        self.steps
            .iter()
            .map(|step| Action::tool(step.tool.clone(), substitute_facts(&step.args, bindings)))
            .collect()
    }

    pub fn instantiated_postcondition(&self, bindings: &Facts) -> Facts {
        substitute_facts(&self.postcondition, bindings)
    }

    pub fn precondition_for(&self, bindings: &Facts) -> Facts {
        substitute_facts(&self.precondition, bindings)
    }

    pub fn check_precondition(&self, state: &Facts, bindings: &Facts) -> bool {
        self.precondition_for(bindings)
            .iter()
            .all(|(key, value)| state.get(key) == Some(value))
    }

    pub fn prepare(&self, state: &Facts, bindings: &Facts) -> Result<PreparedSkill, PrepareError> {
        let precondition = self.precondition_for(bindings);
        let missing = precondition
            .iter()
            .filter(|(key, value)| state.get(*key) != Some(*value))
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect::<Facts>();
        if !missing.is_empty() {
            return Err(PrepareError::Precondition { missing });
        }
        Ok(PreparedSkill {
            actions: self.instantiate(bindings),
            precondition,
            postcondition: self.instantiated_postcondition(bindings),
        })
    }
}

impl SkillLibrary {
    pub fn add(&mut self, mut skill: Skill) -> Skill {
        skill.id = self.next_id;
        self.next_id += 1;
        self.skills.push(skill.clone());
        skill
    }

    pub fn find(&self, name: &str) -> Option<&Skill> {
        self.skills.iter().find(|s| s.name == name)
    }
}

/// Induce a skill from one demonstration.
///
/// `parameterize` maps a tool argument key to a parameter name, e.g.
/// `object -> object`, `target -> target`. Every occurrence of that argument
/// key in the demo becomes `$param`.
pub fn induce_skill(
    name: &str,
    demo: &[Action],
    parameterize: &[(&str, &str)],
    postcondition: Facts,
) -> Skill {
    let mut params = Vec::new();
    for (_, param) in parameterize {
        if !params.contains(&param.to_string()) {
            params.push(param.to_string());
        }
    }

    let steps = demo
        .iter()
        .map(|action| {
            let Action::Tool { name, args } = action;
            let mut out = Facts::new();
            for (key, value) in args {
                if let Some((_, param)) = parameterize.iter().find(|(k, _)| k == key) {
                    out.insert(key.clone(), format!("${param}"));
                } else {
                    out.insert(key.clone(), value.clone());
                }
            }
            SkillStep {
                tool: name.clone(),
                args: out,
            }
        })
        .collect();

    Skill {
        id: 0,
        name: name.to_string(),
        params,
        steps,
        precondition: Facts::new(),
        postcondition,
    }
}

/// Induce a skill from at least two demonstrations, discovering parameters
/// automatically: an argument becomes a parameter when its value differs
/// across demonstrations.
pub fn induce_skill_from_demos(
    name: &str,
    demos: &[Vec<Action>],
    postcondition: Facts,
) -> Result<Skill, InduceError> {
    if demos.len() < 2 {
        return Err(InduceError::NotEnoughDemos);
    }
    let len = demos[0].len();
    if len == 0 {
        return Err(InduceError::EmptyDemo);
    }
    if demos.iter().any(|d| d.len() != len) {
        return Err(InduceError::LengthMismatch);
    }

    let mut params = Vec::new();
    let mut steps = Vec::new();

    for step_index in 0..len {
        let mut tool_name: Option<String> = None;
        let mut keys: Option<Vec<String>> = None;

        for demo in demos {
            let Action::Tool { name: tool, args } = &demo[step_index];
            let current_keys = args.keys().cloned().collect::<Vec<_>>();
            match (&tool_name, &keys) {
                (None, None) => {
                    tool_name = Some(tool.clone());
                    keys = Some(current_keys);
                }
                (Some(expected), Some(expected_keys)) => {
                    if expected != tool {
                        return Err(InduceError::ToolMismatch { step: step_index });
                    }
                    if expected_keys != &current_keys {
                        return Err(InduceError::ArgsMismatch { step: step_index });
                    }
                }
                _ => unreachable!("tool and keys are set together"),
            }
        }

        let tool = tool_name.expect("at least two demos");
        let keys = keys.expect("at least two demos");
        let mut args = Facts::new();
        for key in keys {
            let values = demos
                .iter()
                .map(|demo| {
                    let Action::Tool { args, .. } = &demo[step_index];
                    args.get(&key).expect("key checked above").clone()
                })
                .collect::<Vec<_>>();
            let first = &values[0];
            if values.iter().all(|value| value == first) {
                args.insert(key, first.clone());
            } else {
                if !params.contains(&key) {
                    params.push(key.clone());
                }
                args.insert(key.clone(), format!("${key}"));
            }
        }
        steps.push(SkillStep { tool, args });
    }

    Ok(Skill {
        id: 0,
        name: name.to_string(),
        params,
        steps,
        precondition: Facts::new(),
        postcondition,
    })
}

/// Induce from demonstrations that include before/after states, and infer a
/// precondition from facts common to every demonstration's before-state.
pub fn induce_skill_from_traces(
    name: &str,
    demos: &[SkillDemo],
    postcondition: Facts,
) -> Result<Skill, InduceError> {
    if demos.len() < 2 {
        return Err(InduceError::NotEnoughDemos);
    }
    let actions = demos
        .iter()
        .map(|demo| demo.actions.clone())
        .collect::<Vec<_>>();
    let mut skill = induce_skill_from_demos(name, &actions, postcondition)?;
    skill.precondition = demos[0]
        .before
        .iter()
        .filter(|(key, value)| {
            demos
                .iter()
                .all(|demo| demo.before.get(*key) == Some(*value))
        })
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect();
    Ok(skill)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn demo() -> Vec<Action> {
        vec![
            Action::tool("grasp", BTreeMap::from([("object".into(), "cup".into())])),
            Action::tool(
                "place",
                BTreeMap::from([
                    ("object".into(), "cup".into()),
                    ("target".into(), "table".into()),
                ]),
            ),
        ]
    }

    #[test]
    fn one_demo_becomes_a_parameterised_skill() {
        let skill = induce_skill(
            "place_object",
            &demo(),
            &[("object", "object"), ("target", "target")],
            BTreeMap::from([
                ("placed".into(), "$object".into()),
                ("at".into(), "$target".into()),
            ]),
        );
        assert_eq!(skill.params, vec!["object", "target"]);
        assert_eq!(skill.steps[0].args.get("object").unwrap(), "$object");
        assert_eq!(skill.steps[1].args.get("target").unwrap(), "$target");

        let actions = skill.instantiate(&BTreeMap::from([
            ("object".into(), "apple".into()),
            ("target".into(), "desk".into()),
        ]));
        assert_eq!(actions.len(), 2);
        let Action::Tool { name, args } = &actions[0];
        assert_eq!(name, "grasp");
        assert_eq!(args.get("object").unwrap(), "apple");
        let Action::Tool { name, args } = &actions[1];
        assert_eq!(name, "place");
        assert_eq!(args.get("target").unwrap(), "desk");

        let post = skill.instantiated_postcondition(&BTreeMap::from([
            ("object".into(), "apple".into()),
            ("target".into(), "desk".into()),
        ]));
        assert_eq!(post.get("placed").unwrap(), "apple");
        assert_eq!(post.get("at").unwrap(), "desk");
    }

    #[test]
    fn two_demos_discover_parameters_without_a_hint() {
        let second = vec![
            Action::tool("grasp", BTreeMap::from([("object".into(), "apple".into())])),
            Action::tool(
                "place",
                BTreeMap::from([
                    ("object".into(), "apple".into()),
                    ("target".into(), "desk".into()),
                ]),
            ),
        ];
        let skill = induce_skill_from_demos(
            "place_object",
            &[demo(), second],
            BTreeMap::from([
                ("placed".into(), "$object".into()),
                ("at".into(), "$target".into()),
            ]),
        )
        .unwrap();
        assert_eq!(skill.params, vec!["object", "target"]);
        assert_eq!(skill.steps[0].args.get("object").unwrap(), "$object");
        assert_eq!(skill.steps[1].args.get("target").unwrap(), "$target");

        let actions = skill.instantiate(&BTreeMap::from([
            ("object".into(), "bottle".into()),
            ("target".into(), "shelf".into()),
        ]));
        let Action::Tool { args, .. } = &actions[1];
        assert_eq!(args.get("object").unwrap(), "bottle");
        assert_eq!(args.get("target").unwrap(), "shelf");
    }

    #[test]
    fn traces_infer_a_common_precondition() {
        let before = BTreeMap::from([("hand".into(), "empty".into())]);
        let after = BTreeMap::from([("placed".into(), "cup".into())]);
        let second = vec![
            Action::tool("grasp", BTreeMap::from([("object".into(), "apple".into())])),
            Action::tool(
                "place",
                BTreeMap::from([
                    ("object".into(), "apple".into()),
                    ("target".into(), "desk".into()),
                ]),
            ),
        ];
        let demos = vec![
            SkillDemo {
                before: before.clone(),
                actions: demo(),
                after: after.clone(),
            },
            SkillDemo {
                before: before.clone(),
                actions: second,
                after,
            },
        ];
        let skill = induce_skill_from_traces(
            "place_object",
            &demos,
            BTreeMap::from([("placed".into(), "$object".into())]),
        )
        .unwrap();
        assert_eq!(skill.precondition.get("hand").unwrap(), "empty");
        assert!(skill.check_precondition(&before, &BTreeMap::new()));
        assert!(!skill.check_precondition(
            &BTreeMap::from([("hand".into(), "full".into())]),
            &BTreeMap::new()
        ));
    }
}
