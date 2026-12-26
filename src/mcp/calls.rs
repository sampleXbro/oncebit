//! The queue of tool calls. A client may send several calls at once, and each write tool reads the graph,
//! changes it and writes it back, so they run one at a time in the order they came.
use super::{protocol::answer, tools::failed};
use crate::js::{Json, to_json};
use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Weak};

pub struct Call {
    id: Json,
    params: Json,
    cancelled: Arc<AtomicBool>,
}

/// The end of the queue where the requests come in.
pub struct Calls {
    queue: Sender<Call>,
    /// They wait for the end of the lines they came with, because one of these may cancel them.
    new: Vec<Call>,
    /// The answers to requests that need no tool wait, too.
    answers: Vec<(Json, Arc<AtomicBool>)>,
    /// The ids that these lines cancel, also of requests that come after the cancel.
    unwanted: Vec<Json>,
    /// The cancel mark of each request that is not finished, by its id.
    open: HashMap<String, Weak<AtomicBool>>,
}

impl Calls {
    pub fn new() -> (Self, Receiver<Call>) {
        let (queue, waiting) = channel();
        (Self { queue, new: Vec::new(), answers: Vec::new(), unwanted: Vec::new(), open: HashMap::new() }, waiting)
    }

    pub fn add(&mut self, id: Json, params: Json) {
        let cancelled = self.mark(&id);
        self.new.push(Call { id, params, cancelled });
    }

    /// A request with an answer that needs no tool.
    pub fn answer(&mut self, id: Json, message: Json) {
        let cancelled = self.mark(&id);
        self.answers.push((message, cancelled));
    }

    fn mark(&mut self, id: &Json) -> Arc<AtomicBool> {
        let mark = Arc::new(AtomicBool::new(false));
        self.open.insert(to_json(id), Arc::downgrade(&mark));
        mark
    }

    pub fn cancel(&mut self, id: Json) {
        // The MCP library takes `0` and an empty text for a missing id.
        if id != Json::Num(0.0) && id != Json::from("") {
            self.unwanted.push(id);
        }
    }

    /// Begin the new requests, and forget the finished ones. False when `send` found nobody who listens.
    pub fn start(&mut self, send: impl Fn(&Json) -> bool) -> bool {
        for id in self.unwanted.drain(..) {
            self.open.get(&to_json(&id)).into_iter().for_each(cancel);
        }
        self.open.retain(|_, mark| mark.strong_count() > 0);
        self.answers.drain(..).all(|(message, cancelled)| cancelled.load(Ordering::SeqCst) || send(&message))
            // The other end of the queue is gone when the calls found nobody who listens.
            && self.new.drain(..).all(|call| self.queue.send(call).is_ok())
    }

    pub fn cancel_all(&self) {
        self.open.values().for_each(cancel);
    }
}

fn cancel(mark: &Weak<AtomicBool>) {
    if let Some(mark) = mark.upgrade() {
        mark.store(true, Ordering::SeqCst);
    }
}

/// Do the calls one by one until no more can come. A cancelled call runs too, because the client cannot
/// know how far it came, but its answer is not sent. A call that breaks the program is only a failed call.
/// False when `send` found nobody who listens; the calls that are left do not run then.
pub fn work(waiting: Receiver<Call>, run: impl Fn(&Json) -> Json, send: impl Fn(&Json) -> bool) -> bool {
    waiting.into_iter().all(|call| {
        let result = catch_unwind(AssertUnwindSafe(|| run(&call.params))).unwrap_or_else(|_| failed("IO_ERROR", "unknown error"));
        call.cancelled.load(Ordering::SeqCst) || send(&answer(call.id, result))
    })
}
