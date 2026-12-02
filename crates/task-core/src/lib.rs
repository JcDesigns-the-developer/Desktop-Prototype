#![no_std]
#![forbid(unsafe_code)]
//! Scheduler state machine and fixed-capacity run-queue primitives.
//! Architecture context switching remains in the kernel's architecture layer.
//! This queue keeps the little tasks in line; actual CPU switching is handled elsewhere, okay? ♡

pub const MAX_TASKS: usize = 256;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TaskId(pub u64);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TaskState {
    Created,
    Ready,
    Running,
    Blocked,
    Sleeping { wake_at: u64 },
    Exited { code: i32 },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TransitionError {
    InvalidTransition,
    QueueFull,
    UnknownTask,
    DuplicateTask,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Task {
    pub id: TaskId,
    pub state: TaskState,
    pub priority: u8,
    pub cpu_time_ns: u64,
}

impl Task {
    pub const fn new(id: TaskId, priority: u8) -> Self {
        Self { id, state: TaskState::Created, priority, cpu_time_ns: 0 }
    }

    pub fn transition(&mut self, next: TaskState) -> Result<(), TransitionError> {
        let allowed = matches!(
            (self.state, next),
            (TaskState::Created, TaskState::Ready)
                | (TaskState::Ready, TaskState::Running)
                | (TaskState::Running, TaskState::Ready)
                | (TaskState::Running, TaskState::Blocked)
                | (TaskState::Running, TaskState::Sleeping { .. })
                | (TaskState::Running, TaskState::Exited { .. })
                | (TaskState::Blocked, TaskState::Ready)
                | (TaskState::Sleeping { .. }, TaskState::Ready)
        );
        if !allowed { return Err(TransitionError::InvalidTransition); }
        self.state = next;
        Ok(())
    }

    pub fn account_runtime(&mut self, elapsed_ns: u64) {
        self.cpu_time_ns = self.cpu_time_ns.saturating_add(elapsed_ns);
    }
}

pub struct RunQueue {
    ids: [TaskId; MAX_TASKS],
    head: usize,
    len: usize,
}

impl RunQueue {
    pub const fn new() -> Self {
        Self { ids: [TaskId(0); MAX_TASKS], head: 0, len: 0 }
    }

    pub fn push(&mut self, id: TaskId) -> Result<(), TransitionError> {
        if self.len == MAX_TASKS { return Err(TransitionError::QueueFull); }
        if self.iter().any(|queued| queued == id) { return Err(TransitionError::DuplicateTask); }
        let tail = (self.head + self.len) % MAX_TASKS;
        self.ids[tail] = id;
        self.len += 1;
        Ok(())
    }

    pub fn pop(&mut self) -> Option<TaskId> {
        if self.len == 0 { return None; }
        let id = self.ids[self.head];
        self.head = (self.head + 1) % MAX_TASKS;
        self.len -= 1;
        Some(id)
    }

    pub fn len(&self) -> usize { self.len }
    pub fn is_empty(&self) -> bool { self.len == 0 }

    pub fn iter(&self) -> impl Iterator<Item = TaskId> + '_ {
        (0..self.len).map(|offset| self.ids[(self.head + offset) % MAX_TASKS])
    }
}

impl Default for RunQueue {
    fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_state_machine_rejects_invalid_edges() {
        let mut task = Task::new(TaskId(1), 10);
        assert_eq!(task.transition(TaskState::Running), Err(TransitionError::InvalidTransition));
        task.transition(TaskState::Ready).unwrap();
        task.transition(TaskState::Running).unwrap();
        task.transition(TaskState::Blocked).unwrap();
        task.transition(TaskState::Ready).unwrap();
    }

    #[test]
    fn queue_is_fifo_and_wraps() {
        let mut queue = RunQueue::new();
        queue.push(TaskId(1)).unwrap();
        queue.push(TaskId(2)).unwrap();
        assert_eq!(queue.pop(), Some(TaskId(1)));
        queue.push(TaskId(3)).unwrap();
        assert_eq!(queue.pop(), Some(TaskId(2)));
        assert_eq!(queue.pop(), Some(TaskId(3)));
        assert!(queue.is_empty());
    }

    #[test]
    fn queue_rejects_duplicates() {
        let mut queue = RunQueue::new();
        queue.push(TaskId(9)).unwrap();
        assert_eq!(queue.push(TaskId(9)), Err(TransitionError::DuplicateTask));
    }
}
