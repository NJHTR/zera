//! The agent: memory + teaching loop + simple grounded command parser.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::memory::{normalize_word, ActionPattern, Concept, Memory, MemoryStatus};
use crate::runtime::Action;
use crate::skill::{
    induce_skill, induce_skill_from_demos, induce_skill_from_traces, Facts, InduceError,
    PrepareError, PreparedSkill, Skill, SkillDemo,
};
use crate::store::{Store, StoreError};

#[derive(Debug, Error)]
pub enum AgentError {
    #[error("store: {0}")]
    Store(#[from] StoreError),
    #[error("word must not be empty")]
    EmptyWord,
    #[error("name must not be empty")]
    EmptyName,
    #[error("induction: {0}")]
    Induce(#[from] InduceError),
    #[error("unknown skill: {0}")]
    UnknownSkill(String),
    #[error("prepare: {0}")]
    Prepare(#[from] PrepareError),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SkillTeachOutcome {
    pub skill: Skill,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TeachOutcome {
    pub concept: Concept,
    pub created: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ActionTeachOutcome {
    pub pattern: ActionPattern,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CommandOutcome {
    Action {
        verb: String,
        tool: String,
        object: String,
        concept: Concept,
    },
    UnknownWord {
        word: String,
    },
    NeedClarification {
        message: String,
    },
}

#[derive(Clone, Debug)]
pub struct Agent {
    pub memory: Memory,
    pub store: Store,
}

impl Agent {
    pub fn birth(dir: impl AsRef<Path>) -> Result<Self, AgentError> {
        let store = Store::new(dir);
        let memory = store.birth()?;
        Ok(Self { memory, store })
    }

    pub fn load_or_birth(dir: impl AsRef<Path>) -> Result<Self, AgentError> {
        let store = Store::new(dir);
        let memory = store.load_or_birth()?;
        Ok(Self { memory, store })
    }

    pub fn save(&self) -> Result<(), AgentError> {
        self.store.save(&self.memory)?;
        Ok(())
    }

    pub fn teach_word(
        &mut self,
        word: &str,
        features: BTreeMap<String, String>,
    ) -> Result<TeachOutcome, AgentError> {
        let word = normalize_word(word);
        if word.is_empty() {
            return Err(AgentError::EmptyWord);
        }
        let (id, created) = self.memory.learn_word(&word, features);
        let concept = self
            .memory
            .concepts
            .get(&id)
            .expect("learn_word returns an existing concept")
            .clone();
        self.store.save(&self.memory)?;
        self.store.append_event(
            "teach_word",
            &format!("{} -> #{} created={created}", word, id),
        )?;
        Ok(TeachOutcome { concept, created })
    }

    pub fn teach_action(
        &mut self,
        phrase: &str,
        tool: &str,
        object_arg: &str,
    ) -> Result<ActionTeachOutcome, AgentError> {
        let phrase = normalize_word(phrase);
        if phrase.is_empty() {
            return Err(AgentError::EmptyWord);
        }
        let pattern = self.memory.learn_action(&phrase, tool, object_arg);
        self.store.save(&self.memory)?;
        self.store
            .append_event("teach_action", &format!("{} -> {}", phrase, tool))?;
        Ok(ActionTeachOutcome { pattern })
    }

    pub fn teach_skill(
        &mut self,
        name: &str,
        demo: Vec<Action>,
        parameterize: &[(&str, &str)],
        postcondition: Facts,
    ) -> Result<Skill, AgentError> {
        if name.trim().is_empty() {
            return Err(AgentError::EmptyName);
        }
        let skill = induce_skill(name, &demo, parameterize, postcondition);
        let skill = self.memory.skills.add(skill);
        self.store.save(&self.memory)?;
        self.store.append_event(
            "teach_skill",
            &format!("{name} ({} steps)", skill.steps.len()),
        )?;
        Ok(skill)
    }

    pub fn teach_skill_from_demos(
        &mut self,
        name: &str,
        demos: Vec<Vec<Action>>,
        postcondition: Facts,
    ) -> Result<Skill, AgentError> {
        if name.trim().is_empty() {
            return Err(AgentError::EmptyName);
        }
        let skill = induce_skill_from_demos(name, &demos, postcondition)?;
        let skill = self.memory.skills.add(skill);
        self.store.save(&self.memory)?;
        self.store.append_event(
            "teach_skill_demos",
            &format!("{name} ({} demos)", demos.len()),
        )?;
        Ok(skill)
    }

    pub fn teach_skill_from_traces(
        &mut self,
        name: &str,
        demos: Vec<SkillDemo>,
        postcondition: Facts,
    ) -> Result<Skill, AgentError> {
        if name.trim().is_empty() {
            return Err(AgentError::EmptyName);
        }
        let skill = induce_skill_from_traces(name, &demos, postcondition)?;
        let skill = self.memory.skills.add(skill);
        self.store.save(&self.memory)?;
        self.store.append_event(
            "teach_skill_traces",
            &format!("{name} ({} traces)", demos.len()),
        )?;
        Ok(skill)
    }

    pub fn skill(&self, name: &str) -> Option<&Skill> {
        self.memory.skills.find(name)
    }

    pub fn instantiate_skill(&self, name: &str, bindings: &Facts) -> Option<(Vec<Action>, Facts)> {
        let skill = self.memory.skills.find(name)?;
        Some((
            skill.instantiate(bindings),
            skill.instantiated_postcondition(bindings),
        ))
    }

    pub fn prepare_skill(
        &self,
        name: &str,
        bindings: &Facts,
        state: &Facts,
    ) -> Result<PreparedSkill, AgentError> {
        let skill = self
            .memory
            .skills
            .find(name)
            .ok_or_else(|| AgentError::UnknownSkill(name.to_string()))?;
        Ok(skill.prepare(state, bindings)?)
    }

    pub fn correct(
        &mut self,
        word: &str,
        features: BTreeMap<String, String>,
    ) -> Result<Option<Concept>, AgentError> {
        let updated = self.memory.correct(word, features);
        self.store.save(&self.memory)?;
        self.store
            .append_event("correct", &format!("{}", normalize_word(word)))?;
        Ok(updated)
    }

    pub fn ask(&self, word: &str) -> Option<Concept> {
        self.memory.concept_for(word).cloned()
    }

    pub fn command(&self, text: &str) -> CommandOutcome {
        let text = text.trim();
        if text.is_empty() {
            return CommandOutcome::NeedClarification {
                message: "你想让我做什么？".to_string(),
            };
        }

        let Some((pattern, object)) = self.memory.match_action(text) else {
            return CommandOutcome::NeedClarification {
                message: "我还没学过这个动作；先教我“这个说法对应哪个工具”。".to_string(),
            };
        };

        if object.is_empty() {
            return CommandOutcome::NeedClarification {
                message: format!("{}什么？", pattern.phrase),
            };
        }

        match self.memory.concept_for(&object) {
            Some(concept) => CommandOutcome::Action {
                verb: pattern.phrase,
                tool: pattern.tool,
                object: normalize_word(&object),
                concept: concept.clone(),
            },
            None => CommandOutcome::UnknownWord {
                word: normalize_word(&object),
            },
        }
    }

    pub fn status(&self) -> MemoryStatus {
        self.memory.status()
    }
}
