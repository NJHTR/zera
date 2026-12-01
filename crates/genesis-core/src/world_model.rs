//! A learnable symbolic world model.
//!
//! It does not know physics. It remembers observed `(action -> after-state)`
//! outcomes and predicts the most frequent one, with a confidence based on
//! counts. This is the first real `WorldModel` implementation; continuous or
//! visual models can replace it later without changing the loop.

use std::collections::HashMap;

use crate::runtime::{Action, Facts, Prediction, State, Transition, WorldModel};

#[derive(Clone, Debug, Default)]
pub struct SymbolicWorldModel {
    observations: HashMap<String, Vec<(Facts, u32)>>,
}

fn action_key(action: &Action) -> String {
    let Action::Tool { name, args } = action;
    let args = args
        .iter()
        .map(|(key, value)| format!("{key}={value}"))
        .collect::<Vec<_>>()
        .join("&");
    format!("{name}?{args}")
}

impl SymbolicWorldModel {
    pub fn observations(&self, action: &Action) -> u32 {
        self.observations
            .get(&action_key(action))
            .map(|rows| rows.iter().map(|(_, count)| count).sum())
            .unwrap_or(0)
    }

    pub fn uncertainty(&self, action: &Action) -> f32 {
        1.0 - self.predict(&State::default(), action).confidence
    }
}

impl WorldModel for SymbolicWorldModel {
    fn predict(&self, _state: &State, action: &Action) -> Prediction {
        let Some(rows) = self.observations.get(&action_key(action)) else {
            return Prediction::default();
        };
        let total: u32 = rows.iter().map(|(_, count)| count).sum();
        let Some((facts, count)) = rows.iter().max_by_key(|(_, count)| count) else {
            return Prediction::default();
        };
        Prediction {
            expected: facts.clone(),
            confidence: *count as f32 / total as f32,
        }
    }

    fn update(&mut self, transition: &Transition) {
        let key = action_key(&transition.action);
        let after = transition.after.facts.clone();
        let rows = self.observations.entry(key).or_default();
        if let Some(row) = rows.iter_mut().find(|(facts, _)| *facts == after) {
            row.1 += 1;
        } else {
            rows.push((after, 1));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn transition(state: Facts) -> Transition {
        Transition {
            before: State::default(),
            action: Action::tool("place", BTreeMap::new()),
            prediction: Prediction::default(),
            after: State::new(state),
        }
    }

    #[test]
    fn learns_and_predicts_the_observed_outcome() {
        let mut model = SymbolicWorldModel::default();
        let action = Action::tool("place", BTreeMap::new());
        assert_eq!(model.predict(&State::default(), &action).confidence, 0.0);
        model.update(&transition(BTreeMap::from([("done".into(), "yes".into())])));
        let prediction = model.predict(&State::default(), &action);
        assert_eq!(prediction.expected.get("done").unwrap(), "yes");
        assert_eq!(prediction.confidence, 1.0);
        assert_eq!(model.uncertainty(&action), 0.0);
    }

    #[test]
    fn conflicting_observations_reduce_confidence() {
        let mut model = SymbolicWorldModel::default();
        let action = Action::tool("place", BTreeMap::new());
        model.update(&transition(BTreeMap::from([("done".into(), "yes".into())])));
        model.update(&transition(BTreeMap::from([("done".into(), "no".into())])));
        let prediction = model.predict(&State::default(), &action);
        assert_eq!(prediction.confidence, 0.5);
        assert_eq!(model.uncertainty(&action), 0.5);
    }
}
