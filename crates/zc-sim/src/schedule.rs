//! Deterministic bounded scheduled block-update queue skeleton for future behavior stages.

use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;
use std::fmt;
use zc_world::BlockPos;

/// Default maximum number of pending scheduled updates in [`ScheduledQueue`].
pub const MAX_SCHEDULED_UPDATES: usize = 65_536;

/// Error returned when scheduling a block update fails.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ScheduleError {
    /// The queue has reached its configured capacity limit.
    QueueFull {
        /// Maximum entries permitted by this queue.
        capacity: usize,
    },
}

impl fmt::Display for ScheduleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueueFull { capacity } => {
                write!(f, "scheduled update queue is full (capacity {capacity})")
            }
        }
    }
}

impl std::error::Error for ScheduleError {}

/// A single pending block update scheduled for a future tick.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ScheduledUpdate {
    /// World block position to update.
    pub pos: BlockPos,
    /// Simulation tick at which this update becomes due.
    pub due_tick: u64,
    /// Priority tie-breaker (lower values execute earlier).
    pub priority: i8,
    /// Monotonic insertion sequence number (lower values execute earlier).
    pub sequence: u64,
}

impl Ord for ScheduledUpdate {
    fn cmp(&self, other: &Self) -> Ordering {
        self.due_tick
            .cmp(&other.due_tick)
            .then_with(|| self.priority.cmp(&other.priority))
            .then_with(|| self.sequence.cmp(&other.sequence))
            .then_with(|| self.pos.cmp(&other.pos))
    }
}

impl PartialOrd for ScheduledUpdate {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Bounded min-heap queue draining entries in deterministic `(due_tick, priority, sequence)` order.
///
/// No automatic deduplication is performed in this skeleton so future behavior
/// systems (fluids, redstone, falling blocks) can schedule independent updates at
/// the same coordinate without silent drops. Memory is strictly bounded by
/// `capacity_limit` (default [`MAX_SCHEDULED_UPDATES`]).
#[derive(Clone, Debug)]
pub struct ScheduledQueue {
    heap: BinaryHeap<Reverse<ScheduledUpdate>>,
    next_sequence: u64,
    capacity_limit: usize,
}

impl ScheduledQueue {
    /// Creates an empty queue with capacity limit [`MAX_SCHEDULED_UPDATES`].
    #[must_use]
    pub fn new() -> Self {
        Self::with_capacity_limit(MAX_SCHEDULED_UPDATES)
    }

    /// Creates an empty queue with an explicit capacity limit.
    #[must_use]
    pub fn with_capacity_limit(capacity_limit: usize) -> Self {
        Self {
            heap: BinaryHeap::new(),
            next_sequence: 0,
            capacity_limit,
        }
    }

    /// Schedules an update at `pos` due at `current_tick.saturating_add(delay)`.
    ///
    /// # Errors
    /// Returns [`ScheduleError::QueueFull`] if `self.len() >= self.capacity_limit()`.
    pub fn schedule(
        &mut self,
        pos: BlockPos,
        current_tick: u64,
        delay: u64,
        priority: i8,
    ) -> Result<ScheduledUpdate, ScheduleError> {
        if self.heap.len() >= self.capacity_limit {
            return Err(ScheduleError::QueueFull {
                capacity: self.capacity_limit,
            });
        }
        let sequence = self.next_sequence;
        self.next_sequence = self.next_sequence.wrapping_add(1);
        let entry = ScheduledUpdate {
            pos,
            due_tick: current_tick.saturating_add(delay),
            priority,
            sequence,
        };
        self.heap.push(Reverse(entry));
        Ok(entry)
    }

    /// Drains all entries with `due_tick <= current_tick` into `out` in strict
    /// ascending `(due_tick, priority, sequence)` order.
    pub fn take_due(&mut self, current_tick: u64, out: &mut Vec<ScheduledUpdate>) {
        out.clear();
        while let Some(&Reverse(top)) = self.heap.peek() {
            if top.due_tick > current_tick {
                break;
            }
            if let Some(Reverse(entry)) = self.heap.pop() {
                out.push(entry);
            }
        }
    }

    /// Returns the earliest pending update without removing it.
    #[must_use]
    pub fn peek(&self) -> Option<ScheduledUpdate> {
        self.heap.peek().map(|r| r.0)
    }

    /// Returns the number of currently queued updates.
    #[must_use]
    pub fn len(&self) -> usize {
        self.heap.len()
    }

    /// Returns `true` if no updates are queued.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.heap.is_empty()
    }

    /// Returns the maximum number of queued updates allowed.
    #[must_use]
    pub const fn capacity_limit(&self) -> usize {
        self.capacity_limit
    }

    /// Clears all pending entries (preserving `next_sequence`).
    pub fn clear(&mut self) {
        self.heap.clear();
    }
}

impl Default for ScheduledQueue {
    fn default() -> Self {
        Self::new()
    }
}
