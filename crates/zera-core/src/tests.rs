#[cfg(test)]
mod tests {
    use crate::runtime::{
        run_episode, Action, Actuator, Goal, LoopConfig, Outcome, Plan, Planner, Prediction,
        Sensor, State, Transition, Verifier, WorldModel,
    };
    use crate::{Agent, CommandOutcome};
    use std::collections::BTreeMap;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!(
            "zera-test-{}-{}-{}",
            tag,
            std::process::id(),
            nanos
        ))
    }

    fn features(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn teach_ask_and_command() {
        let dir = temp_dir("basic");
        let mut agent = Agent::birth(&dir).unwrap();
        let out = agent
            .teach_word("杯子", features(&[("形状", "圆柱"), ("颜色", "红")]))
            .unwrap();
        assert!(out.created);
        assert_eq!(out.concept.words, vec!["杯子".to_string()]);

        let concept = agent.ask("杯子").expect("word is known");
        assert_eq!(concept.features.get("颜色").unwrap(), "红");

        agent.teach_action("拿", "grasp", "object").unwrap();

        match agent.command("拿杯子") {
            CommandOutcome::Action {
                verb,
                tool,
                object,
                concept,
            } => {
                assert_eq!(verb, "拿");
                assert_eq!(tool, "grasp");
                assert_eq!(object, "杯子");
                assert_eq!(concept.features.get("形状").unwrap(), "圆柱");
            }
            other => panic!("expected action, got {other:?}"),
        }

        match agent.command("拿书") {
            CommandOutcome::UnknownWord { word } => assert_eq!(word, "书"),
            other => panic!("expected unknown word, got {other:?}"),
        }

        assert_eq!(agent.status().words, 1);
        assert_eq!(agent.status().concepts, 1);
        assert_eq!(agent.status().actions, 1);
    }

    #[test]
    fn learned_action_phrase_works_on_a_new_word() {
        let dir = temp_dir("action-generalize");
        let mut agent = Agent::birth(&dir).unwrap();
        agent
            .teach_word("苹果", features(&[("形状", "圆"), ("颜色", "红")]))
            .unwrap();
        agent.teach_action("抓", "grasp", "object").unwrap();

        match agent.command("抓苹果") {
            CommandOutcome::Action {
                verb, tool, object, ..
            } => {
                assert_eq!(verb, "抓");
                assert_eq!(tool, "grasp");
                assert_eq!(object, "苹果");
            }
            other => panic!("expected learned action, got {other:?}"),
        }

        match agent.command("拿苹果") {
            CommandOutcome::NeedClarification { .. } => {}
            other => panic!("expected clarification for an untaught phrase, got {other:?}"),
        }
    }

    #[test]
    fn correction_updates_the_concept() {
        let dir = temp_dir("correct");
        let mut agent = Agent::birth(&dir).unwrap();
        agent
            .teach_word("杯子", features(&[("颜色", "红")]))
            .unwrap();
        let updated = agent
            .correct("杯子", features(&[("颜色", "蓝")]))
            .unwrap()
            .expect("known word");
        assert_eq!(updated.features.get("颜色").unwrap(), "蓝");
    }

    #[test]
    fn memory_survives_rebirth() {
        let dir = temp_dir("persist");
        {
            let mut agent = Agent::birth(&dir).unwrap();
            agent
                .teach_word("苹果", features(&[("形状", "圆")]))
                .unwrap();
        }
        let agent = Agent::load_or_birth(&dir).unwrap();
        assert!(agent.ask("苹果").is_some());
        assert_eq!(agent.status().words, 1);
    }

    struct EmptySensor;
    impl Sensor for EmptySensor {
        fn observe(&mut self) -> State {
            State::default()
        }
    }

    struct DemoActuator;
    impl Actuator for DemoActuator {
        fn execute(&mut self, action: &Action) -> Outcome {
            let mut state = State::default();
            let Action::Tool { name, args } = action;
            if name == "place" {
                if let Some(object) = args.get("object") {
                    state.facts.insert("placed".into(), object.clone());
                }
                if let Some(target) = args.get("target") {
                    state.facts.insert("at".into(), target.clone());
                }
            }
            Outcome {
                state,
                success: true,
                detail: "demo".into(),
            }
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

    struct FactsVerifier;
    impl Verifier for FactsVerifier {
        fn verify(&self, goal: &Goal, outcome: &Outcome) -> bool {
            goal.condition
                .iter()
                .all(|(key, value)| outcome.state.facts.get(key) == Some(value))
        }
    }

    #[test]
    fn one_demo_skill_generalizes_to_a_new_object() {
        let dir = temp_dir("m2");
        let mut agent = Agent::birth(&dir).unwrap();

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
        let skill = agent
            .teach_skill(
                "place_object",
                demo,
                &[("object", "object"), ("target", "target")],
                BTreeMap::from([
                    ("placed".into(), "$object".into()),
                    ("at".into(), "$target".into()),
                ]),
            )
            .unwrap();
        assert_eq!(skill.params, vec!["object", "target"]);
        assert_eq!(agent.status().skills, 1);

        for (object, target) in [("apple", "desk"), ("book", "shelf"), ("bottle", "table")] {
            let bindings = BTreeMap::from([
                ("object".into(), object.to_string()),
                ("target".into(), target.to_string()),
            ]);
            let (actions, postcondition) =
                agent.instantiate_skill("place_object", &bindings).unwrap();
            assert_eq!(actions.len(), 2);

            let goal = Goal {
                id: "m2-goal".into(),
                description: format!("put {object} on {target}"),
                condition: postcondition,
            };
            let episode = run_episode(
                &mut EmptySensor,
                &mut DemoActuator,
                &mut NoopWorld,
                &FixedPlanner(actions),
                &FactsVerifier,
                goal,
                &LoopConfig::default(),
            );
            assert!(episode.success, "skill should reach its postcondition");
            assert_eq!(episode.steps.len(), 2);
            let last = episode.steps.last().unwrap();
            assert_eq!(last.outcome.state.facts.get("placed").unwrap(), object);
            assert_eq!(last.outcome.state.facts.get("at").unwrap(), target);
        }
    }

    #[test]
    fn two_demos_discover_parameters_end_to_end() {
        let dir = temp_dir("m2-5");
        let mut agent = Agent::birth(&dir).unwrap();
        let demo = |object: &str, target: &str| {
            vec![
                Action::tool(
                    "grasp",
                    BTreeMap::from([("object".into(), object.to_string())]),
                ),
                Action::tool(
                    "place",
                    BTreeMap::from([
                        ("object".into(), object.to_string()),
                        ("target".into(), target.to_string()),
                    ]),
                ),
            ]
        };
        let skill = agent
            .teach_skill_from_demos(
                "place_object",
                vec![demo("cup", "table"), demo("apple", "desk")],
                BTreeMap::from([
                    ("placed".into(), "$object".into()),
                    ("at".into(), "$target".into()),
                ]),
            )
            .unwrap();
        assert_eq!(skill.params, vec!["object", "target"]);

        let bindings = BTreeMap::from([
            ("object".into(), "bottle".into()),
            ("target".into(), "shelf".into()),
        ]);
        let (actions, postcondition) = agent.instantiate_skill("place_object", &bindings).unwrap();
        let goal = Goal {
            id: "m2-5-goal".into(),
            description: "put bottle on shelf".into(),
            condition: postcondition,
        };
        let episode = run_episode(
            &mut EmptySensor,
            &mut DemoActuator,
            &mut NoopWorld,
            &FixedPlanner(actions),
            &FactsVerifier,
            goal,
            &LoopConfig::default(),
        );
        assert!(episode.success);
        assert_eq!(
            episode
                .steps
                .last()
                .unwrap()
                .outcome
                .state
                .facts
                .get("placed")
                .unwrap(),
            "bottle"
        );
    }

    #[test]
    fn prepare_skill_enforces_precondition() {
        let dir = temp_dir("prepare");
        let mut agent = Agent::birth(&dir).unwrap();
        let demo = |object: &str, target: &str| crate::SkillDemo {
            before: BTreeMap::from([("hand".into(), "empty".into())]),
            actions: vec![
                Action::tool(
                    "grasp",
                    BTreeMap::from([("object".into(), object.to_string())]),
                ),
                Action::tool(
                    "place",
                    BTreeMap::from([
                        ("object".into(), object.to_string()),
                        ("target".into(), target.to_string()),
                    ]),
                ),
            ],
            after: BTreeMap::new(),
        };
        agent
            .teach_skill_from_traces(
                "place_object",
                vec![demo("cup", "table"), demo("apple", "desk")],
                BTreeMap::from([
                    ("placed".into(), "$object".into()),
                    ("at".into(), "$target".into()),
                ]),
            )
            .unwrap();
        let bindings = BTreeMap::from([
            ("object".into(), "bottle".into()),
            ("target".into(), "shelf".into()),
        ]);
        let prepared = agent
            .prepare_skill(
                "place_object",
                &bindings,
                &BTreeMap::from([("hand".into(), "empty".into())]),
            )
            .unwrap();
        assert_eq!(prepared.actions.len(), 2);

        let err = agent
            .prepare_skill(
                "place_object",
                &bindings,
                &BTreeMap::from([("hand".into(), "full".into())]),
            )
            .unwrap_err();
        assert!(err.to_string().contains("precondition"));
    }
}
