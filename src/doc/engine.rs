// The MuPDF worker: one thread owns the context and every open document (a MuPDF context belongs to one thread), and runs the
// jobs it is given. Two queues: `Urgent` (what the window waits for: opening, the pages on screen, an edit) before `Later`
// (thumbnails, search, text of other pages). Rendering never runs on the interface thread.
use std::collections::VecDeque;
use std::sync::mpsc;
use std::sync::{Condvar, Mutex, OnceLock};

use super::mupdf::Mu;

type Job = Box<dyn FnOnce(&mut Mu) + Send>;

#[derive(Clone, Copy, PartialEq)]
pub enum Priority {
    Urgent,
    Later,
}

struct Queues {
    urgent: VecDeque<Job>,
    later: VecDeque<Job>,
}

struct Engine {
    queues: Mutex<Queues>,
    ready: Condvar,
}

fn engine() -> &'static Engine {
    static E: OnceLock<Engine> = OnceLock::new();
    E.get_or_init(|| {
        std::thread::Builder::new().name("mupdf".into()).spawn(work).expect("cannot start the MuPDF worker");
        Engine { queues: Mutex::new(Queues { urgent: VecDeque::new(), later: VecDeque::new() }), ready: Condvar::new() }
    })
}

fn work() {
    let mut mu = match Mu::new() {
        Ok(m) => m,
        Err(e) => {
            log::error!("MuPDF: {e}");
            return;
        }
    };
    log::info!("MuPDF {} ready", super::mupdf::version());
    loop {
        let job = {
            let e = engine();
            let mut q = e.queues.lock().unwrap_or_else(|p| p.into_inner());
            loop {
                if let Some(j) = q.urgent.pop_front().or_else(|| q.later.pop_front()) {
                    break j;
                }
                q = e.ready.wait(q).unwrap_or_else(|p| p.into_inner());
            }
        };
        job(&mut mu);
    }
}

/// Runs `job` on the worker, without waiting
pub fn spawn(priority: Priority, job: impl FnOnce(&mut Mu) + Send + 'static) {
    let e = engine();
    let mut q = e.queues.lock().unwrap_or_else(|p| p.into_inner());
    match priority {
        Priority::Urgent => q.urgent.push_back(Box::new(job)),
        Priority::Later => q.later.push_back(Box::new(job)),
    }
    e.ready.notify_one();
}

/// Runs `job` on the worker before anything else queued and waits for its result (opening, an edit: short calls)
pub fn call<R: Send + 'static>(job: impl FnOnce(&mut Mu) -> R + Send + 'static) -> R {
    let (tx, rx) = mpsc::channel();
    {
        let e = engine();
        let mut q = e.queues.lock().unwrap_or_else(|p| p.into_inner());
        q.urgent.push_front(Box::new(move |mu: &mut Mu| {
            let _ = tx.send(job(mu));
        }));
        e.ready.notify_one();
    }
    rx.recv().expect("the MuPDF worker stopped")
}

/// Drops the queued `Later` jobs (a new search replaces the old one)
pub fn clear_later() {
    let e = engine();
    e.queues.lock().unwrap_or_else(|p| p.into_inner()).later.clear();
}
