//! Carries the backend's events and linking's progress from the Tokio
//! runtime to the window's thread. A task per stream receives on the
//! runtime, hands what came in batches to a channel and wakes the window,
//! whose `poll` takes them ([`Pump::next`]). No timer polls: an idle window
//! does nothing until something arrives.

use std::sync::mpsc::{Receiver, Sender, channel};

use rune::Waker;
use tokio::sync::mpsc::UnboundedReceiver;
use yapfast_core::{
    chat::Event,
    discord_link::Progress,
    runtime::{BackgroundRuntime, BackgroundTask},
};

/// The most events one batch carries, so a burst at sign-in still lets the
/// window draw between batches.
const BATCH: usize = 256;

pub enum Inbound {
    Events(Vec<Event>),
    /// The backend's events ended: it stopped.
    Stopped,
    Link(Progress),
}

pub struct Pump {
    waker: Option<Waker>,
    sender: Sender<(u64, Inbound)>,
    receiver: Receiver<(u64, Inbound)>,
    /// Counts the backends followed; what an earlier one sent is dropped.
    generation: u64,
    link_generation: u64,
    /// The tasks receiving, which stop when dropped.
    backend: Option<BackgroundTask<()>>,
    linking: Option<BackgroundTask<()>>,
}

impl Default for Pump {
    fn default() -> Self {
        let (sender, receiver) = channel();
        Self {
            waker: None,
            sender,
            receiver,
            generation: 0,
            link_generation: 0,
            backend: None,
            linking: None,
        }
    }
}

impl Pump {
    /// The window's waker, which Rune gives once it runs.
    pub fn set_waker(&mut self, waker: Waker) {
        self.waker = Some(waker);
    }

    pub fn ready(&self) -> bool {
        self.waker.is_some()
    }

    /// Follows a new backend's events in place of the last one's.
    pub fn follow_events(
        &mut self,
        runtime: &BackgroundRuntime,
        mut events: UnboundedReceiver<Event>,
    ) {
        let Some(waker) = self.waker.clone() else {
            return;
        };
        self.generation += 1;
        let generation = self.generation;
        let sender = self.sender.clone();
        self.backend = Some(runtime.spawn(async move {
            while let Some(first) = events.recv().await {
                let mut batch = vec![first];
                while batch.len() < BATCH {
                    match events.try_recv() {
                        Ok(event) => batch.push(event),
                        Err(_) => break,
                    }
                }
                if sender.send((generation, Inbound::Events(batch))).is_err() {
                    return;
                }
                waker();
            }
            if sender.send((generation, Inbound::Stopped)).is_ok() {
                waker();
            }
        }));
    }

    /// Follows linking's progress in place of an earlier linking's.
    pub fn follow_linking(
        &mut self,
        runtime: &BackgroundRuntime,
        mut progress: UnboundedReceiver<Progress>,
    ) {
        let Some(waker) = self.waker.clone() else {
            return;
        };
        self.link_generation += 1;
        let generation = self.link_generation;
        let sender = self.sender.clone();
        self.linking = Some(runtime.spawn(async move {
            while let Some(step) = progress.recv().await {
                if sender.send((generation, Inbound::Link(step))).is_err() {
                    return;
                }
                waker();
            }
        }));
    }

    /// Linking stopped: its task goes.
    pub fn stop_linking(&mut self) {
        if self.linking.take().is_some() {
            self.link_generation += 1;
        }
    }

    /// Check the source again after each delivery. A sign-in update can
    /// start a replacement stream while older updates are still queued.
    pub fn next(&self) -> Option<Inbound> {
        self.receiver.try_iter().find_map(|(source, inbound)| {
            let current = match inbound {
                Inbound::Link(_) => self.link_generation,
                Inbound::Events(_) | Inbound::Stopped => self.generation,
            };
            (source == current).then_some(inbound)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replacing_sign_in_discards_queued_progress_but_keeps_backend_events() {
        let mut pump = Pump::default();
        pump.sender
            .send((0, Inbound::Link(Progress::Expired)))
            .unwrap();
        pump.sender.send((0, Inbound::Stopped)).unwrap();
        pump.link_generation += 1;
        assert!(matches!(pump.next(), Some(Inbound::Stopped)));
        assert!(pump.next().is_none());
    }
}
