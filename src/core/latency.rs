// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::VecDeque;
use std::time::Duration;

/// How many of the latest measurements are kept.
const CAPACITY: usize = 100;

/// Time from receiving the shortcut to drawing the panel, for the latest presses.
#[derive(Debug, Default)]
pub struct LatencyStats {
    samples: VecDeque<Duration>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LatencySummary {
    pub median: Duration,
    pub p95: Duration,
    pub count: usize,
}

impl LatencyStats {
    pub fn record(&mut self, latency: Duration) {
        if self.samples.len() == CAPACITY {
            self.samples.pop_front();
        }
        self.samples.push_back(latency);
    }

    /// `None` until the panel has been shown once.
    pub fn summary(&self) -> Option<LatencySummary> {
        let mut sorted: Vec<Duration> = self.samples.iter().copied().collect();
        sorted.sort_unstable();
        Some(LatencySummary { median: percentile(&sorted, 50)?, p95: percentile(&sorted, 95)?, count: sorted.len() })
    }
}

/// Nearest-rank percentile of a sorted list.
fn percentile(sorted: &[Duration], percent: usize) -> Option<Duration> {
    let rank = (sorted.len() * percent).div_ceil(100).max(1);
    sorted.get(rank - 1).copied()
}

/// Milliseconds with one decimal, e.g. `0.8 ms`.
pub fn format_ms(duration: Duration) -> String {
    format!("{:.1} ms", duration.as_secs_f64() * 1000.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(value: u64) -> Duration {
        Duration::from_millis(value)
    }

    #[test]
    fn empty_stats_have_no_summary() {
        assert_eq!(LatencyStats::default().summary(), None);
    }

    #[test]
    fn median_and_p95_use_nearest_rank() {
        let mut stats = LatencyStats::default();
        for value in (1..=20).rev() {
            stats.record(ms(value));
        }
        let summary = stats.summary().unwrap();
        assert_eq!(summary.median, ms(10));
        assert_eq!(summary.p95, ms(19));
        assert_eq!(summary.count, 20);
    }

    #[test]
    fn only_the_latest_measurements_are_kept() {
        let mut stats = LatencyStats::default();
        for _ in 0..CAPACITY {
            stats.record(ms(50));
        }
        for _ in 0..CAPACITY {
            stats.record(ms(1));
        }
        assert_eq!(stats.summary().unwrap().p95, ms(1), "the slow early presses were dropped");
    }

    #[test]
    fn milliseconds_have_one_decimal() {
        assert_eq!(format_ms(Duration::from_micros(830)), "0.8 ms");
    }
}
