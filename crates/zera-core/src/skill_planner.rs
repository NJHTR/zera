//! A planner that selects a learned skill by matching its postcondition to the
//! goal and checking its precondition against the current state.
//!
//! This is the M3.5 bridge: `SymbolicWorldModel` is used to score the first
//! action's predicted confidence, and `Skill::prepare` enforces preconditions.

use crate::runtime::{Action, Facts, Goal, Plan, Planner, State, WorldModel};
use crate::skill::{Skill, SkillLibrary};

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct SkillMatch {
    pub skill: String,
    pub bindings: Facts,
    pub actions: Vec<Action>,
    pub postcondition: Facts,
    pub score: f32,
}

#[derive(Clone, Debug)]
pub struct SkillPlanner {
    pub library: SkillLibrary,
}

impl SkillPlanner {
    pub fn new(library: SkillLibrary) -> Self {
        Self { library }
    }

    /// Bind a skill's postcondition parameters to the goal.
    fn bind(&self, skill: &Skill, goal: &Facts) -> Option<Facts> {
        let mut bindings = Facts::new();
        for (key, value) in &skill.postcondition {
            let goal_value = goal.get(key)?;
            if let Some(param) = value.strip_prefix('$') {
                if let Some(previous) = bindings.get(param) {
                    if previous != goal_value {
                        return None;
                    }
                } else {
                    bindings.insert(param.to_string(), goal_value.clone());
                }
            } else if value != goal_value {
                return None;
            }
        }
        if skill
            .params
            .iter()
            .all(|param| bindings.contains_key(param))
        {
            Some(bindings)
        } else {
            None
        }
    }

    pub fn best_match(
        &self,
        state: &State,
        goal: &Goal,
        world: &dyn WorldModel,
    ) -> Option<SkillMatch> {
        let mut best: Option<SkillMatch> = None;
        for skill in &self.library.skills {
            let Some(bindings) = self.bind(skill, &goal.condition) else {
                continue;
            };
            let Ok(prepared) = skill.prepare(&state.facts, &bindings) else {
                continue;
            };
            let confidence = prepared
                .actions
                .first()
                .map(|action| world.predict(state, action).confidence)
                .unwrap_or(0.0);
            let score = skill.postcondition.len() as f32 + confidence;
            let candidate = SkillMatch {
                skill: skill.name.clone(),
                bindings,
                actions: prepared.actions,
                postcondition: prepared.postcondition,
                score,
            };
            if best
                .as_ref()
                .map(|b| candidate.score > b.score)
                .unwrap_or(true)
            {
                best = Some(candidate);
            }
        }
        best
    }
}

impl Planner for SkillPlanner {
    fn plan(&self, state: &State, goal: &Goal, world: &dyn WorldModel) -> Plan {
        self.best_match(state, goal, world)
            .map(|matched| Plan::new(matched.actions))
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::{Prediction, Transition};
    use crate::skill::{induce_skill, Skill};
    use std::collections::BTreeMap;

    struct NoopWorld;
    impl WorldModel for NoopWorld {
        fn predict(&self, _state: &State, _action: &Action) -> Prediction {
            Prediction::default()
        }
        fn update(&mut self, _transition: &Transition) {}
    }

    fn skill() -> Skill {
        let demo = vec![
            Action::tool("grasp", BTreeMap::from([("object".into(), "cup".into())])),
            Action::tool(
                "place",
                BTreeMap::from([
                    ("object".into(), "cup".into()),
                    ("target".into(), "table".into()),
                ]),
            ),
        ];
        let mut skill = induce_skill(
            "place_object",
            &demo,
            &[("object", "object"), ("target", "target")],
            BTreeMap::from([
                ("placed".into(), "$object".into()),
                ("at".into(), "$target".into()),
            ]),
        );
        skill.precondition = BTreeMap::from([("hand".into(), "empty".into())]);
        skill
    }

    #[test]
    fn planner_binds_goal_and_checks_precondition() {
        let mut library = SkillLibrary::default();
        library.add(skill());
        let planner = SkillPlanner::new(library);
        let state = State::new(BTreeMap::from([("hand".into(), "empty".into())]));
        let goal = Goal {
            id: "g".into(),
            description: "put apple on desk".into(),
            condition: BTreeMap::from([
                ("placed".into(), "apple".into()),
                ("at".into(), "desk".into()),
            ]),
        };
        let matched = planner
            .best_match(&state, &goal, &NoopWorld)
            .expect("skill should match");
        assert_eq!(matched.bindings.get("object").unwrap(), "apple");
        assert_eq!(matched.bindings.get("target").unwrap(), "desk");
        assert_eq!(matched.actions.len(), 2);
    }

    #[test]
    fn planner_rejects_unmet_precondition() {
        let mut library = SkillLibrary::default();
        library.add(skill());
        let planner = SkillPlanner::new(library);
        let state = State::new(BTreeMap::from([("hand".into(), "full".into())]));
        let goal = Goal {
            id: "g".into(),
            description: "put apple on desk".into(),
            condition: BTreeMap::from([
                ("placed".into(), "apple".into()),
                ("at".into(), "desk".into()),
            ]),
        };
        assert!(planner.best_match(&state, &goal, &NoopWorld).is_none());
    }

    struct ConfidenceWorld;
    impl WorldModel for ConfidenceWorld {
        fn predict(&self, _state: &State, action: &Action) -> Prediction {
            let Action::Tool { name, .. } = action;
            if name == "preferred" {
                Prediction {
                    expected: BTreeMap::from([("done".into(), "yes".into())]),
                    confidence: 1.0,
                }
            } else {
                Prediction::default()
            }
        }
        fn update(&mut self, _transition: &Transition) {}
    }

    fn one_step_skill(name: &str, tool: &str) -> Skill {
        Skill {
            id: 0,
            name: name.into(),
            params: Vec::new(),
            steps: vec![crate::skill::SkillStep {
                tool: tool.into(),
                args: BTreeMap::new(),
            }],
            precondition: BTreeMap::new(),
            postcondition: BTreeMap::from([("done".into(), "yes".into())]),
        }
    }

    #[test]
    fn planner_prefers_the_skill_world_model_predicts_better() {
        let mut library = SkillLibrary::default();
        library.add(one_step_skill("preferred-skill", "preferred"));
        library.add(one_step_skill("weak-skill", "weak"));
        let planner = SkillPlanner::new(library);
        let state = State::default();
        let goal = Goal {
            id: "g".into(),
            description: "finish".into(),
            condition: BTreeMap::from([("done".into(), "yes".into())]),
        };
        let matched = planner
            .best_match(&state, &goal, &ConfidenceWorld)
            .expect("one skill should match");
        assert_eq!(matched.skill, "preferred-skill");
    }
}
