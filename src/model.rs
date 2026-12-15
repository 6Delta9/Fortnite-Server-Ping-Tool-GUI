use std::cmp::Ordering;
use std::fmt::Write as _;

pub const MAX_PROBES: u8 = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TestPreset {
    #[default]
    Quick,
    Full,
}

impl TestPreset {
    #[must_use]
    pub const fn probes(self) -> u8 {
        match self {
            Self::Quick => 5,
            Self::Full => MAX_PROBES,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Quick => "Quick (5)",
            Self::Full => "Full (10)",
        }
    }

    #[must_use]
    pub const fn short_label(self) -> &'static str {
        match self {
            Self::Quick => "5 pings",
            Self::Full => "10 pings",
        }
    }

    #[must_use]
    pub const fn toggle(self) -> Self {
        match self {
            Self::Quick => Self::Full,
            Self::Full => Self::Quick,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Region {
    NorthAmerica,
    Europe,
    MiddleEast,
    Brazil,
    Asia,
    Oceania,
}

impl Region {
    pub const ALL: [Self; 6] = [
        Self::NorthAmerica,
        Self::Europe,
        Self::MiddleEast,
        Self::Brazil,
        Self::Asia,
        Self::Oceania,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::NorthAmerica => "North America",
            Self::Europe => "Europe",
            Self::MiddleEast => "Middle East",
            Self::Brazil => "Brazil",
            Self::Asia => "Asia",
            Self::Oceania => "Oceania",
        }
    }

    #[must_use]
    pub const fn short_label(self) -> &'static str {
        match self {
            Self::NorthAmerica => "NA",
            Self::Europe => "EU",
            Self::MiddleEast => "ME",
            Self::Brazil => "BR",
            Self::Asia => "ASIA",
            Self::Oceania => "OCE",
        }
    }

    #[must_use]
    pub const fn tab_label_wide(self) -> &'static str {
        match self {
            Self::NorthAmerica => "N. America",
            Self::Europe => "Europe",
            Self::MiddleEast => "Middle East",
            Self::Brazil => "Brazil",
            Self::Asia => "Asia",
            Self::Oceania => "Oceania",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RegionFilter {
    #[default]
    All,
    Only(Region),
}

impl RegionFilter {
    #[must_use]
    pub const fn matches(self, region: Region) -> bool {
        match self {
            Self::All => true,
            Self::Only(target) => target as u8 == region as u8,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "All Regions",
            Self::Only(region) => region.label(),
        }
    }

    #[must_use]
    pub const fn tab_label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Only(region) => region.short_label(),
        }
    }

    #[must_use]
    pub const fn tab_label_wide(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Only(region) => region.tab_label_wide(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortMode {
    #[default]
    BestPing,
    Region,
}

impl SortMode {
    #[must_use]
    pub const fn toggle(self) -> Self {
        match self {
            Self::BestPing => Self::Region,
            Self::Region => Self::BestPing,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::BestPing => "Best Ping",
            Self::Region => "Region",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServerLocation {
    pub region: Region,
    pub name: &'static str,
    pub code: &'static str,
    pub fortnite_region: &'static str,
    pub host: &'static str,
}

pub const LOCATIONS: [ServerLocation; 16] = [
    ServerLocation {
        region: Region::NorthAmerica,
        name: "Oregon",
        code: "US-W",
        fortnite_region: "NA-West",
        host: "ping-or.ds.on.epicgames.com",
    },
    ServerLocation {
        region: Region::NorthAmerica,
        name: "Northern California",
        code: "US-W",
        fortnite_region: "NA-West",
        host: "ping-ncal.ds.on.epicgames.com",
    },
    ServerLocation {
        region: Region::NorthAmerica,
        name: "Iowa",
        code: "US-C",
        fortnite_region: "NA-Central",
        host: "ping-ia.ds.on.epicgames.com",
    },
    ServerLocation {
        region: Region::NorthAmerica,
        name: "Texas",
        code: "US-C",
        fortnite_region: "NA-Central",
        host: "ping-tx.ds.on.epicgames.com",
    },
    ServerLocation {
        region: Region::NorthAmerica,
        name: "Mexico",
        code: "MX",
        fortnite_region: "NA-Central",
        host: "ping-mx.ds.on.epicgames.com",
    },
    ServerLocation {
        region: Region::NorthAmerica,
        name: "Ohio",
        code: "US-E",
        fortnite_region: "NA-East",
        host: "ping-oh.ds.on.epicgames.com",
    },
    ServerLocation {
        region: Region::NorthAmerica,
        name: "Virginia",
        code: "US-E",
        fortnite_region: "NA-East",
        host: "ping-va.ds.on.epicgames.com",
    },
    ServerLocation {
        region: Region::Europe,
        name: "United Kingdom",
        code: "UK",
        fortnite_region: "Europe",
        host: "ping-gb.ds.on.epicgames.com",
    },
    ServerLocation {
        region: Region::Europe,
        name: "France",
        code: "FR",
        fortnite_region: "Europe",
        host: "ping-fr.ds.on.epicgames.com",
    },
    ServerLocation {
        region: Region::Europe,
        name: "Germany",
        code: "DE",
        fortnite_region: "Europe",
        host: "ping-de.ds.on.epicgames.com",
    },
    ServerLocation {
        region: Region::MiddleEast,
        name: "Bahrain",
        code: "BH",
        fortnite_region: "Middle East",
        host: "ping-bah.ds.on.epicgames.com",
    },
    ServerLocation {
        region: Region::MiddleEast,
        name: "Mumbai",
        code: "IN",
        fortnite_region: "Middle East",
        host: "ping-mum.ds.on.epicgames.com",
    },
    ServerLocation {
        region: Region::MiddleEast,
        name: "Israel",
        code: "IL",
        fortnite_region: "Middle East",
        host: "ping-il.ds.on.epicgames.com",
    },
    ServerLocation {
        region: Region::Brazil,
        name: "São Paulo",
        code: "BR",
        fortnite_region: "Brazil",
        host: "ping-sao.ds.on.epicgames.com",
    },
    ServerLocation {
        region: Region::Asia,
        name: "Tokyo",
        code: "JP",
        fortnite_region: "Asia",
        host: "ping-tok.ds.on.epicgames.com",
    },
    ServerLocation {
        region: Region::Oceania,
        name: "Sydney",
        code: "AU",
        fortnite_region: "Oceania",
        host: "ping-syd.ds.on.epicgames.com",
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProbeSample {
    ReplyMs(u32),
    Timeout,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ServerState {
    #[default]
    Idle,
    Resolving,
    Testing,
    Complete,
    Stopped,
    Failed(String),
}

impl ServerState {
    #[must_use]
    pub const fn is_active(&self) -> bool {
        matches!(self, Self::Resolving | Self::Testing)
    }

    #[must_use]
    pub const fn label(&self) -> &'static str {
        match self {
            Self::Idle => "Ready",
            Self::Resolving => "Resolving…",
            Self::Testing => "Pinging",
            Self::Complete => "Done",
            Self::Stopped => "Stopped",
            Self::Failed(_) => "Error",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LatencyQuality {
    Excellent,
    Good,
    Fair,
    Poor,
}

impl LatencyQuality {
    #[must_use]
    pub fn from_metrics(avg_ms: f64, loss_pct: f32) -> Self {
        if loss_pct >= 20.0 || avg_ms >= 130.0 {
            Self::Poor
        } else if loss_pct >= 10.0 || avg_ms >= 80.0 {
            Self::Fair
        } else if avg_ms >= 45.0 {
            Self::Good
        } else {
            Self::Excellent
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Excellent => "EXCELLENT",
            Self::Good => "GOOD",
            Self::Fair => "FAIR",
            Self::Poor => "HIGH PING",
        }
    }

    #[must_use]
    pub const fn summary(self) -> &'static str {
        match self {
            Self::Excellent => "Smooth for competitive play",
            Self::Good => "Solid — responsive gameplay",
            Self::Fair => "Playable — mild delay",
            Self::Poor => "Noticeable lag or packet loss",
        }
    }

    /// Number of lit signal bars out of 4.
    #[must_use]
    pub const fn bars(self) -> u8 {
        match self {
            Self::Excellent => 4,
            Self::Good => 3,
            Self::Fair => 2,
            Self::Poor => 1,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ServerMetrics {
    pub sent: u8,
    pub received: u8,
    pub lost: u8,
    pub avg_ms: Option<f64>,
    pub min_ms: Option<u32>,
    pub max_ms: Option<u32>,
    pub jitter_ms: Option<f64>,
    pub loss_pct: f32,
    pub quality: Option<LatencyQuality>,
}

#[derive(Debug, Clone, Default)]
pub struct ServerResult {
    pub samples: Vec<ProbeSample>,
    pub state: ServerState,
    pub resolved_ip: Option<String>,
    pub target_probes: u8,
}

impl ServerResult {
    pub fn reset_for_test(&mut self, target_probes: u8) {
        self.samples.clear();
        self.state = ServerState::Resolving;
        self.resolved_ip = None;
        self.target_probes = target_probes.max(1);
    }

    #[must_use]
    pub fn effective_target_probes(&self, fallback: u8) -> u8 {
        if self.target_probes > 0 {
            self.target_probes
        } else {
            fallback.max(1)
        }
    }

    pub fn push_sample(&mut self, sample: ProbeSample) {
        self.samples.push(sample);
    }

    #[must_use]
    pub fn metrics(&self) -> ServerMetrics {
        compute_metrics(&self.samples)
    }

    #[must_use]
    pub fn sent_count(&self) -> u8 {
        u8::try_from(self.samples.len()).unwrap_or(u8::MAX)
    }
}

#[must_use]
pub fn compute_metrics(samples: &[ProbeSample]) -> ServerMetrics {
    let sent = u8::try_from(samples.len()).unwrap_or(u8::MAX);
    let mut sum: u64 = 0;
    let mut received: u8 = 0;
    let mut lost: u8 = 0;
    let mut min_ms: Option<u32> = None;
    let mut max_ms: Option<u32> = None;
    let mut jitter_sum: u64 = 0;
    let mut jitter_pairs: u64 = 0;
    let mut prev_reply: Option<u32> = None;

    for &sample in samples {
        match sample {
            ProbeSample::ReplyMs(ms) => {
                received = received.saturating_add(1);
                sum = sum.saturating_add(u64::from(ms));
                min_ms = Some(min_ms.map_or(ms, |cur| cur.min(ms)));
                max_ms = Some(max_ms.map_or(ms, |cur| cur.max(ms)));
                if let Some(prev) = prev_reply {
                    jitter_sum = jitter_sum.saturating_add(u64::from(ms.abs_diff(prev)));
                    jitter_pairs = jitter_pairs.saturating_add(1);
                }
                prev_reply = Some(ms);
            }
            ProbeSample::Timeout => {
                lost = lost.saturating_add(1);
            }
        }
    }

    let avg_ms = (received > 0).then(|| sum as f64 / f64::from(received));
    let jitter_ms = (jitter_pairs > 0).then(|| jitter_sum as f64 / jitter_pairs as f64);
    let loss_pct = if sent == 0 {
        0.0
    } else {
        (f32::from(lost) / f32::from(sent)) * 100.0
    };
    let quality = avg_ms.map(|avg| LatencyQuality::from_metrics(avg, loss_pct));

    ServerMetrics {
        sent,
        received,
        lost,
        avg_ms,
        min_ms,
        max_ms,
        jitter_ms,
        loss_pct,
        quality,
    }
}

/// Returns indices of locations matching `filter` in their canonical order.
#[must_use]
pub fn indices_for_filter(filter: RegionFilter) -> Vec<usize> {
    LOCATIONS
        .iter()
        .enumerate()
        .filter_map(|(i, loc)| filter.matches(loc.region).then_some(i))
        .collect()
}

/// Counts how many locations belong to a given filter.
#[must_use]
pub fn count_for_filter(filter: RegionFilter) -> usize {
    LOCATIONS
        .iter()
        .filter(|loc| filter.matches(loc.region))
        .count()
}

/// Returns filtered location indices sorted according to `sort_mode`.
#[must_use]
pub fn visible_indices(
    results: &[ServerResult],
    filter: RegionFilter,
    sort_mode: SortMode,
) -> Vec<usize> {
    let mut indices = indices_for_filter(filter);
    if sort_mode == SortMode::BestPing {
        indices.sort_by(|&a, &b| compare_by_ping(results.get(a), results.get(b), a, b));
    }
    indices
}

fn compare_by_ping(
    a: Option<&ServerResult>,
    b: Option<&ServerResult>,
    idx_a: usize,
    idx_b: usize,
) -> Ordering {
    let score_a = a.map(ranking_key);
    let score_b = b.map(ranking_key);
    match (score_a, score_b) {
        (Some(ka), Some(kb)) => ka
            .0
            .cmp(&kb.0)
            .then_with(|| ka.1.total_cmp(&kb.1))
            .then_with(|| idx_a.cmp(&idx_b)),
        _ => idx_a.cmp(&idx_b),
    }
}

/// Lower tier and lower score are better:
/// - Tier 0: has valid replies (ranked by effective latency = avg_ms + loss penalty)
/// - Tier 1: currently active (resolving/testing without replies yet)
/// - Tier 2: idle
/// - Tier 3: failed or 100% packet loss
fn ranking_key(result: &ServerResult) -> (u8, f64) {
    ranking_key_from_metrics(&result.state, &result.metrics())
}

fn ranking_key_from_metrics(state: &ServerState, metrics: &ServerMetrics) -> (u8, f64) {
    if let Some(avg) = metrics.avg_ms {
        // Penalize packet loss so a 40ms server with 0% loss beats a 38ms server with 30% loss.
        let effective = avg + f64::from(metrics.loss_pct) * 2.5;
        return (0, effective);
    }
    match state {
        ServerState::Resolving | ServerState::Testing => (1, f64::INFINITY),
        ServerState::Idle => (2, f64::INFINITY),
        ServerState::Complete | ServerState::Stopped | ServerState::Failed(_) => (3, f64::INFINITY),
    }
}

/// Finds the best server index among the provided `results` (optionally scoped by `filter`).
#[must_use]
pub fn find_best_server(results: &[ServerResult], filter: RegionFilter) -> Option<usize> {
    indices_for_filter(filter)
        .into_iter()
        .filter_map(|idx| {
            let res = results.get(idx)?;
            let metrics = res.metrics();
            metrics
                .avg_ms
                .map(|_| (idx, ranking_key_from_metrics(&res.state, &metrics)))
        })
        .min_by(|(idx_a, key_a), (idx_b, key_b)| {
            key_a
                .0
                .cmp(&key_b.0)
                .then_with(|| key_a.1.total_cmp(&key_b.1))
                .then_with(|| idx_a.cmp(idx_b))
        })
        .map(|(idx, _)| idx)
}

/// Builds a concise, human-readable text report suitable for copying to clipboard.
#[must_use]
pub fn format_summary_report(results: &[ServerResult], filter: RegionFilter) -> String {
    let mut out = String::with_capacity(512);
    let _ = writeln!(out, "Fortnite Ping Report ({})", filter.label());
    if let Some(best_idx) = find_best_server(results, filter)
        && let Some(loc) = LOCATIONS.get(best_idx)
        && let Some(res) = results.get(best_idx)
        && let Some(avg) = res.metrics().avg_ms
    {
        let _ = writeln!(
            out,
            "Recommended Fortnite Region: {} ({} — {:.0} ms)",
            loc.fortnite_region, loc.name, avg
        );
    }
    let _ = writeln!(out, "--------------------------------------------------");
    for idx in visible_indices(results, filter, SortMode::BestPing) {
        let Some(loc) = LOCATIONS.get(idx) else {
            continue;
        };
        let Some(res) = results.get(idx) else {
            continue;
        };
        let m = res.metrics();
        if let Some(avg) = m.avg_ms {
            let jitter = m
                .jitter_ms
                .map_or_else(|| "—".to_owned(), |j| format!("±{j:.0}ms"));
            let _ = writeln!(
                out,
                "{:<20} ({:<4})  avg {:>5.1} ms  min {:>3}  max {:>3}  jitter {:<6}  loss {:>3.0}%",
                loc.name,
                loc.region.short_label(),
                avg,
                m.min_ms.unwrap_or(0),
                m.max_ms.unwrap_or(0),
                jitter,
                m.loss_pct
            );
        } else if m.sent > 0 {
            let _ = writeln!(
                out,
                "{:<20} ({:<4})  Timeout (100% loss)",
                loc.name,
                loc.region.short_label(),
            );
        } else {
            let _ = writeln!(
                out,
                "{:<20} ({:<4})  {}",
                loc.name,
                loc.region.short_label(),
                res.state.label()
            );
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metrics_empty_samples() {
        let m = compute_metrics(&[]);
        assert_eq!(m.sent, 0);
        assert_eq!(m.received, 0);
        assert_eq!(m.lost, 0);
        assert_eq!(m.avg_ms, None);
        assert_eq!(m.min_ms, None);
        assert_eq!(m.max_ms, None);
        assert_eq!(m.jitter_ms, None);
        assert_eq!(m.loss_pct, 0.0);
        assert_eq!(m.quality, None);
    }

    #[test]
    fn metrics_computes_avg_min_max_jitter_and_loss() {
        let samples = [
            ProbeSample::ReplyMs(30),
            ProbeSample::ReplyMs(34),
            ProbeSample::Timeout,
            ProbeSample::ReplyMs(26),
        ];
        let m = compute_metrics(&samples);
        assert_eq!(m.sent, 4);
        assert_eq!(m.received, 3);
        assert_eq!(m.lost, 1);
        assert_eq!(m.min_ms, Some(26));
        assert_eq!(m.max_ms, Some(34));
        assert!((m.avg_ms.unwrap() - 30.0).abs() < 1e-6);
        // Consecutive reply diffs: |34 - 30| = 4, |26 - 34| = 8 -> avg 6.0
        assert!((m.jitter_ms.unwrap() - 6.0).abs() < 1e-6);
        assert!((m.loss_pct - 25.0).abs() < 1e-4);
        assert_eq!(m.quality, Some(LatencyQuality::Poor));
    }

    #[test]
    fn best_server_prefers_clean_low_latency_over_lossy_server() {
        let mut results = vec![ServerResult::default(); LOCATIONS.len()];
        // Index 7 (UK): 40ms, 0% loss
        results[7].samples = vec![ProbeSample::ReplyMs(40); 10];
        results[7].state = ServerState::Complete;

        // Index 9 (Germany): 35ms avg, but 40% packet loss
        results[9].samples = vec![
            ProbeSample::ReplyMs(35),
            ProbeSample::ReplyMs(35),
            ProbeSample::ReplyMs(35),
            ProbeSample::Timeout,
            ProbeSample::Timeout,
        ];
        results[9].state = ServerState::Complete;

        let best = find_best_server(&results, RegionFilter::Only(Region::Europe));
        assert_eq!(best, Some(7));
    }

    #[test]
    fn visible_indices_sorts_tested_before_idle() {
        let mut results = vec![ServerResult::default(); LOCATIONS.len()];
        results[9].samples = vec![ProbeSample::ReplyMs(25)];
        results[9].state = ServerState::Testing;
        results[8].samples = vec![ProbeSample::ReplyMs(48)];
        results[8].state = ServerState::Testing;

        let order = visible_indices(&results, RegionFilter::Only(Region::Europe), SortMode::BestPing);
        assert_eq!(order, vec![9, 8, 7]);
    }

    #[test]
    fn region_filter_counts_sum_to_total() {
        let sum: usize = Region::ALL
            .iter()
            .map(|&r| count_for_filter(RegionFilter::Only(r)))
            .sum();
        assert_eq!(sum, LOCATIONS.len());
        assert_eq!(count_for_filter(RegionFilter::All), LOCATIONS.len());
    }

    #[test]
    fn metrics_all_timeouts_reports_full_loss_and_no_avg() {
        let samples = [ProbeSample::Timeout; 5];
        let m = compute_metrics(&samples);
        assert_eq!(m.sent, 5);
        assert_eq!(m.received, 0);
        assert_eq!(m.lost, 5);
        assert_eq!(m.avg_ms, None);
        assert_eq!(m.jitter_ms, None);
        assert!((m.loss_pct - 100.0).abs() < 1e-4);
        assert_eq!(m.quality, None);
    }

    #[test]
    fn metrics_single_reply_has_no_jitter() {
        let m = compute_metrics(&[ProbeSample::ReplyMs(22)]);
        assert_eq!(m.avg_ms, Some(22.0));
        assert_eq!(m.min_ms, Some(22));
        assert_eq!(m.max_ms, Some(22));
        assert_eq!(m.jitter_ms, None);
        assert_eq!(m.quality, Some(LatencyQuality::Excellent));
    }

    #[test]
    fn quality_thresholds_cover_all_tiers() {
        assert_eq!(
            LatencyQuality::from_metrics(30.0, 0.0),
            LatencyQuality::Excellent
        );
        assert_eq!(
            LatencyQuality::from_metrics(60.0, 0.0),
            LatencyQuality::Good
        );
        assert_eq!(
            LatencyQuality::from_metrics(95.0, 0.0),
            LatencyQuality::Fair
        );
        assert_eq!(
            LatencyQuality::from_metrics(30.0, 10.0),
            LatencyQuality::Fair
        );
        assert_eq!(
            LatencyQuality::from_metrics(140.0, 0.0),
            LatencyQuality::Poor
        );
        assert_eq!(
            LatencyQuality::from_metrics(25.0, 20.0),
            LatencyQuality::Poor
        );
    }

    #[test]
    fn summary_report_marks_full_timeout_and_errors_clearly() {
        let mut results = vec![ServerResult::default(); LOCATIONS.len()];
        results[7].samples = vec![ProbeSample::Timeout; 10];
        results[7].state = ServerState::Complete;
        results[8].state = ServerState::Failed("DNS failed".to_owned());

        let report = format_summary_report(&results, RegionFilter::Only(Region::Europe));
        assert!(report.contains("Timeout (100% loss)"));
        assert!(report.contains("Error"));
    }

    #[test]
    fn test_presets_have_expected_probe_counts() {
        assert_eq!(TestPreset::Quick.probes(), 5);
        assert_eq!(TestPreset::Full.probes(), 10);
        assert_eq!(TestPreset::Quick.toggle(), TestPreset::Full);
        assert_eq!(TestPreset::Full.toggle(), TestPreset::Quick);
    }

    #[test]
    fn every_location_has_fortnite_matchmaking_region() {
        for loc in LOCATIONS {
            assert!(!loc.fortnite_region.is_empty());
            assert!(!loc.code.is_empty());
            assert!(!loc.host.is_empty());
        }
    }

    #[test]
    fn quality_summaries_are_descriptive() {
        assert_eq!(
            LatencyQuality::Excellent.summary(),
            "Smooth for competitive play"
        );
        assert_eq!(
            LatencyQuality::Good.summary(),
            "Solid — responsive gameplay"
        );
        assert_eq!(LatencyQuality::Fair.summary(), "Playable — mild delay");
        assert_eq!(
            LatencyQuality::Poor.summary(),
            "Noticeable lag or packet loss"
        );
    }

    #[test]
    fn summary_report_includes_recommended_fortnite_region() {
        let mut results = vec![ServerResult::default(); LOCATIONS.len()];
        results[5].samples = vec![ProbeSample::ReplyMs(18); 5];
        results[5].state = ServerState::Complete;

        let report = format_summary_report(&results, RegionFilter::All);
        assert!(report.contains("Recommended Fortnite Region: NA-East (Ohio — 18 ms)"));
    }
}
