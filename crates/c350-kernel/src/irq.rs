use c350_drivers::keypad::KeyEvent;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KernelEvent {
    None,
    Key(KeyEvent),
    Tick(u32),
    IncomingCall,
    IncomingSms,
    UsbRx(u8),
    AlarmFired,
    LowBattery,
}

/// Fixed-capacity ring buffer for IRQ & kernel events.
pub struct EventQueue<const N: usize> {
    buf: [KernelEvent; N],
    head: usize,
    tail: usize,
    count: usize,
    dropped: u32,
}

impl<const N: usize> EventQueue<N> {
    pub const fn new() -> Self {
        Self {
            buf: [KernelEvent::None; N],
            head: 0,
            tail: 0,
            count: 0,
            dropped: 0,
        }
    }

    pub fn push(&mut self, ev: KernelEvent) -> bool {
        if N == 0 || self.count >= N {
            self.dropped = self.dropped.saturating_add(1);
            return false;
        }
        self.buf[self.tail] = ev;
        self.tail = (self.tail + 1) % N;
        self.count += 1;
        true
    }

    pub fn pop(&mut self) -> Option<KernelEvent> {
        if self.count == 0 {
            return None;
        }
        let ev = self.buf[self.head];
        self.buf[self.head] = KernelEvent::None;
        self.head = (self.head + 1) % N;
        self.count -= 1;
        Some(ev)
    }

    pub fn len(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    pub fn dropped_count(&self) -> u32 {
        self.dropped
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_queue_fifo_and_overflow() {
        let mut q = EventQueue::<4>::new();
        assert!(q.push(KernelEvent::Tick(1)));
        assert!(q.push(KernelEvent::Tick(2)));
        assert!(q.push(KernelEvent::Tick(3)));
        assert!(q.push(KernelEvent::Tick(4)));
        assert!(!q.push(KernelEvent::Tick(5)));
        assert_eq!(q.dropped_count(), 1);
        assert_eq!(q.pop(), Some(KernelEvent::Tick(1)));
        assert_eq!(q.len(), 3);
    }
}
