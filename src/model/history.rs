//! A history bounded by time and by size.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// Timestamped values from the last `window`, never more than `cap`. The window is time-based so a slow read still
/// gives a true graph; the cap bounds the memory whatever the sampling rate.
pub struct History<T> {
    window: Duration,
    cap: usize,
    items: VecDeque<(Instant, T)>,
}

impl<T> History<T> {
    pub fn new(window: Duration, cap: usize) -> Self {
        History {
            window,
            cap,
            items: VecDeque::new(),
        }
    }

    pub fn push(&mut self, at: Instant, value: T) {
        self.items.push_back((at, value));
        while self
            .items
            .front()
            .is_some_and(|(t, _)| at.saturating_duration_since(*t) > self.window)
        {
            self.items.pop_front();
        }
        while self.items.len() > self.cap {
            self.items.pop_front();
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = (Instant, &T)> {
        self.items.iter().map(|(t, v)| (*t, v))
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.items.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    fn secs(base: Instant, s: u64) -> Instant {
        base + Duration::from_secs(s)
    }

    #[test]
    fn history_drops_entries_older_than_window() {
        let base = Instant::now();
        let mut h = History::new(Duration::from_secs(60), 1000);
        h.push(secs(base, 0), 1);
        h.push(secs(base, 30), 2);
        h.push(secs(base, 61), 3);
        let kept: Vec<i32> = h.iter().map(|(_, v)| *v).collect();
        assert_eq!(kept, vec![2, 3]);
    }

    #[test]
    fn history_never_exceeds_cap() {
        let base = Instant::now();
        let mut h = History::new(Duration::from_secs(60), 5);
        for i in 0..1000 {
            h.push(base + Duration::from_millis(i), i);
        }
        assert!(h.len() <= 5);
        assert_eq!(h.iter().last().map(|(_, v)| *v), Some(999));
    }
}
