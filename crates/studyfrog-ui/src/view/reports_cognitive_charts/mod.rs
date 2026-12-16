//! Painter charts of the cognitive profile: the latency scatter, curves over time and the answer-time
//! distribution. The shared frame, axes and labels are in `frame`.

mod bars;
mod curve;
mod frame;
mod scatter;

pub use bars::bars;
pub use curve::curve;
pub use scatter::latency_scatter;
