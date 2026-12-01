//! Zera core: a tiny, teachable, persistent digital infant.
//!
//! No language model. Words are grounded to structured concepts supplied by a
//! caregiver; commands are parsed against the learned lexicon.

pub mod agent;
pub mod memory;
pub mod protocol;
pub mod runtime;
pub mod sandbox;
pub mod skill;
pub mod skill_planner;
pub mod store;
pub mod world_model;

pub use agent::{ActionTeachOutcome, Agent, CommandOutcome, SkillTeachOutcome, TeachOutcome};
pub use memory::{ActionPattern, Concept, ConceptId, Episode, Memory};
pub use protocol::{ApiResponse, TeacherRequest};
pub use runtime::{
    run_episode, Action, EpisodeTrace, Failure, FailureKind, Goal, LoopConfig, Outcome, Plan,
    Planner, Prediction, Sensor, State, Step, Transition, Verifier, WorldModel,
};
pub use sandbox::FileSandbox;
pub use skill::{
    induce_skill, induce_skill_from_demos, induce_skill_from_traces, InduceError, PrepareError,
    PreparedSkill, Skill, SkillDemo, SkillLibrary, SkillStep,
};
pub use skill_planner::{SkillMatch, SkillPlanner};
pub use world_model::SymbolicWorldModel;

#[cfg(test)]
mod tests;
