//! The data of the fatigue report: a bucket, the inflection point and the report.

/// The numbers of one bucket.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PaceBucket {
    /// Lower edge (minutes or position).
    pub from: u32,
    /// Upper edge, exclusive; `u32::MAX` when open-ended.
    pub to: u32,
    /// Rated items.
    pub reviews: u32,
    /// Not rated Again.
    pub recalled: u32,
    /// Rated Good or Easy.
    pub good_easy: u32,
    /// Median time to reveal.
    pub median_ms: Option<u32>,
    /// 90th percentile of the time to reveal.
    pub p90_ms: Option<u32>,
}

/// Where fatigue sets in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inflection {
    /// Index into `by_time`.
    pub bucket: usize,
    /// Minutes into a run where it starts: the recommended session length.
    pub minutes: u32,
    /// Typical items rated before then (median over the runs that got there).
    pub items: Option<u32>,
    /// Recall drop against the first ten minutes, in percentage points.
    pub recall_drop_points: f32,
    /// Rise of the median answer time against the first ten minutes (0.42 is 42 %).
    pub latency_rise: f32,
}

/// The fatigue report.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FatigueReport {
    /// By minutes into the run.
    pub by_time: Vec<PaceBucket>,
    /// By position of the item in the run.
    pub by_position: Vec<PaceBucket>,
    /// The first ten minutes together.
    pub baseline: PaceBucket,
    /// Runs with at least one rated item.
    pub sessions: u32,
    /// Where it gets worse, if it does.
    pub inflection: Option<Inflection>,
}
