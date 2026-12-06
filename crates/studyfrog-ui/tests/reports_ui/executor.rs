//! The executor builds the reports for a real vault on disk.
use crate::common::{NOW_NS, sample_vault};
use studyfrog_ui::effect::{Effect, EffectReports, EffectVault};
use studyfrog_ui::exec::{execute, worker_new};
use studyfrog_ui::msg::{Msg, MsgReports};

#[test]
fn the_executor_computes_reports_for_a_real_vault() {
    let vault = sample_vault("reports");
    let mut worker = worker_new(None);
    execute(
        &mut worker,
        Effect::Vault(EffectVault::OpenVault(vault.path.display().to_string())),
        NOW_NS,
    );
    let msgs = execute(
        &mut worker,
        Effect::Reports(EffectReports::BuildReports),
        NOW_NS,
    );
    let Msg::Reports(MsgReports::ReportsBuilt(Ok(r))) = &msgs[0] else {
        panic!("{:?}", msgs[0])
    };
    assert_eq!((r.reviews, r.forecast.len()), (0, 30));
    assert!(r.backtest.simulated && r.backtest.error.is_some());
}
