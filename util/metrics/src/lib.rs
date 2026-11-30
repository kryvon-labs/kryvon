#![allow(missing_docs)]
//! A lightweight metrics facade used in KRYVON.
//!
//! The `kryvon-metrics` crate is a set of tools for metrics.
//! The crate [`kryvon-metrics-service`] is the runtime which handles the metrics data in KRYVON.
//!
//! [`kryvon-metrics-service`]: ../kryvon_metrics_service/index.html

use prometheus_static_metric::make_static_metric;
use std::cell::Cell;

pub use prometheus::*;

pub fn gather() -> Vec<prometheus::proto::MetricFamily> {
    prometheus::gather()
}

make_static_metric! {
    // Struct for the KRYVON sys mem process statistics type label
    struct KryvonSysMemProcessStatistics: IntGauge{
        "type" => {
            rss,
            vms,
        },
    }

    // Struct for the KRYVON sys mem jemalloc statistics type label
    struct KryvonSysMemJemallocStatistics: IntGauge{
        "type" => {
            allocated,
            resident,
            active,
            mapped,
            retained,
            metadata,
        },
    }

    // Struct for KRYVON tx-pool entry status statistics type label
    struct KryvonTxPoolEntryStatistics: IntGauge{
        "type" => {
            pending,
            gap,
            proposed,
        },
    }

    struct KryvonHeaderMapMemoryHitMissStatistics: IntCounter{
        "type" => {
            hit,
            miss,
        },
    }
}

pub struct Metrics {
    /// Gauge metric for KRYVON chain tip header number
    pub kryvon_chain_tip: IntGauge,
    /// KRYVON chain unverified tip header number
    pub kryvon_chain_unverified_tip: IntGauge,
    /// kryvon_chain asynchronous_process duration (seconds)
    pub kryvon_chain_async_process_block_duration: Histogram,
    /// kryvon_chain consume_orphan thread's process_lonely_block duration (seconds)
    pub kryvon_chain_process_lonely_block_duration: Histogram,
    /// kryvon_chain consume_unverified thread's consume_unverified_block duration (seconds)
    pub kryvon_chain_consume_unverified_block_duration: Histogram,
    /// kryvon_chain consume_unverified thread's consume_unverified_block waiting for block duration (seconds)
    pub kryvon_chain_consume_unverified_block_waiting_block_duration: Histogram,
    /// kryvon_chain execute_callback duration (seconds)
    pub kryvon_chain_execute_callback_duration: Histogram,
    /// kryvon_chain orphan blocks count
    pub kryvon_chain_orphan_count: IntGauge,
    pub kryvon_chain_lonely_block_ch_len: IntGauge,
    pub kryvon_chain_unverified_block_ch_len: IntGauge,
    pub kryvon_chain_preload_unverified_block_ch_len: IntGauge,
    pub kryvon_chain_load_full_unverified_block: Histogram,
    /// kryvon_sync_msg_process duration (seconds)
    pub kryvon_sync_msg_process_duration: HistogramVec,
    /// kryvon_sync_block_fetch duraiton (seconds)
    pub kryvon_sync_block_fetch_duration: Histogram,
    // kryvon_header_map_limit_memory duration (seconds)
    pub kryvon_header_map_limit_memory_duration: Histogram,
    // kryvon_header_map_limit_memory operation duration (seconds)
    pub kryvon_header_map_ops_duration: HistogramVec,
    // how many headers in the HeaderMap's memory map?
    pub kryvon_header_map_memory_count: IntGauge,
    // how many times the HeaderMap's memory map is hit?
    pub kryvon_header_map_memory_hit_miss_count: KryvonHeaderMapMemoryHitMissStatistics,
    /// Gauge for tracking the size of all frozen data
    pub kryvon_freezer_size: IntGauge,
    /// Counter for measuring the effective amount of data read
    pub kryvon_freezer_read: IntCounter,
    /// Gauge for tracking the number of kryvon_freezer
    pub kryvon_freezer_number: IntGauge,
    /// Counter for relay transaction short id collide
    pub kryvon_relay_transaction_short_id_collide: IntCounter,
    /// Gauge for pending transaction verification results waiting for relay
    pub kryvon_relay_tx_verify_result_queue_size: IntGauge,
    /// Histogram for relay compact block verify duration
    pub kryvon_relay_cb_verify_duration: Histogram,
    /// Histogram for block process duration
    pub kryvon_block_process_duration: Histogram,
    /// Histogram for sync process tx in txpool
    pub kryvon_tx_pool_sync_process: Histogram,
    /// Histogram for async process tx in txpool
    pub kryvon_tx_pool_async_process: Histogram,
    /// Counter for relay compact block transaction count
    pub kryvon_relay_cb_transaction_count: IntCounter,
    /// Counter for relay compact block reconstruct ok
    pub kryvon_relay_cb_reconstruct_ok: IntCounter,
    /// Counter for relay compact block fresh transaction count
    pub kryvon_relay_cb_fresh_tx_cnt: IntCounter,
    /// Counter for relay compact block reconstruct fail
    pub kryvon_relay_cb_reconstruct_fail: IntCounter,
    // Gauge for KRYVON shared best number
    pub kryvon_shared_best_number: IntGauge,
    // GaugeVec for KRYVON system memory process statistics
    pub kryvon_sys_mem_process: KryvonSysMemProcessStatistics,
    // GaugeVec for KRYVON system memory jemalloc statistics
    pub kryvon_sys_mem_jemalloc: KryvonSysMemJemallocStatistics,
    // GaugeVec for KRYVON tx-pool tx entry status statistics
    pub kryvon_tx_pool_entry: KryvonTxPoolEntryStatistics,
    /// Histogram for KRYVON network connections
    pub kryvon_message_bytes: HistogramVec,
    /// Gauge for KRYVON rocksdb statistics
    pub kryvon_sys_mem_rocksdb: IntGaugeVec,
    /// Counter for KRYVON network ban peers
    pub kryvon_network_ban_peer: IntCounter,
    pub kryvon_inflight_blocks_count: IntGauge,
    pub kryvon_inflight_timeout_count: IntCounter,
    pub kryvon_hole_punching_active_count: IntCounter,
    pub kryvon_hole_punching_active_success_count: IntCounter,
    pub kryvon_hole_punching_passive_count: IntCounter,
    pub kryvon_hole_punching_passive_success_count: IntCounter,
    /// Gauge metric for KRYVON indexer tip block number
    pub kryvon_indexer_tip: IntGauge,
    pub kryvon_network_compress: HistogramVec,
    pub kryvon_network_not_compress_count: IntCounterVec,
}

static METRICS: std::sync::LazyLock<Metrics> = std::sync::LazyLock::new(|| {
    Metrics {
    kryvon_chain_tip: register_int_gauge!("kryvon_chain_tip", "The KRYVON chain tip header number").unwrap(),
    kryvon_chain_unverified_tip: register_int_gauge!(
        "kryvon_chain_unverified_tip",
        "The KRYVON chain unverified tip header number"
    )
            .unwrap(),
    kryvon_chain_async_process_block_duration: register_histogram!(
        "kryvon_chain_async_process_block_duration",
        "The KRYVON chain asynchronous_process_block duration (seconds)"
    )
            .unwrap(),
    kryvon_chain_process_lonely_block_duration: register_histogram!(
        "kryvon_chain_process_lonely_block_duration",
        "The KRYVON chain consume_orphan thread's process_lonely_block duration (seconds)"
    )
            .unwrap(),
    kryvon_chain_consume_unverified_block_duration: register_histogram!(
        "kryvon_chain_consume_unverified_block_duration",
        "The KRYVON chain consume_unverified thread's consume_unverified_block duration (seconds)"
    )
            .unwrap(),
    kryvon_chain_consume_unverified_block_waiting_block_duration: register_histogram!(
        "kryvon_chain_consume_unverified_block_waiting_block_duration",
        "The KRYVON chain consume_unverified thread's consume_unverified_block waiting for block duration (seconds)"
    ).unwrap(),
    kryvon_chain_execute_callback_duration: register_histogram!(
            "kryvon_chain_execute_callback_duration",
            "The KRYVON chain execute_callback duration (seconds)"
        ).unwrap(),
    kryvon_chain_orphan_count: register_int_gauge!(
            "kryvon_chain_orphan_count",
            "The KRYVON chain orphan blocks count",
        ).unwrap(),
    kryvon_chain_lonely_block_ch_len: register_int_gauge!(
            "kryvon_chain_lonely_block_ch_len",
            "The KRYVON chain lonely block channel length",
        ).unwrap(),
    kryvon_chain_unverified_block_ch_len: register_int_gauge!(
            "kryvon_chain_unverified_block_ch_len",
            "The KRYVON chain unverified block channel length",
        ).unwrap(),
    kryvon_chain_preload_unverified_block_ch_len: register_int_gauge!(
            "kryvon_chain_preload_unverified_block_ch_len",
            "The KRYVON chain fill unverified block channel length",
        ).unwrap(),
    kryvon_chain_load_full_unverified_block: register_histogram!(
            "kryvon_chain_load_full_unverified_block",
            "The KRYVON chain load_full_unverified_block duration (seconds)"
        ).unwrap(),
    kryvon_sync_msg_process_duration: register_histogram_vec!(
            "kryvon_sync_msg_process_duration",
            "The KRYVON sync message process duration (seconds)",
            &["msg_type"],
        ).unwrap(),
    kryvon_sync_block_fetch_duration: register_histogram!(
            "kryvon_sync_block_fetch_duration",
            "The KRYVON sync block fetch duration (seconds)"
        ).unwrap(),
    kryvon_header_map_limit_memory_duration: register_histogram!(
            "kryvon_header_map_limit_memory_duration",
            "The KRYVON header map limit_memory job duration (seconds)"
        ).unwrap(),
    kryvon_header_map_ops_duration: register_histogram_vec!(
            "kryvon_header_map_ops_duration",
            "The KRYVON header map operation duration (seconds)",
            &["operation"],
        ).unwrap(),
    kryvon_header_map_memory_count: register_int_gauge!(
            "kryvon_header_map_memory_count",
            "The KRYVON HeaderMap memory count",
        ).unwrap(),
    kryvon_header_map_memory_hit_miss_count: KryvonHeaderMapMemoryHitMissStatistics::from(
            &register_int_counter_vec!(
            "kryvon_header_map_memory_hit_miss_count",
            "The KRYVON HeaderMap memory hit count",
            &["type"]
        )
                .unwrap()
        ),
    kryvon_freezer_size: register_int_gauge!("kryvon_freezer_size", "The KRYVON freezer size").unwrap(),
    kryvon_freezer_read: register_int_counter!("kryvon_freezer_read", "The KRYVON freezer read").unwrap(),
    kryvon_freezer_number: register_int_gauge!("kryvon_freezer_number", "The KRYVON freezer number").unwrap(),
    kryvon_relay_transaction_short_id_collide: register_int_counter!(
        "kryvon_relay_transaction_short_id_collide",
        "The KRYVON relay transaction short id collide"
    )
            .unwrap(),
    kryvon_relay_tx_verify_result_queue_size: register_int_gauge!(
        "kryvon_relay_tx_verify_result_queue_size",
        "Pending transaction verification results waiting for relay"
    )
            .unwrap(),
    kryvon_relay_cb_verify_duration: register_histogram!(
        "kryvon_relay_cb_verify_duration",
        "The KRYVON relay compact block verify duration"
    )
            .unwrap(),
    kryvon_block_process_duration: register_histogram!(
        "kryvon_block_process_duration",
        "The KRYVON block process duration"
    )
    .unwrap(),
    kryvon_tx_pool_sync_process: register_histogram!(
        "kryvon_tx_pool_sync_process",
        "The KRYVON tx_pool sync process tx duration"
    )
    .unwrap(),
    kryvon_tx_pool_async_process: register_histogram!(
        "kryvon_tx_pool_async_process",
        "The KRYVON tx_pool async process tx duration"
    )
    .unwrap(),
    kryvon_relay_cb_transaction_count: register_int_counter!(
        "kryvon_relay_cb_transaction_count",
        "The KRYVON relay compact block transaction count"
    ).unwrap(),
    kryvon_relay_cb_reconstruct_ok: register_int_counter!(
        "kryvon_relay_cb_reconstruct_ok",
        "The KRYVON relay compact block reconstruct ok count"
    ).unwrap(),
    kryvon_relay_cb_fresh_tx_cnt: register_int_counter!(
        "kryvon_relay_cb_fresh_tx_cnt",
        "The KRYVON relay compact block fresh tx count"
    ).unwrap(),
    kryvon_relay_cb_reconstruct_fail: register_int_counter!(
        "kryvon_relay_cb_reconstruct_fail",
        "The KRYVON relay compact block reconstruct fail count"
    )
            .unwrap(),
    kryvon_shared_best_number: register_int_gauge!(
        "kryvon_shared_best_number",
        "The KRYVON shared best header number"
    )
            .unwrap(),
    kryvon_sys_mem_process: KryvonSysMemProcessStatistics::from(
            &register_int_gauge_vec!(
            "kryvon_sys_mem_process",
            "KRYVON system memory for process statistics",
            &["type"]
        )
                .unwrap(),
        ),
    kryvon_sys_mem_jemalloc: KryvonSysMemJemallocStatistics::from(
            &register_int_gauge_vec!(
            "kryvon_sys_mem_jemalloc",
            "KRYVON system memory for jemalloc statistics",
            &["type"]
        )
                .unwrap(),
        ),
    kryvon_tx_pool_entry: KryvonTxPoolEntryStatistics::from(
            &register_int_gauge_vec!(
            "kryvon_tx_pool_entry",
            "KRYVON tx-pool entry status statistics",
            &["type"]
        )
                .unwrap(),
        ),
    kryvon_message_bytes: register_histogram_vec!(
        "kryvon_message_bytes",
        "The KRYVON message bytes",
        &["direction", "protocol_name", "msg_item_name", "status_code"],
        vec![
            500.0, 1000.0, 2000.0, 5000.0, 10000.0, 20000.0, 50000.0, 100000.0, 200000.0, 500000.0
        ]
    )
            .unwrap(),
    kryvon_sys_mem_rocksdb: register_int_gauge_vec!(
        "kryvon_sys_mem_rocksdb",
        "KRYVON system memory for rocksdb statistics",
        &["type", "cf"]
    )
            .unwrap(),
    kryvon_network_ban_peer: register_int_counter!(
        "kryvon_network_ban_peer",
        "KRYVON network baned peer count"
    )
            .unwrap(),
    kryvon_inflight_blocks_count: register_int_gauge!(
            "kryvon_inflight_blocks_count",
            "The KRYVON inflight blocks count"
    )
            .unwrap(),
    kryvon_inflight_timeout_count: register_int_counter!(
            "kryvon_inflight_timeout_count",
            "The KRYVON inflight timeout count"
    ).unwrap(),
    kryvon_hole_punching_active_count: register_int_counter!(
        "kryvon_hole_punching_active_count",
        "The KRYVON hole punching active count"
    )
            .unwrap(),
    kryvon_hole_punching_active_success_count: register_int_counter!(
        "kryvon_hole_punching_active_success_count",
        "The KRYVON hole punching active success count"
    )
            .unwrap(),
    kryvon_hole_punching_passive_count: register_int_counter!(
        "kryvon_hole_punching_passive_count",
        "The KRYVON hole punching passive reception count"
    )
            .unwrap(),
    kryvon_hole_punching_passive_success_count: register_int_counter!(
        "kryvon_hole_punching_passive_success_count",
        "The KRYVON hole punching passive success count"
    )
            .unwrap(),
    kryvon_indexer_tip: register_int_gauge!(
        "kryvon_indexer_tip",
        "The KRYVON indexer tip block number").unwrap(),
    kryvon_network_compress: register_histogram_vec!(
        "kryvon_network_compress",
        "The KRYVON network compress ratio",
        &["protocol_name", "state", "compress_ratio"],
        vec![
            0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0, 1.1, 1.2, 1.3, 1.4, 1.5
        ]
    ).unwrap(),
    kryvon_network_not_compress_count: register_int_counter_vec!(
        "kryvon_network_not_compress_count",
        "The KRYVON network not compress count",
        &["protocol_name"]
    )
            .unwrap(),
    }
});

/// Indicate whether the metrics service is enabled.
/// This value will set by kryvon-metrics-service
pub static METRICS_SERVICE_ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();

thread_local! {
    static ENABLE_COLLECT_METRICS: Cell<Option<bool>>= Cell::default();
}

/// if metrics service is enabled, `handle()` will return `Some(&'static METRICS)`
/// else will return `None`
pub fn handle() -> Option<&'static Metrics> {
    let enabled_collect_metrics: bool =
        ENABLE_COLLECT_METRICS.with(
            |enable_collect_metrics| match enable_collect_metrics.get() {
                Some(enabled) => enabled,
                None => match METRICS_SERVICE_ENABLED.get().copied() {
                    Some(enabled) => {
                        enable_collect_metrics.set(Some(enabled));
                        enabled
                    }
                    None => false,
                },
            },
        );

    if enabled_collect_metrics {
        Some(&METRICS)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use crate::METRICS;
    use std::ops::Deref;

    // https://prometheus.io/docs/concepts/data_model/#metric-names-and-labels
    // The Metric names may contain ASCII letters and digits, as well as underscores and colons. It must match the regex [a-zA-Z_:][a-zA-Z0-9_:]*.
    // The Metric Label names may contain ASCII letters, numbers, as well as underscores. They must match the regex [a-zA-Z_][a-zA-Z0-9_]*. Label names beginning with __ are reserved for internal use.
    // Test that all metrics have valid names and labels
    // Just simple call .deref() method to make sure all metrics are initialized successfully
    // If the metrics name or label is invalid, this test will panic
    #[test]
    fn test_metrics_name() {
        let _ = METRICS.deref();
    }

    #[test]
    #[should_panic]
    fn test_bad_metrics_name() {
        let res = prometheus::register_int_gauge!(
            "kryvon.chain.tip",
            "a bad metric which contains '.' in its name"
        );
        assert!(res.is_err());
        let res = prometheus::register_int_gauge!(
            "kryvon-chain-tip",
            "a bad metric which contains '-' in its name"
        );
        assert!(res.is_err());
    }
}
