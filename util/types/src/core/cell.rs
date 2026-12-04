//! Cell-related data structures.
//!
//! This module defines core types for cells in KRYVON, including cell metadata,
//! cell status, and cell provider traits for accessing cell data.
use crate::{
    bytes::Bytes,
    core::error::OutPointError,
    core::{BlockView, Capacity, DepType, TransactionInfo, TransactionView},
    packed::{Byte32, CellDep, CellOutput, CellOutputVec, OutPoint, OutPointVec},
    prelude::*,
};
use kryvon_error::Error;
use kryvon_occupied_capacity::Result as CapacityResult;
use std::collections::{HashMap, HashSet, hash_map::Entry};
use std::fmt;
use std::hash::{BuildHasher, Hash, Hasher};

const MAX_DEP_EXPANSION_LIMIT: usize = 2048;

/// Cell metadata with additional information beyond the basic cell output.
#[derive(Clone, Eq, PartialEq, Default)]
pub struct CellMeta {
    /// The cell output data structure.
    pub cell_output: CellOutput,
    /// The outpoint referencing this cell.
    pub out_point: OutPoint,
    /// Transaction information where this cell was created.
    pub transaction_info: Option<TransactionInfo>,
    /// Size of the cell data in bytes.
    pub data_bytes: u64,
    /// In memory cell data
    /// A live cell either exists in memory or DB
    /// must check DB if this field is None
    pub mem_cell_data: Option<Bytes>,
    /// memory cell data hash
    /// A live cell either exists in memory or DB
    /// must check DB if this field is None
    pub mem_cell_data_hash: Option<Byte32>,
}

/// Builder for `CellMeta`.
#[derive(Default)]
pub struct CellMetaBuilder {
    cell_output: CellOutput,
    out_point: OutPoint,
    transaction_info: Option<TransactionInfo>,
    data_bytes: u64,
    mem_cell_data: Option<Bytes>,
    mem_cell_data_hash: Option<Byte32>,
}

impl CellMetaBuilder {
    /// Creates a builder from an existing `CellMeta`.
    pub fn from_cell_meta(cell_meta: CellMeta) -> Self {
        let CellMeta {
            cell_output,
            out_point,
            transaction_info,
            data_bytes,
            mem_cell_data,
            mem_cell_data_hash,
        } = cell_meta;
        Self {
            cell_output,
            out_point,
            transaction_info,
            data_bytes,
            mem_cell_data,
            mem_cell_data_hash,
        }
    }

    /// Creates a builder from a cell output and its data.
    pub fn from_cell_output(cell_output: CellOutput, data: Bytes) -> Self {
        CellMetaBuilder {
            cell_output,
            data_bytes: data.len().try_into().expect("u32"),
            mem_cell_data_hash: Some(CellOutput::calc_data_hash(&data)),
            mem_cell_data: Some(data),
            ..Default::default()
        }
    }

    /// Sets the outpoint.
    pub fn out_point(mut self, out_point: OutPoint) -> Self {
        self.out_point = out_point;
        self
    }

    /// Sets the transaction information.
    pub fn transaction_info(mut self, transaction_info: TransactionInfo) -> Self {
        self.transaction_info = Some(transaction_info);
        self
    }

    /// Builds the `CellMeta`.
    pub fn build(self) -> CellMeta {
        let Self {
            cell_output,
            out_point,
            transaction_info,
            data_bytes,
            mem_cell_data,
            mem_cell_data_hash,
        } = self;
        CellMeta {
            cell_output,
            out_point,
            transaction_info,
            data_bytes,
            mem_cell_data,
            mem_cell_data_hash,
        }
    }
}

impl fmt::Debug for CellMeta {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_struct("CellMeta")
            .field("cell_output", &self.cell_output)
            .field("out_point", &self.out_point)
            .field("transaction_info", &self.transaction_info)
            .field("data_bytes", &self.data_bytes)
            .finish()
    }
}

impl CellMeta {
    /// Returns true if this cell was created in a cellbase transaction.
    pub fn is_cellbase(&self) -> bool {
        self.transaction_info
            .as_ref()
            .map(TransactionInfo::is_cellbase)
            .unwrap_or(false)
    }

    /// Returns the capacity of this cell.
    pub fn capacity(&self) -> Capacity {
        self.cell_output.capacity().into()
    }

    /// Returns the occupied capacity required to store this cell.
    pub fn occupied_capacity(&self) -> CapacityResult<Capacity> {
        self.cell_output
            .occupied_capacity(Capacity::bytes(self.data_bytes as usize)?)
    }

    /// Returns true if the cell's capacity is less than its occupied capacity.
    pub fn is_lack_of_capacity(&self) -> CapacityResult<bool> {
        self.cell_output
            .is_lack_of_capacity(Capacity::bytes(self.data_bytes as usize)?)
    }
}

/// Cell status in the chain.
#[derive(PartialEq, Debug, Eq, Clone)]
pub enum CellStatus {
    /// Cell exists and has not been spent.
    Live(CellMeta),
    /// Cell exists and has been spent.
    Dead,
    /// Cell is out of index.
    Unknown,
}

impl CellStatus {
    /// Creates a live cell status.
    pub fn live_cell(cell_meta: CellMeta) -> CellStatus {
        CellStatus::Live(cell_meta)
    }

    /// Returns true if the cell is live.
    pub fn is_live(&self) -> bool {
        matches!(*self, CellStatus::Live(_))
    }

    /// Returns true if the cell is dead (spent).
    pub fn is_dead(&self) -> bool {
        self == &CellStatus::Dead
    }

    /// Returns true if the status is a Unknown value.
    pub fn is_unknown(&self) -> bool {
        self == &CellStatus::Unknown
    }
}

/// Transaction with resolved input cells.
#[derive(Debug, Clone, Eq)]
pub struct ResolvedTransaction {
    /// The transaction view.
    pub transaction: TransactionView,
    /// Resolved cell dependencies.
    pub resolved_cell_deps: Vec<CellMeta>,
    /// Resolved input cells.
    pub resolved_inputs: Vec<CellMeta>,
    /// Resolved dependency group cells.
    pub resolved_dep_groups: Vec<CellMeta>,
}

impl Hash for ResolvedTransaction {
    fn hash<H: Hasher>(&self, state: &mut H) {
        Hash::hash(&self.transaction, state);
    }
}

impl PartialEq for ResolvedTransaction {
    fn eq(&self, other: &ResolvedTransaction) -> bool {
        self.transaction == other.transaction
    }
}

impl ResolvedTransaction {
    /// Construct `ResolvedTransaction` from `TransactionView` without actually performing resolve
    pub fn dummy_resolve(tx: TransactionView) -> Self {
        // skip resolve input of cellbase
        // keep consistent with resolve_transaction
        let resolved_inputs = if !tx.is_cellbase() {
            tx.inputs()
                .into_iter()
                .map(|i| {
                    CellMetaBuilder::default()
                        .out_point(i.previous_output())
                        .build()
                })
                .collect()
        } else {
            vec![]
        };
        ResolvedTransaction {
            resolved_inputs,
            resolved_cell_deps: tx
                .cell_deps()
                .into_iter()
                .filter_map(|dep| {
                    if dep.dep_type() == DepType::Code.into() {
                        Some(
                            CellMetaBuilder::default()
                                .out_point(dep.out_point())
                                .build(),
                        )
                    } else {
                        None
                    }
                })
                .collect(),
            resolved_dep_groups: tx
                .cell_deps()
                .into_iter()
                .filter_map(|dep| {
                    if dep.dep_type() == DepType::DepGroup.into() {
                        Some(
                            CellMetaBuilder::default()
                                .out_point(dep.out_point())
                                .build(),
                        )
                    } else {
                        None
                    }
                })
                .collect(),
            transaction: tx,
        }
    }

    /// Returns true if this is a cellbase transaction (has no inputs).
    // cellbase will be resolved with empty input cells, we can use low cost check here:
    pub fn is_cellbase(&self) -> bool {
        self.resolved_inputs.is_empty()
    }

    /// Returns the total capacity of all inputs.
    pub fn inputs_capacity(&self) -> CapacityResult<Capacity> {
        self.resolved_inputs
            .iter()
            .map(CellMeta::capacity)
            .try_fold(Capacity::zero(), Capacity::safe_add)
    }

    /// Returns the total capacity of all outputs.
    pub fn outputs_capacity(&self) -> CapacityResult<Capacity> {
        self.transaction.outputs_capacity()
    }

    /// Returns the conserved native transaction fee, rejecting value creation.
    pub fn transaction_fee(&self) -> CapacityResult<Capacity> {
        self.inputs_capacity()?.safe_sub(self.outputs_capacity()?)
    }

    /// Returns an iterator over all dependency outpoints after expanding all cell groups.
    pub fn related_dep_out_points(&self) -> impl Iterator<Item = &OutPoint> {
        self.resolved_cell_deps
            .iter()
            .map(|d| &d.out_point)
            .chain(self.resolved_dep_groups.iter().map(|d| &d.out_point))
    }

    /// Check if all inputs and deps are still valid
    pub fn check<CC: CellChecker, HC: HeaderChecker, S: BuildHasher>(
        &self,
        seen_inputs: &mut HashSet<OutPoint, S>,
        cell_checker: &CC,
        header_checker: &HC,
    ) -> Result<(), OutPointError> {
        let mut checked_cells: HashSet<OutPoint> = HashSet::new();
        let mut check_cell = |out_point: &OutPoint| -> Result<(), OutPointError> {
            if seen_inputs.contains(out_point) {
                return Err(OutPointError::Dead(out_point.clone()));
            }

            if checked_cells.contains(out_point) {
                return Ok(());
            }

            match cell_checker.is_live(out_point) {
                Some(true) => {
                    checked_cells.insert(out_point.clone());
                    Ok(())
                }
                Some(false) => Err(OutPointError::Dead(out_point.clone())),
                None => Err(OutPointError::Unknown(out_point.clone())),
            }
        };

        // // check input
        for cell_meta in &self.resolved_inputs {
            check_cell(&cell_meta.out_point)?;
        }

        for cell_meta in self
            .resolved_cell_deps
            .iter()
            .chain(self.resolved_dep_groups.iter())
        {
            check_cell(&cell_meta.out_point)?;
        }

        for block_hash in self.transaction.header_deps_iter() {
            header_checker.check_valid(&block_hash)?
        }

        seen_inputs.extend(self.resolved_inputs.iter().map(|i| &i.out_point).cloned());

        Ok(())
    }
}

/// Trait for check cell status
pub trait CellChecker {
    /// Returns true if the cell is live corresponding to specified out_point.
    fn is_live(&self, out_point: &OutPoint) -> Option<bool>;
}

/// Overlay cell checker wrapper
pub struct OverlayCellChecker<'a, A, B> {
    overlay: &'a A,
    cell_checker: &'a B,
}

impl<'a, A, B> OverlayCellChecker<'a, A, B>
where
    A: CellChecker,
    B: CellChecker,
{
    /// Construct new OverlayCellChecker
    pub fn new(overlay: &'a A, cell_checker: &'a B) -> Self {
        Self {
            overlay,
            cell_checker,
        }
    }
}

impl<'a, A, B> CellChecker for OverlayCellChecker<'a, A, B>
where
    A: CellChecker,
    B: CellChecker,
{
    fn is_live(&self, out_point: &OutPoint) -> Option<bool> {
        self.overlay
            .is_live(out_point)
            .or_else(|| self.cell_checker.is_live(out_point))
    }
}

/// Trait for providing access to cells.
pub trait CellProvider {
    /// Returns the cell status for the given outpoint.
    ///
    /// If `eager_load` is true, cell data should be loaded immediately.
    fn cell(&self, out_point: &OutPoint, eager_load: bool) -> CellStatus;
}

/// Cell provider that overlays one provider on top of another.
///
/// Checks the overlay provider first, and falls back to the base provider.
pub struct OverlayCellProvider<'a, A, B> {
    overlay: &'a A,
    cell_provider: &'a B,
}

impl<'a, A, B> OverlayCellProvider<'a, A, B>
where
    A: CellProvider,
    B: CellProvider,
{
    /// Creates a new overlay cell provider.
    pub fn new(overlay: &'a A, cell_provider: &'a B) -> Self {
        Self {
            overlay,
            cell_provider,
        }
    }
}

impl<'a, A, B> CellProvider for OverlayCellProvider<'a, A, B>
where
    A: CellProvider,
    B: CellProvider,
{
    fn cell(&self, out_point: &OutPoint, eager_load: bool) -> CellStatus {
        match self.overlay.cell(out_point, eager_load) {
            CellStatus::Live(cell_meta) => CellStatus::Live(cell_meta),
            CellStatus::Dead => CellStatus::Dead,
            CellStatus::Unknown => self.cell_provider.cell(out_point, eager_load),
        }
    }
}

/// Cell provider for cells within a block.
///
/// Provides cells from transactions within a single block.
pub struct BlockCellProvider<'a> {
    output_indices: HashMap<Byte32, usize>,
    block: &'a BlockView,
}

// Transactions are expected to be sorted within a block,
// Transactions have to appear after any transactions upon which they depend
impl<'a> BlockCellProvider<'a> {
    /// Creates a new block cell provider from the given block.
    pub fn new(block: &'a BlockView) -> Result<Self, Error> {
        let output_indices: HashMap<Byte32, usize> = block
            .transactions()
            .iter()
            .enumerate()
            .map(|(idx, tx)| (tx.hash(), idx))
            .collect();

        for (idx, tx) in block.transactions().iter().enumerate() {
            for dep in tx.cell_deps_iter() {
                if let Some(output_idx) = output_indices.get(&dep.out_point().tx_hash())
                    && *output_idx >= idx
                {
                    return Err(OutPointError::OutOfOrder(dep.out_point()).into());
                }
            }
            for out_point in tx.input_pts_iter() {
                if let Some(output_idx) = output_indices.get(&out_point.tx_hash())
                    && *output_idx >= idx
                {
                    return Err(OutPointError::OutOfOrder(out_point).into());
                }
            }
        }

        Ok(Self {
            output_indices,
            block,
        })
    }
}

impl<'a> CellProvider for BlockCellProvider<'a> {
    fn cell(&self, out_point: &OutPoint, _eager_load: bool) -> CellStatus {
        self.output_indices
            .get(&out_point.tx_hash())
            .and_then(|i| {
                let transaction = self.block.transaction(*i).should_be_ok();
                let j: usize = out_point.index().into();
                self.block.output(*i, j).map(|output| {
                    let data = transaction
                        .outputs_data()
                        .get(j)
                        .expect("must exists")
                        .raw_data();
                    let data_hash = CellOutput::calc_data_hash(&data);
                    let header = self.block.header();
                    CellStatus::live_cell(CellMeta {
                        cell_output: output,
                        out_point: out_point.clone(),
                        transaction_info: Some(TransactionInfo {
                            block_number: header.number(),
                            block_epoch: header.epoch(),
                            block_hash: self.block.hash(),
                            index: *i,
                        }),
                        data_bytes: data.len() as u64,
                        mem_cell_data: Some(data),
                        mem_cell_data_hash: Some(data_hash), // make sure load_cell_data_hash works within block
                    })
                })
            })
            .unwrap_or(CellStatus::Unknown)
    }
}

/// Cell checker for txs chain
#[derive(Default)]
pub struct TransactionsChecker {
    inner: HashMap<Byte32, CellOutputVec>,
}

impl TransactionsChecker {
    /// Construct new TransactionsChecker
    pub fn new<'a>(txs: impl Iterator<Item = &'a TransactionView>) -> Self {
        let inner = txs.map(|tx| (tx.hash(), tx.outputs())).collect();
        Self { inner }
    }

    /// append new transaction
    pub fn insert(&mut self, tx: &TransactionView) {
        self.inner.insert(tx.hash(), tx.outputs());
    }
}

impl CellChecker for TransactionsChecker {
    fn is_live(&self, out_point: &OutPoint) -> Option<bool> {
        self.inner
            .get(&out_point.tx_hash())
            .and_then(|outputs| outputs.get(out_point.index().into()).map(|_| true))
    }
}

/// Cell provider for a collection of transactions.
#[derive(Default)]
pub struct TransactionsProvider<'a> {
    transactions: HashMap<Byte32, &'a TransactionView>,
}

impl<'a> TransactionsProvider<'a> {
    /// Creates a new transactions provider from an iterator of transactions.
    pub fn new(transactions: impl Iterator<Item = &'a TransactionView>) -> Self {
        let transactions = transactions.map(|tx| (tx.hash(), tx)).collect();
        Self { transactions }
    }

    /// Inserts a transaction into the provider.
    pub fn insert(&mut self, transaction: &'a TransactionView) {
        self.transactions.insert(transaction.hash(), transaction);
    }
}

impl<'a> CellProvider for TransactionsProvider<'a> {
    fn cell(&self, out_point: &OutPoint, _eager_load: bool) -> CellStatus {
        match self.transactions.get(&out_point.tx_hash()) {
            Some(tx) => tx
                .outputs()
                .get(out_point.index().into())
                .map(|cell| {
                    let data = tx
                        .outputs_data()
                        .get(out_point.index().into())
                        .expect("output data")
                        .raw_data();
                    let cell_meta = CellMetaBuilder::from_cell_output(cell, data)
                        .out_point(out_point.to_owned())
                        .build();
                    CellStatus::live_cell(cell_meta)
                })
                .unwrap_or(CellStatus::Unknown),
            None => CellStatus::Unknown,
        }
    }
}

/// Trait for checking if headers are in the main chain.
pub trait HeaderChecker {
    /// Check if header in main chain
    fn check_valid(&self, block_hash: &Byte32) -> Result<(), OutPointError>;
}

/// Gather all cell dep out points and resolved dep group out points
pub fn get_related_dep_out_points<F: Fn(&OutPoint) -> Option<Bytes>>(
    tx: &TransactionView,
    get_cell_data: F,
) -> Result<Vec<OutPoint>, String> {
    tx.cell_deps_iter().try_fold(
        Vec::with_capacity(tx.cell_deps().len()),
        |mut out_points, dep| {
            let out_point = dep.out_point();
            if dep.dep_type() == DepType::DepGroup.into() {
                let data = get_cell_data(&out_point)
                    .ok_or_else(|| String::from("Can not get cell data"))?;
                let sub_out_points =
                    parse_dep_group_data(&data).map_err(|err| format!("Invalid data: {err}"))?;
                out_points.extend(sub_out_points);
            }
            out_points.push(out_point);
            Ok(out_points)
        },
    )
}

fn parse_dep_group_data(slice: &[u8]) -> Result<OutPointVec, String> {
    if slice.is_empty() {
        Err("data is empty".to_owned())
    } else {
        match OutPointVec::from_slice(slice) {
            Ok(v) => {
                if v.is_empty() {
                    Err("dep group is empty".to_owned())
                } else {
                    Ok(v)
                }
            }
            Err(err) => Err(err.to_string()),
        }
    }
}

/// Resolve all cell meta from db base on the transaction.
pub fn resolve_transaction<CP: CellProvider, HC: HeaderChecker, S: BuildHasher>(
    transaction: TransactionView,
    seen_inputs: &mut HashSet<OutPoint, S>,
    cell_provider: &CP,
    header_checker: &HC,
) -> Result<ResolvedTransaction, OutPointError> {
    let (mut resolved_inputs, mut resolved_cell_deps, mut resolved_dep_groups) = (
        Vec::with_capacity(transaction.inputs().len()),
        Vec::with_capacity(transaction.cell_deps().len()),
        Vec::new(),
    );
    let mut current_inputs = HashSet::new();

    let mut resolved_cells: HashMap<(OutPoint, bool), CellMeta> = HashMap::new();
    let mut resolve_cell =
        |out_point: &OutPoint, eager_load: bool| -> Result<CellMeta, OutPointError> {
            if seen_inputs.contains(out_point) {
                return Err(OutPointError::Dead(out_point.clone()));
            }

            match resolved_cells.entry((out_point.clone(), eager_load)) {
                Entry::Occupied(entry) => Ok(entry.get().clone()),
                Entry::Vacant(entry) => {
                    let cell_status = cell_provider.cell(out_point, eager_load);
                    match cell_status {
                        CellStatus::Dead => Err(OutPointError::Dead(out_point.clone())),
                        CellStatus::Unknown => Err(OutPointError::Unknown(out_point.clone())),
                        CellStatus::Live(cell_meta) => {
                            entry.insert(cell_meta.clone());
                            Ok(cell_meta)
                        }
                    }
                }
            }
        };

    // skip resolve input of cellbase
    if !transaction.is_cellbase() {
        for out_point in transaction.input_pts_iter() {
            if !current_inputs.insert(out_point.to_owned()) {
                return Err(OutPointError::Dead(out_point));
            }
            resolved_inputs.push(resolve_cell(&out_point, false)?);
        }
    }

    resolve_transaction_deps(
        &transaction,
        &mut resolve_cell,
        &mut resolved_cell_deps,
        &mut resolved_dep_groups,
    )?;

    for block_hash in transaction.header_deps_iter() {
        header_checker.check_valid(&block_hash)?;
    }

    seen_inputs.extend(current_inputs);
    Ok(ResolvedTransaction {
        transaction,
        resolved_inputs,
        resolved_cell_deps,
        resolved_dep_groups,
    })
}

fn resolve_transaction_deps<F: FnMut(&OutPoint, bool) -> Result<CellMeta, OutPointError>>(
    transaction: &TransactionView,
    cell_resolver: &mut F,
    resolved_cell_deps: &mut Vec<CellMeta>,
    resolved_dep_groups: &mut Vec<CellMeta>,
) -> Result<(), OutPointError> {
    // - If the dep expansion count of the transaction is not over the `MAX_DEP_EXPANSION_LIMIT`,
    //   it will always be accepted.
    // - If the dep expansion count of the transaction is over the `MAX_DEP_EXPANSION_LIMIT`, the
    //   behavior is as follow:
    //   | kryvon v2021 | yes |             reject the transaction              |
    let mut remaining_dep_slots = MAX_DEP_EXPANSION_LIMIT;
    for cell_dep in transaction.cell_deps_iter() {
        resolve_transaction_dep(
            &cell_dep,
            cell_resolver,
            resolved_cell_deps,
            resolved_dep_groups,
            false,
            &mut remaining_dep_slots,
        )?;
    }
    Ok(())
}

fn resolve_transaction_dep<F: FnMut(&OutPoint, bool) -> Result<CellMeta, OutPointError>>(
    cell_dep: &CellDep,
    cell_resolver: &mut F,
    resolved_cell_deps: &mut Vec<CellMeta>,
    resolved_dep_groups: &mut Vec<CellMeta>,
    eager_load: bool,
    remaining_dep_slots: &mut usize,
) -> Result<(), OutPointError> {
    if cell_dep.dep_type() == DepType::DepGroup.into() {
        let outpoint = cell_dep.out_point();
        let dep_group = cell_resolver(&outpoint, true)?;
        let data = dep_group
            .mem_cell_data
            .as_ref()
            .expect("Load cell meta must with data");
        let sub_out_points =
            parse_dep_group_data(data).map_err(|_| OutPointError::InvalidDepGroup(outpoint))?;

        *remaining_dep_slots = remaining_dep_slots
            .checked_sub(sub_out_points.len())
            .ok_or(OutPointError::OverMaxDepExpansionLimit)?;

        for sub_out_point in sub_out_points.into_iter() {
            resolved_cell_deps.push(cell_resolver(&sub_out_point, eager_load)?);
        }
        resolved_dep_groups.push(dep_group);
    } else {
        *remaining_dep_slots = remaining_dep_slots
            .checked_sub(1)
            .ok_or(OutPointError::OverMaxDepExpansionLimit)?;

        resolved_cell_deps.push(cell_resolver(&cell_dep.out_point(), eager_load)?);
    }
    Ok(())
}
