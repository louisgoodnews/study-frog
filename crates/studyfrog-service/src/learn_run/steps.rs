//! Storing the steps a custom learn-mode run takes for one item, one row per visited node.

use rusqlite::Connection;
use studyfrog_core::time::UnixMs;
use studyfrog_rehearsal::learn_graph::LearnGraph;
use studyfrog_rehearsal::learn_interp::Visit;
use studyfrog_store::error::StoreError;
use studyfrog_store::learn::{StepRow, insert_learn_step, next_learn_seq};

use crate::learn_mode_store as store;

/// Store one step row per visit in `visits`, numbered after the run's last step, at time `now`.
pub(super) fn append(
    conn: &Connection,
    graph: &LearnGraph,
    run_id: &str,
    item_id: &str,
    visits: &[Visit],
    now: UnixMs,
) -> Result<(), StoreError> {
    for v in visits {
        let kind = graph
            .nodes
            .iter()
            .find(|n| n.id == v.node)
            .map_or("unknown", |n| store::kind_name(n.kind));
        let seq = next_learn_seq(conn, run_id)?;
        let row = StepRow {
            run_uid: run_id,
            seq,
            item_uid: item_id,
            node_id: &v.node,
            node_kind: kind,
            edge_when: v.via.as_deref(),
            t_ms: now.0,
        };
        insert_learn_step(conn, &row)?;
    }
    Ok(())
}
