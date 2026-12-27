//! The MCP server: the lessons tools over standard input and output, one JSON message per line.
//! Only messages go to standard output; remarks for people go to standard error.
mod add;
pub mod calls;
mod deprecate;
pub mod errors;
mod guards;
mod instructions;
mod old_fields;
mod protocol;
mod query;
mod schema;
mod show;
pub mod suggest;
mod tools;
mod wire;

use crate::js::{Json, to_json};
use crate::sys::{console, patient::Patient};
use calls::{Calls, work};
use protocol::Asked;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::process::exit;
use std::thread;
use tools::Setup;

/// As much as a main thread has.
const STACK: usize = 8 * 1024 * 1024;

/// Serve the project of `folder` until the client closes the input or the output; returns the exit code.
pub fn serve(folder: String) -> i32 {
    let instructions = instructions::instructions(&folder);
    let setup = Setup { folder, session: query::session_of_this_process() };
    let (mut calls, waiting) = Calls::new();
    let worker = thread::Builder::new().stack_size(STACK);
    let worker = worker.spawn(move || {
        if !work(waiting, |params| tools::call(&setup, params), send) {
            // The other thread may wait for more input for ever.
            exit(i32::from(console::output_lost()));
        }
    });
    let worker = match worker {
        Ok(worker) => worker,
        Err(e) => {
            console::error(&e.to_string());
            return 1;
        }
    };
    let complete = wire::read_lines(Patient(std::io::stdin().lock()), |lines| {
        // A line that breaks the program must not end the session of the client.
        let receive = |line: &&str| catch_unwind(AssertUnwindSafe(|| receive(line, &instructions, &mut calls))).unwrap_or(true);
        lines.iter().all(receive) && calls.start(send)
    });
    if !complete {
        calls.cancel_all();
    }
    drop(calls);
    let _ = worker.join();
    0
}

/// Take in a line. False when nobody reads the answers any more.
fn receive(line: &str, instructions: &str, calls: &mut Calls) -> bool {
    match protocol::read(line, instructions) {
        Asked::Nothing => {}
        Asked::Refuse(message) => return send(&message),
        Asked::Answer { id, message } => calls.answer(id, message),
        Asked::Call { id, params } => calls.add(id, params),
        Asked::Cancel(id) => calls.cancel(id),
    }
    true
}

/// False when nobody reads the answers any more.
fn send(message: &Json) -> bool {
    console::write_out(&format!("{}\n", to_json(message)))
}
