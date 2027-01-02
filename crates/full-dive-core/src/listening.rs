//! Low-cost pause detection for 100 ms normalized-RMS PCM frames.
//! This is an endpoint heuristic, not speech recognition or a confidence score.
//! No audio retention, OS access, network, or dependencies.
const INITIAL_NOISE: f64 = 0.0003;
const MIN_NOISE: f64 = 0.00005;
const ONSET_FLOOR: f64 = 0.00075;
const HOLD_FLOOR: f64 = 0.00045;
const ONSET_FRAMES: u32 = 3;
const SHORT_PAUSE: u32 = 14; // 1.4 seconds
const LONG_PAUSE: u32 = 18; // 1.8 seconds
const LONG_SPEECH_FRAMES: u32 = 30;

#[derive(Debug)]
pub struct EndpointDetector {
    noise: f64,
    onset: u32,
    active_frames: u32,
    quiet_frames: u32,
    started: bool,
    ended: bool,
}

impl Default for EndpointDetector {
    fn default() -> Self {
        Self {
            noise: INITIAL_NOISE,
            onset: 0,
            active_frames: 0,
            quiet_frames: 0,
            started: false,
            ended: false,
        }
    }
}

impl EndpointDetector {
    /// True after a plausible onset; not a calibrated speech confidence.
    pub fn has_activity(&self) -> bool { self.started }

    /// Observe one complete 100 ms frame's RMS (0..=1) before amplification.
    /// True means enough consecutive quiet has followed a plausible onset.
    /// Callers still enforce a hard duration cap and handle manual Finish.
    /// An absent onset never ends a capture early, preserving quiet-mic fallback.
    pub fn observe(&mut self, rms: f64) -> bool {
        if self.ended {
            return true;
        }
        if !rms.is_finite() || !(0.0..=1.0).contains(&rms) {
            self.onset = 0;
            self.quiet_frames = 0;
            return false;
        }
        if !self.started {
            let threshold = (self.noise * 3.0).max(ONSET_FLOOR);
            if rms >= threshold {
                self.onset += 1;
                if self.onset >= ONSET_FRAMES {
                    self.started = true;
                    self.active_frames = self.onset;
                }
            } else {
                self.onset = 0;
                // Adapt only on frames below the onset threshold; never learn
                // already detected speech as background noise.
                self.noise = (self.noise * 0.85 + rms * 0.15).max(MIN_NOISE);
            }
            return false;
        }
        let threshold = (self.noise * 1.7).max(HOLD_FLOOR);
        if rms >= threshold {
            self.active_frames = self.active_frames.saturating_add(1);
            self.quiet_frames = 0;
        } else {
            self.quiet_frames = self.quiet_frames.saturating_add(1);
        }
        let pause = if self.active_frames >= LONG_SPEECH_FRAMES {
            LONG_PAUSE
        } else {
            SHORT_PAUSE
        };
        self.ended = self.quiet_frames >= pause;
        self.ended
    }
}

/// Separate the time allowed to begin speaking from the time allowed to
/// finish an utterance. Both are bounded by the configured window length.
/// Only adaptive capture extends the deadline, once, on plausible onset.
#[derive(Debug)]
pub struct CaptureBudget {
    window_ms: u64,
    onset_ms: Option<u64>,
}

impl CaptureBudget {
    pub fn new(window_seconds: u64) -> Self {
        Self { window_ms: window_seconds.clamp(2, 20) * 1000, onset_ms: None }
    }

    pub fn mark_onset(&mut self, elapsed_ms: u64) {
        if self.onset_ms.is_none() && elapsed_ms <= self.window_ms {
            self.onset_ms = Some(elapsed_ms);
        }
    }

    pub fn deadline_ms(&self) -> u64 {
        self.window_ms + self.onset_ms.unwrap_or(0)
    }

    pub fn onset_ms(&self) -> Option<u64> { self.onset_ms }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn frames(detector: &mut EndpointDetector, rms: f64, count: u32) -> bool {
        (0..count).any(|_| detector.observe(rms))
    }

    #[test]
    fn late_onset_gets_a_full_bounded_utterance_window() {
        let mut budget = CaptureBudget::new(7);
        assert_eq!(budget.deadline_ms(), 7000);
        budget.mark_onset(6200);
        assert_eq!(budget.deadline_ms(), 13200);
        budget.mark_onset(9000);
        assert_eq!(budget.deadline_ms(), 13200);
        assert_eq!(budget.onset_ms(), Some(6200));
    }

    #[test]
    fn no_onset_or_expired_onset_retains_idle_cap() {
        let mut budget = CaptureBudget::new(7);
        budget.mark_onset(7001);
        assert_eq!(budget.deadline_ms(), 7000);
        assert_eq!(budget.onset_ms(), None);
        assert_eq!(CaptureBudget::new(100).deadline_ms(), 20000);
    }

    #[test]
    fn short_command_finishes_after_pause() {
        let mut d = EndpointDetector::default();
        assert!(!frames(&mut d, 0.0001, 10));
        assert!(!frames(&mut d, 0.01, 7));
        assert!(!frames(&mut d, 0.0001, 13));
        assert!(d.observe(0.0001));
    }

    #[test]
    fn ordinary_mid_sentence_pause_does_not_finish() {
        let mut d = EndpointDetector::default();
        assert!(!frames(&mut d, 0.01, 6));
        assert!(!frames(&mut d, 0.0001, 10));
        assert!(!frames(&mut d, 0.01, 4));
        assert!(!frames(&mut d, 0.0001, 13));
        assert!(d.observe(0.0001));
    }

    #[test]
    fn long_speech_gets_more_pause_time() {
        let mut d = EndpointDetector::default();
        assert!(!frames(&mut d, 0.02, 30));
        assert!(!frames(&mut d, 0.0001, 17));
        assert!(d.observe(0.0001));
    }

    #[test]
    fn silence_quiet_input_and_isolated_spikes_do_not_end_early() {
        let mut d = EndpointDetector::default();
        assert!(!frames(&mut d, 0.0, 20));
        assert!(!frames(&mut d, 0.0002, 20));
        assert!(!frames(&mut d, 0.05, 2));
        assert!(!frames(&mut d, 0.0, 40));
    }

    #[test]
    fn quiet_background_adapts_without_ending_continuous_sound() {
        let mut d = EndpointDetector::default();
        assert!(!frames(&mut d, 0.0006, 20));
        assert!(d.noise > INITIAL_NOISE);
        assert!(!frames(&mut d, 0.02, 100));
        assert!(!frames(&mut d, 0.0006, 17));
        assert!(d.observe(0.0006));
    }

    #[test]
    fn invalid_frame_breaks_quiet_run() {
        let mut d = EndpointDetector::default();
        assert!(!frames(&mut d, 0.01, 5));
        assert!(!frames(&mut d, 0.0, 13));
        assert!(!d.observe(f64::NAN));
        assert!(!frames(&mut d, 0.0, 13));
        assert!(d.observe(0.0));
    }
}
