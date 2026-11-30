#[derive(Clone)]
pub struct RelayMessage(molecule::bytes::Bytes);
impl ::core::fmt::LowerHex for RelayMessage {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        use molecule::hex_string;
        if f.alternate() {
            write!(f, "0x")?;
        }
        write!(f, "{}", hex_string(self.as_slice()))
    }
}
impl ::core::fmt::Debug for RelayMessage {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{}({:#x})", Self::NAME, self)
    }
}
impl ::core::fmt::Display for RelayMessage {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{}(", Self::NAME)?;
        self.to_enum().display_inner(f)?;
        write!(f, ")")
    }
}
impl ::core::default::Default for RelayMessage {
    fn default() -> Self {
        let v = molecule::bytes::Bytes::from_static(&Self::DEFAULT_VALUE);
        RelayMessage::new_unchecked(v)
    }
}
impl RelayMessage {
    const DEFAULT_VALUE: [u8; 220] = [
        0, 0, 0, 0, 216, 0, 0, 0, 24, 0, 0, 0, 200, 0, 0, 0, 204, 0, 0, 0, 208, 0, 0, 0, 212, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ];
    pub const ITEMS_COUNT: usize = 8;
    pub fn item_id(&self) -> molecule::Number {
        molecule::unpack_number(self.as_slice())
    }
    pub fn to_enum(&self) -> RelayMessageUnion {
        let inner = self.0.slice(molecule::NUMBER_SIZE..);
        match self.item_id() {
            0 => CompactBlock::new_unchecked(inner).into(),
            1 => RelayTransactions::new_unchecked(inner).into(),
            2 => RelayTransactionHashes::new_unchecked(inner).into(),
            3 => GetRelayTransactions::new_unchecked(inner).into(),
            4 => GetBlockTransactions::new_unchecked(inner).into(),
            5 => BlockTransactions::new_unchecked(inner).into(),
            6 => GetBlockProposal::new_unchecked(inner).into(),
            7 => BlockProposal::new_unchecked(inner).into(),
            _ => panic!("{}: invalid data", Self::NAME),
        }
    }
    pub fn as_reader<'r>(&'r self) -> RelayMessageReader<'r> {
        RelayMessageReader::new_unchecked(self.as_slice())
    }
}
impl molecule::prelude::Entity for RelayMessage {
    type Builder = RelayMessageBuilder;
    const NAME: &'static str = "RelayMessage";
    fn new_unchecked(data: molecule::bytes::Bytes) -> Self {
        RelayMessage(data)
    }
    fn as_bytes(&self) -> molecule::bytes::Bytes {
        self.0.clone()
    }
    fn as_slice(&self) -> &[u8] {
        &self.0[..]
    }
    fn from_slice(slice: &[u8]) -> molecule::error::VerificationResult<Self> {
        RelayMessageReader::from_slice(slice).map(|reader| reader.to_entity())
    }
    fn from_compatible_slice(slice: &[u8]) -> molecule::error::VerificationResult<Self> {
        RelayMessageReader::from_compatible_slice(slice).map(|reader| reader.to_entity())
    }
    fn new_builder() -> Self::Builder {
        ::core::default::Default::default()
    }
    fn as_builder(self) -> Self::Builder {
        Self::new_builder().set(self.to_enum())
    }
}
#[derive(Clone, Copy)]
pub struct RelayMessageReader<'r>(&'r [u8]);
impl<'r> ::core::fmt::LowerHex for RelayMessageReader<'r> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        use molecule::hex_string;
        if f.alternate() {
            write!(f, "0x")?;
        }
        write!(f, "{}", hex_string(self.as_slice()))
    }
}
impl<'r> ::core::fmt::Debug for RelayMessageReader<'r> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{}({:#x})", Self::NAME, self)
    }
}
impl<'r> ::core::fmt::Display for RelayMessageReader<'r> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{}(", Self::NAME)?;
        self.to_enum().display_inner(f)?;
        write!(f, ")")
    }
}
impl<'r> RelayMessageReader<'r> {
    pub const ITEMS_COUNT: usize = 8;
    pub fn item_id(&self) -> molecule::Number {
        molecule::unpack_number(self.as_slice())
    }
    pub fn to_enum(&self) -> RelayMessageUnionReader<'r> {
        let inner = &self.as_slice()[molecule::NUMBER_SIZE..];
        match self.item_id() {
            0 => CompactBlockReader::new_unchecked(inner).into(),
            1 => RelayTransactionsReader::new_unchecked(inner).into(),
            2 => RelayTransactionHashesReader::new_unchecked(inner).into(),
            3 => GetRelayTransactionsReader::new_unchecked(inner).into(),
            4 => GetBlockTransactionsReader::new_unchecked(inner).into(),
            5 => BlockTransactionsReader::new_unchecked(inner).into(),
            6 => GetBlockProposalReader::new_unchecked(inner).into(),
            7 => BlockProposalReader::new_unchecked(inner).into(),
            _ => panic!("{}: invalid data", Self::NAME),
        }
    }
}
impl<'r> molecule::prelude::Reader<'r> for RelayMessageReader<'r> {
    type Entity = RelayMessage;
    const NAME: &'static str = "RelayMessageReader";
    fn to_entity(&self) -> Self::Entity {
        Self::Entity::new_unchecked(self.as_slice().to_owned().into())
    }
    fn new_unchecked(slice: &'r [u8]) -> Self {
        RelayMessageReader(slice)
    }
    fn as_slice(&self) -> &'r [u8] {
        self.0
    }
    fn verify(slice: &[u8], compatible: bool) -> molecule::error::VerificationResult<()> {
        use molecule::verification_error as ve;
        let slice_len = slice.len();
        if slice_len < molecule::NUMBER_SIZE {
            return ve!(Self, HeaderIsBroken, molecule::NUMBER_SIZE, slice_len);
        }
        let item_id = molecule::unpack_number(slice);
        let inner_slice = &slice[molecule::NUMBER_SIZE..];
        match item_id {
            0 => CompactBlockReader::verify(inner_slice, compatible),
            1 => RelayTransactionsReader::verify(inner_slice, compatible),
            2 => RelayTransactionHashesReader::verify(inner_slice, compatible),
            3 => GetRelayTransactionsReader::verify(inner_slice, compatible),
            4 => GetBlockTransactionsReader::verify(inner_slice, compatible),
            5 => BlockTransactionsReader::verify(inner_slice, compatible),
            6 => GetBlockProposalReader::verify(inner_slice, compatible),
            7 => BlockProposalReader::verify(inner_slice, compatible),
            _ => ve!(Self, UnknownItem, Self::ITEMS_COUNT, item_id),
        }?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default)]
pub struct RelayMessageBuilder(pub(crate) RelayMessageUnion);
impl RelayMessageBuilder {
    pub const ITEMS_COUNT: usize = 8;
    pub fn set<I>(mut self, v: I) -> Self
    where
        I: ::core::convert::Into<RelayMessageUnion>,
    {
        self.0 = v.into();
        self
    }
}
impl molecule::prelude::Builder for RelayMessageBuilder {
    type Entity = RelayMessage;
    const NAME: &'static str = "RelayMessageBuilder";
    fn expected_length(&self) -> usize {
        molecule::NUMBER_SIZE + self.0.as_slice().len()
    }
    fn write<W: molecule::io::Write>(&self, writer: &mut W) -> molecule::io::Result<()> {
        writer.write_all(&molecule::pack_number(self.0.item_id()))?;
        writer.write_all(self.0.as_slice())
    }
    fn build(&self) -> Self::Entity {
        let mut inner = Vec::with_capacity(self.expected_length());
        self.write(&mut inner)
            .unwrap_or_else(|_| panic!("{} build should be ok", Self::NAME));
        RelayMessage::new_unchecked(inner.into())
    }
}
#[derive(Debug, Clone)]
pub enum RelayMessageUnion {
    CompactBlock(CompactBlock),
    RelayTransactions(RelayTransactions),
    RelayTransactionHashes(RelayTransactionHashes),
    GetRelayTransactions(GetRelayTransactions),
    GetBlockTransactions(GetBlockTransactions),
    BlockTransactions(BlockTransactions),
    GetBlockProposal(GetBlockProposal),
    BlockProposal(BlockProposal),
}
#[derive(Debug, Clone, Copy)]
pub enum RelayMessageUnionReader<'r> {
    CompactBlock(CompactBlockReader<'r>),
    RelayTransactions(RelayTransactionsReader<'r>),
    RelayTransactionHashes(RelayTransactionHashesReader<'r>),
    GetRelayTransactions(GetRelayTransactionsReader<'r>),
    GetBlockTransactions(GetBlockTransactionsReader<'r>),
    BlockTransactions(BlockTransactionsReader<'r>),
    GetBlockProposal(GetBlockProposalReader<'r>),
    BlockProposal(BlockProposalReader<'r>),
}
impl ::core::default::Default for RelayMessageUnion {
    fn default() -> Self {
        RelayMessageUnion::CompactBlock(::core::default::Default::default())
    }
}
impl ::core::fmt::Display for RelayMessageUnion {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            RelayMessageUnion::CompactBlock(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, CompactBlock::NAME, item)
            }
            RelayMessageUnion::RelayTransactions(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, RelayTransactions::NAME, item)
            }
            RelayMessageUnion::RelayTransactionHashes(ref item) => {
                write!(
                    f,
                    "{}::{}({})",
                    Self::NAME,
                    RelayTransactionHashes::NAME,
                    item
                )
            }
            RelayMessageUnion::GetRelayTransactions(ref item) => {
                write!(
                    f,
                    "{}::{}({})",
                    Self::NAME,
                    GetRelayTransactions::NAME,
                    item
                )
            }
            RelayMessageUnion::GetBlockTransactions(ref item) => {
                write!(
                    f,
                    "{}::{}({})",
                    Self::NAME,
                    GetBlockTransactions::NAME,
                    item
                )
            }
            RelayMessageUnion::BlockTransactions(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, BlockTransactions::NAME, item)
            }
            RelayMessageUnion::GetBlockProposal(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, GetBlockProposal::NAME, item)
            }
            RelayMessageUnion::BlockProposal(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, BlockProposal::NAME, item)
            }
        }
    }
}
impl<'r> ::core::fmt::Display for RelayMessageUnionReader<'r> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            RelayMessageUnionReader::CompactBlock(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, CompactBlock::NAME, item)
            }
            RelayMessageUnionReader::RelayTransactions(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, RelayTransactions::NAME, item)
            }
            RelayMessageUnionReader::RelayTransactionHashes(ref item) => {
                write!(
                    f,
                    "{}::{}({})",
                    Self::NAME,
                    RelayTransactionHashes::NAME,
                    item
                )
            }
            RelayMessageUnionReader::GetRelayTransactions(ref item) => {
                write!(
                    f,
                    "{}::{}({})",
                    Self::NAME,
                    GetRelayTransactions::NAME,
                    item
                )
            }
            RelayMessageUnionReader::GetBlockTransactions(ref item) => {
                write!(
                    f,
                    "{}::{}({})",
                    Self::NAME,
                    GetBlockTransactions::NAME,
                    item
                )
            }
            RelayMessageUnionReader::BlockTransactions(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, BlockTransactions::NAME, item)
            }
            RelayMessageUnionReader::GetBlockProposal(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, GetBlockProposal::NAME, item)
            }
            RelayMessageUnionReader::BlockProposal(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, BlockProposal::NAME, item)
            }
        }
    }
}
impl RelayMessageUnion {
    pub(crate) fn display_inner(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            RelayMessageUnion::CompactBlock(ref item) => write!(f, "{}", item),
            RelayMessageUnion::RelayTransactions(ref item) => write!(f, "{}", item),
            RelayMessageUnion::RelayTransactionHashes(ref item) => write!(f, "{}", item),
            RelayMessageUnion::GetRelayTransactions(ref item) => write!(f, "{}", item),
            RelayMessageUnion::GetBlockTransactions(ref item) => write!(f, "{}", item),
            RelayMessageUnion::BlockTransactions(ref item) => write!(f, "{}", item),
            RelayMessageUnion::GetBlockProposal(ref item) => write!(f, "{}", item),
            RelayMessageUnion::BlockProposal(ref item) => write!(f, "{}", item),
        }
    }
}
impl<'r> RelayMessageUnionReader<'r> {
    pub(crate) fn display_inner(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            RelayMessageUnionReader::CompactBlock(ref item) => write!(f, "{}", item),
            RelayMessageUnionReader::RelayTransactions(ref item) => write!(f, "{}", item),
            RelayMessageUnionReader::RelayTransactionHashes(ref item) => write!(f, "{}", item),
            RelayMessageUnionReader::GetRelayTransactions(ref item) => write!(f, "{}", item),
            RelayMessageUnionReader::GetBlockTransactions(ref item) => write!(f, "{}", item),
            RelayMessageUnionReader::BlockTransactions(ref item) => write!(f, "{}", item),
            RelayMessageUnionReader::GetBlockProposal(ref item) => write!(f, "{}", item),
            RelayMessageUnionReader::BlockProposal(ref item) => write!(f, "{}", item),
        }
    }
}
impl ::core::convert::From<CompactBlock> for RelayMessageUnion {
    fn from(item: CompactBlock) -> Self {
        RelayMessageUnion::CompactBlock(item)
    }
}
impl ::core::convert::From<RelayTransactions> for RelayMessageUnion {
    fn from(item: RelayTransactions) -> Self {
        RelayMessageUnion::RelayTransactions(item)
    }
}
impl ::core::convert::From<RelayTransactionHashes> for RelayMessageUnion {
    fn from(item: RelayTransactionHashes) -> Self {
        RelayMessageUnion::RelayTransactionHashes(item)
    }
}
impl ::core::convert::From<GetRelayTransactions> for RelayMessageUnion {
    fn from(item: GetRelayTransactions) -> Self {
        RelayMessageUnion::GetRelayTransactions(item)
    }
}
impl ::core::convert::From<GetBlockTransactions> for RelayMessageUnion {
    fn from(item: GetBlockTransactions) -> Self {
        RelayMessageUnion::GetBlockTransactions(item)
    }
}
impl ::core::convert::From<BlockTransactions> for RelayMessageUnion {
    fn from(item: BlockTransactions) -> Self {
        RelayMessageUnion::BlockTransactions(item)
    }
}
impl ::core::convert::From<GetBlockProposal> for RelayMessageUnion {
    fn from(item: GetBlockProposal) -> Self {
        RelayMessageUnion::GetBlockProposal(item)
    }
}
impl ::core::convert::From<BlockProposal> for RelayMessageUnion {
    fn from(item: BlockProposal) -> Self {
        RelayMessageUnion::BlockProposal(item)
    }
}
impl<'r> ::core::convert::From<CompactBlockReader<'r>> for RelayMessageUnionReader<'r> {
    fn from(item: CompactBlockReader<'r>) -> Self {
        RelayMessageUnionReader::CompactBlock(item)
    }
}
impl<'r> ::core::convert::From<RelayTransactionsReader<'r>> for RelayMessageUnionReader<'r> {
    fn from(item: RelayTransactionsReader<'r>) -> Self {
        RelayMessageUnionReader::RelayTransactions(item)
    }
}
impl<'r> ::core::convert::From<RelayTransactionHashesReader<'r>> for RelayMessageUnionReader<'r> {
    fn from(item: RelayTransactionHashesReader<'r>) -> Self {
        RelayMessageUnionReader::RelayTransactionHashes(item)
    }
}
impl<'r> ::core::convert::From<GetRelayTransactionsReader<'r>> for RelayMessageUnionReader<'r> {
    fn from(item: GetRelayTransactionsReader<'r>) -> Self {
        RelayMessageUnionReader::GetRelayTransactions(item)
    }
}
impl<'r> ::core::convert::From<GetBlockTransactionsReader<'r>> for RelayMessageUnionReader<'r> {
    fn from(item: GetBlockTransactionsReader<'r>) -> Self {
        RelayMessageUnionReader::GetBlockTransactions(item)
    }
}
impl<'r> ::core::convert::From<BlockTransactionsReader<'r>> for RelayMessageUnionReader<'r> {
    fn from(item: BlockTransactionsReader<'r>) -> Self {
        RelayMessageUnionReader::BlockTransactions(item)
    }
}
impl<'r> ::core::convert::From<GetBlockProposalReader<'r>> for RelayMessageUnionReader<'r> {
    fn from(item: GetBlockProposalReader<'r>) -> Self {
        RelayMessageUnionReader::GetBlockProposal(item)
    }
}
impl<'r> ::core::convert::From<BlockProposalReader<'r>> for RelayMessageUnionReader<'r> {
    fn from(item: BlockProposalReader<'r>) -> Self {
        RelayMessageUnionReader::BlockProposal(item)
    }
}
impl RelayMessageUnion {
    pub const NAME: &'static str = "RelayMessageUnion";
    pub fn as_bytes(&self) -> molecule::bytes::Bytes {
        match self {
            RelayMessageUnion::CompactBlock(item) => item.as_bytes(),
            RelayMessageUnion::RelayTransactions(item) => item.as_bytes(),
            RelayMessageUnion::RelayTransactionHashes(item) => item.as_bytes(),
            RelayMessageUnion::GetRelayTransactions(item) => item.as_bytes(),
            RelayMessageUnion::GetBlockTransactions(item) => item.as_bytes(),
            RelayMessageUnion::BlockTransactions(item) => item.as_bytes(),
            RelayMessageUnion::GetBlockProposal(item) => item.as_bytes(),
            RelayMessageUnion::BlockProposal(item) => item.as_bytes(),
        }
    }
    pub fn as_slice(&self) -> &[u8] {
        match self {
            RelayMessageUnion::CompactBlock(item) => item.as_slice(),
            RelayMessageUnion::RelayTransactions(item) => item.as_slice(),
            RelayMessageUnion::RelayTransactionHashes(item) => item.as_slice(),
            RelayMessageUnion::GetRelayTransactions(item) => item.as_slice(),
            RelayMessageUnion::GetBlockTransactions(item) => item.as_slice(),
            RelayMessageUnion::BlockTransactions(item) => item.as_slice(),
            RelayMessageUnion::GetBlockProposal(item) => item.as_slice(),
            RelayMessageUnion::BlockProposal(item) => item.as_slice(),
        }
    }
    pub fn item_id(&self) -> molecule::Number {
        match self {
            RelayMessageUnion::CompactBlock(_) => 0,
            RelayMessageUnion::RelayTransactions(_) => 1,
            RelayMessageUnion::RelayTransactionHashes(_) => 2,
            RelayMessageUnion::GetRelayTransactions(_) => 3,
            RelayMessageUnion::GetBlockTransactions(_) => 4,
            RelayMessageUnion::BlockTransactions(_) => 5,
            RelayMessageUnion::GetBlockProposal(_) => 6,
            RelayMessageUnion::BlockProposal(_) => 7,
        }
    }
    pub fn item_name(&self) -> &str {
        match self {
            RelayMessageUnion::CompactBlock(_) => "CompactBlock",
            RelayMessageUnion::RelayTransactions(_) => "RelayTransactions",
            RelayMessageUnion::RelayTransactionHashes(_) => "RelayTransactionHashes",
            RelayMessageUnion::GetRelayTransactions(_) => "GetRelayTransactions",
            RelayMessageUnion::GetBlockTransactions(_) => "GetBlockTransactions",
            RelayMessageUnion::BlockTransactions(_) => "BlockTransactions",
            RelayMessageUnion::GetBlockProposal(_) => "GetBlockProposal",
            RelayMessageUnion::BlockProposal(_) => "BlockProposal",
        }
    }
    pub fn as_reader<'r>(&'r self) -> RelayMessageUnionReader<'r> {
        match self {
            RelayMessageUnion::CompactBlock(item) => item.as_reader().into(),
            RelayMessageUnion::RelayTransactions(item) => item.as_reader().into(),
            RelayMessageUnion::RelayTransactionHashes(item) => item.as_reader().into(),
            RelayMessageUnion::GetRelayTransactions(item) => item.as_reader().into(),
            RelayMessageUnion::GetBlockTransactions(item) => item.as_reader().into(),
            RelayMessageUnion::BlockTransactions(item) => item.as_reader().into(),
            RelayMessageUnion::GetBlockProposal(item) => item.as_reader().into(),
            RelayMessageUnion::BlockProposal(item) => item.as_reader().into(),
        }
    }
}
impl<'r> RelayMessageUnionReader<'r> {
    pub const NAME: &'r str = "RelayMessageUnionReader";
    pub fn as_slice(&self) -> &'r [u8] {
        match self {
            RelayMessageUnionReader::CompactBlock(item) => item.as_slice(),
            RelayMessageUnionReader::RelayTransactions(item) => item.as_slice(),
            RelayMessageUnionReader::RelayTransactionHashes(item) => item.as_slice(),
            RelayMessageUnionReader::GetRelayTransactions(item) => item.as_slice(),
            RelayMessageUnionReader::GetBlockTransactions(item) => item.as_slice(),
            RelayMessageUnionReader::BlockTransactions(item) => item.as_slice(),
            RelayMessageUnionReader::GetBlockProposal(item) => item.as_slice(),
            RelayMessageUnionReader::BlockProposal(item) => item.as_slice(),
        }
    }
    pub fn item_id(&self) -> molecule::Number {
        match self {
            RelayMessageUnionReader::CompactBlock(_) => 0,
            RelayMessageUnionReader::RelayTransactions(_) => 1,
            RelayMessageUnionReader::RelayTransactionHashes(_) => 2,
            RelayMessageUnionReader::GetRelayTransactions(_) => 3,
            RelayMessageUnionReader::GetBlockTransactions(_) => 4,
            RelayMessageUnionReader::BlockTransactions(_) => 5,
            RelayMessageUnionReader::GetBlockProposal(_) => 6,
            RelayMessageUnionReader::BlockProposal(_) => 7,
        }
    }
    pub fn item_name(&self) -> &str {
        match self {
            RelayMessageUnionReader::CompactBlock(_) => "CompactBlock",
            RelayMessageUnionReader::RelayTransactions(_) => "RelayTransactions",
            RelayMessageUnionReader::RelayTransactionHashes(_) => "RelayTransactionHashes",
            RelayMessageUnionReader::GetRelayTransactions(_) => "GetRelayTransactions",
            RelayMessageUnionReader::GetBlockTransactions(_) => "GetBlockTransactions",
            RelayMessageUnionReader::BlockTransactions(_) => "BlockTransactions",
            RelayMessageUnionReader::GetBlockProposal(_) => "GetBlockProposal",
            RelayMessageUnionReader::BlockProposal(_) => "BlockProposal",
        }
    }
}
impl From<CompactBlock> for RelayMessage {
    fn from(value: CompactBlock) -> Self {
        Self::new_builder().set(value).build()
    }
}
impl From<RelayTransactions> for RelayMessage {
    fn from(value: RelayTransactions) -> Self {
        Self::new_builder().set(value).build()
    }
}
impl From<RelayTransactionHashes> for RelayMessage {
    fn from(value: RelayTransactionHashes) -> Self {
        Self::new_builder().set(value).build()
    }
}
impl From<GetRelayTransactions> for RelayMessage {
    fn from(value: GetRelayTransactions) -> Self {
        Self::new_builder().set(value).build()
    }
}
impl From<GetBlockTransactions> for RelayMessage {
    fn from(value: GetBlockTransactions) -> Self {
        Self::new_builder().set(value).build()
    }
}
impl From<BlockTransactions> for RelayMessage {
    fn from(value: BlockTransactions) -> Self {
        Self::new_builder().set(value).build()
    }
}
impl From<GetBlockProposal> for RelayMessage {
    fn from(value: GetBlockProposal) -> Self {
        Self::new_builder().set(value).build()
    }
}
impl From<BlockProposal> for RelayMessage {
    fn from(value: BlockProposal) -> Self {
        Self::new_builder().set(value).build()
    }
}
