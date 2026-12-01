//! Episodic + semantic memory for the infant.

use std::collections::{BTreeMap, HashMap};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::skill::SkillLibrary;

pub type ConceptId = u64;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Concept {
    pub id: ConceptId,
    pub features: BTreeMap<String, String>,
    pub words: Vec<String>,
}

impl Concept {
    pub fn summary(&self) -> String {
        let features = self
            .features
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join(", ");
        format!("#{} [{}] <- {:?}", self.id, features, self.words)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionPattern {
    pub id: u64,
    pub phrase: String,
    pub tool: String,
    pub object_arg: String,
    pub uses: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Episode {
    pub at: u64,
    pub kind: String,
    pub detail: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Memory {
    pub concepts: BTreeMap<ConceptId, Concept>,
    pub lexicon: HashMap<String, ConceptId>,
    #[serde(default)]
    pub action_patterns: Vec<ActionPattern>,
    #[serde(default)]
    pub skills: SkillLibrary,
    pub episodes: Vec<Episode>,
    pub next_id: ConceptId,
    #[serde(default)]
    pub next_action_id: u64,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn normalize_word(word: &str) -> String {
    word.trim()
        .trim_matches(|c: char| c.is_ascii_punctuation())
        .to_string()
}

impl Memory {
    pub fn record(&mut self, kind: impl Into<String>, detail: impl Into<String>) {
        self.episodes.push(Episode {
            at: now(),
            kind: kind.into(),
            detail: detail.into(),
        });
        if self.episodes.len() > 20_000 {
            self.episodes.drain(0..10_000);
        }
    }

    /// Ground a word to a concept. Reuses a concept with identical features.
    pub fn learn_word(
        &mut self,
        word: &str,
        features: BTreeMap<String, String>,
    ) -> (ConceptId, bool) {
        let word = normalize_word(word);
        if let Some(id) = self.lexicon.get(&word).copied() {
            let concept = self
                .concepts
                .get_mut(&id)
                .expect("lexicon points to concept");
            for (k, v) in features {
                concept.features.insert(k, v);
            }
            self.record("teach_word", format!("updated {word} -> #{id}"));
            return (id, false);
        }

        let existing = self
            .concepts
            .values()
            .find(|c| c.features == features)
            .map(|c| c.id);

        let id = if let Some(id) = existing {
            id
        } else {
            let id = self.next_id;
            self.next_id += 1;
            self.concepts.insert(
                id,
                Concept {
                    id,
                    features,
                    words: Vec::new(),
                },
            );
            id
        };

        let concept = self.concepts.get_mut(&id).expect("concept exists");
        if !concept.words.contains(&word) {
            concept.words.push(word.clone());
        }
        self.lexicon.insert(word.clone(), id);
        self.record("teach_word", format!("learned {word} -> #{id}"));
        (id, true)
    }

    /// Learn a spoken action phrase ("拿") and the tool it invokes ("grasp").
    pub fn learn_action(&mut self, phrase: &str, tool: &str, object_arg: &str) -> ActionPattern {
        let phrase = normalize_word(phrase);
        if let Some(existing) = self.action_patterns.iter_mut().find(|p| p.phrase == phrase) {
            existing.tool = tool.to_string();
            existing.object_arg = object_arg.to_string();
            let out = existing.clone();
            self.record("teach_action", format!("updated {phrase} -> {tool}"));
            return out;
        }
        let pattern = ActionPattern {
            id: self.next_action_id,
            phrase: phrase.clone(),
            tool: tool.to_string(),
            object_arg: object_arg.to_string(),
            uses: 0,
        };
        self.next_action_id += 1;
        self.action_patterns.push(pattern.clone());
        self.record("teach_action", format!("learned {phrase} -> {tool}"));
        pattern
    }

    /// Longest learned action phrase that prefixes `text`, plus the remaining object.
    pub fn match_action(&self, text: &str) -> Option<(ActionPattern, String)> {
        self.action_patterns
            .iter()
            .filter(|p| !p.phrase.is_empty() && text.starts_with(&p.phrase))
            .max_by_key(|p| p.phrase.chars().count())
            .map(|p| {
                let rest = text[p.phrase.len()..].trim().to_string();
                (p.clone(), rest)
            })
    }

    pub fn correct(&mut self, word: &str, features: BTreeMap<String, String>) -> Option<Concept> {
        let word = normalize_word(word);
        let id = *self.lexicon.get(&word)?;
        let concept = self.concepts.get_mut(&id)?;
        for (k, v) in features {
            concept.features.insert(k, v);
        }
        let snapshot = concept.clone();
        self.record("correct", format!("corrected {word} -> #{id}"));
        Some(snapshot)
    }

    pub fn concept_for(&self, word: &str) -> Option<&Concept> {
        let word = normalize_word(word);
        self.lexicon.get(&word).and_then(|id| self.concepts.get(id))
    }

    pub fn status(&self) -> MemoryStatus {
        MemoryStatus {
            concepts: self.concepts.len(),
            words: self.lexicon.len(),
            actions: self.action_patterns.len(),
            skills: self.skills.skills.len(),
            episodes: self.episodes.len(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MemoryStatus {
    pub concepts: usize,
    pub words: usize,
    pub actions: usize,
    pub skills: usize,
    pub episodes: usize,
}
