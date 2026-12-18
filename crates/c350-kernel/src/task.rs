pub const MAX_TASKS: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    Background = 0,
    Normal = 1,
    Critical = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskState {
    Empty,
    Ready,
    Sleeping,
    Blocked,
}

#[derive(Debug, Clone, Copy)]
pub struct TaskControlBlock {
    pub id: u8,
    pub name: &'static str,
    pub priority: Priority,
    pub state: TaskState,
    pub wake_at_ms: u64,
    pub run_count: u32,
}

impl TaskControlBlock {
    pub const fn empty() -> Self {
        Self {
            id: 0,
            name: "",
            priority: Priority::Background,
            state: TaskState::Empty,
            wake_at_ms: 0,
            run_count: 0,
        }
    }
}

/// Fixed-slot cooperative RTOS task scheduler (zero heap allocation).
pub struct Scheduler {
    tasks: [TaskControlBlock; MAX_TASKS],
    now_ms: u64,
}

impl Scheduler {
    pub const fn new() -> Self {
        Self {
            tasks: [TaskControlBlock::empty(); MAX_TASKS],
            now_ms: 0,
        }
    }

    pub fn spawn(&mut self, name: &'static str, priority: Priority) -> Option<u8> {
        for (idx, slot) in self.tasks.iter_mut().enumerate() {
            if slot.state == TaskState::Empty {
                let id = idx as u8;
                *slot = TaskControlBlock {
                    id,
                    name,
                    priority,
                    state: TaskState::Ready,
                    wake_at_ms: 0,
                    run_count: 0,
                };
                return Some(id);
            }
        }
        None
    }

    pub fn sleep_ms(&mut self, id: u8, delay_ms: u64) {
        if let Some(t) = self.tasks.get_mut(id as usize) {
            if t.state != TaskState::Empty {
                t.state = TaskState::Sleeping;
                t.wake_at_ms = self.now_ms.saturating_add(delay_ms);
            }
        }
    }

    pub fn block(&mut self, id: u8) {
        if let Some(t) = self.tasks.get_mut(id as usize) {
            if t.state != TaskState::Empty {
                t.state = TaskState::Blocked;
            }
        }
    }

    pub fn wake(&mut self, id: u8) {
        if let Some(t) = self.tasks.get_mut(id as usize) {
            if t.state == TaskState::Sleeping || t.state == TaskState::Blocked {
                t.state = TaskState::Ready;
            }
        }
    }

    pub fn tick(&mut self, dt_ms: u64) {
        self.now_ms = self.now_ms.saturating_add(dt_ms);
        for t in &mut self.tasks {
            if t.state == TaskState::Sleeping && self.now_ms >= t.wake_at_ms {
                t.state = TaskState::Ready;
            }
        }
    }

    /// Select the highest-priority Ready task.
    pub fn next_runnable(&mut self) -> Option<u8> {
        let mut best: Option<usize> = None;
        for (idx, t) in self.tasks.iter().enumerate() {
            if t.state == TaskState::Ready {
                match best {
                    None => best = Some(idx),
                    Some(b_idx) => {
                        if t.priority > self.tasks[b_idx].priority {
                            best = Some(idx);
                        }
                    }
                }
            }
        }
        if let Some(idx) = best {
            self.tasks[idx].run_count = self.tasks[idx].run_count.saturating_add(1);
            Some(self.tasks[idx].id)
        } else {
            None
        }
    }

    pub fn active_count(&self) -> usize {
        self.tasks
            .iter()
            .filter(|t| t.state != TaskState::Empty)
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scheduler_priority_and_sleep() {
        let mut sched = Scheduler::new();
        let bg = sched.spawn("idle", Priority::Background).unwrap();
        let crit = sched.spawn("modem_irq", Priority::Critical).unwrap();
        assert_eq!(sched.next_runnable(), Some(crit));
        sched.sleep_ms(crit, 50);
        assert_eq!(sched.next_runnable(), Some(bg));
        sched.tick(50);
        assert_eq!(sched.next_runnable(), Some(crit));
    }
}
