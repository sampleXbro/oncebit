//! Whether shown lessons were followed by the failure they are about. A lesson that held may simply
//! never have been put to the test, so this is an upper limit and never called a proof.
use crate::js::Json;
use crate::lessons::graph::Graph;
use crate::lessons::logs::effectiveness::{effectiveness, effectiveness_score, is_ineffective};
use crate::lessons::types::{Outcome, OutcomeEvent};
use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq)]
pub struct EffectivenessStats {
    pub deliveries: usize,
    pub lessons_delivered: usize,
    pub failures_observed: usize,
    pub misses: usize,
    /// How many different actions caused the misses; one noisy action can cause them all.
    pub failing_actions: usize,
    /// Share of deliveries without a miss.
    pub held_rate: f64,
    /// Active lessons that were shown often enough and missed every time.
    pub ineffective_lessons: usize,
}

pub fn summarize_effectiveness(events: &[OutcomeEvent], graph: &Graph) -> EffectivenessStats {
    let outcomes = effectiveness(events, graph);
    let deliveries = outcomes.values().map(|outcome| outcome.delivered).sum();
    let misses = outcomes.values().map(|outcome| outcome.missed).sum();
    let actions: HashSet<&String> = outcomes.values().flat_map(|outcome| &outcome.failing_actions).collect();
    EffectivenessStats {
        deliveries,
        lessons_delivered: outcomes.len(),
        failures_observed: events.iter().filter(|event| matches!(event.what, Outcome::Failure { .. })).count(),
        misses,
        failing_actions: actions.len(),
        held_rate: effectiveness_score(deliveries, misses),
        ineffective_lessons: outcomes.iter().filter(|(id, o)| is_ineffective(o, graph.lessons.get(id))).count(),
    }
}

impl EffectivenessStats {
    pub fn to_json(&self) -> Json {
        Json::object([
            ("deliveries", Some(Json::from(self.deliveries))),
            ("lessonsDelivered", Some(Json::from(self.lessons_delivered))),
            ("failuresObserved", Some(Json::from(self.failures_observed))),
            ("misses", Some(Json::from(self.misses))),
            ("failingActions", Some(Json::from(self.failing_actions))),
            ("heldRate", Some(Json::Num(self.held_rate))),
            ("ineffectiveLessons", Some(Json::from(self.ineffective_lessons))),
        ])
    }
}
