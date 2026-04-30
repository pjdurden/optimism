//! Observability for SDM post-exec transactions in the OP payload builder.
//!
//! Recorded once per SDM-enabled block the sequencer successfully produces:
//! - counters split on whether a synthetic post-exec (0x7D) transaction was included,
//! - a histogram of the total refund gas for the block,
//! - a histogram of the number of refund entries for the block.

use metrics::{Counter, Histogram};
use reth_metrics::Metrics;

/// Producer-side SDM payload-builder metrics.
///
/// Construct via [`Default::default`] at the point of use. Handles are cheap to mint and backed by
/// the global `metrics` registry, so per-block instantiation is fine.
#[derive(Metrics, Clone)]
#[metrics(scope = "optimism_sdm.payload_builder")]
pub struct SDMPayloadMetrics {
    /// Blocks the sequencer produced with a synthetic post-exec (0x7D) transaction included.
    pub blocks_with_post_exec_tx: Counter,
    /// Blocks the sequencer produced with SDM enabled but no refunds to settle, so no synthetic
    /// post-exec transaction was included.
    pub blocks_without_post_exec_tx: Counter,
    /// Total refund gas for the block.
    ///
    /// Recorded once per successfully produced SDM-enabled block, including `0` when no post-exec
    /// transaction was included.
    pub block_refund_gas: Histogram,
    /// Number of refund entries for the block.
    ///
    /// Recorded once per successfully produced SDM-enabled block, including `0` when no post-exec
    /// transaction was included.
    pub block_refund_entry_count: Histogram,
}

impl SDMPayloadMetrics {
    /// Records the outcome of a single successfully produced SDM-enabled block.
    ///
    /// `included` reflects whether a synthetic post-exec (0x7D) transaction was appended to the
    /// block. `refund_gas_total` and `entry_count` are the aggregate values from the refund
    /// entries.
    #[inline]
    pub fn record(&self, included: bool, refund_gas_total: u64, entry_count: usize) {
        if included {
            self.blocks_with_post_exec_tx.increment(1);
        } else {
            self.blocks_without_post_exec_tx.increment(1);
        }

        self.block_refund_gas.record(refund_gas_total as f64);
        self.block_refund_entry_count.record(entry_count as f64);
    }
}
