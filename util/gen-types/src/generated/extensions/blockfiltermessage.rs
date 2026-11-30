#[derive(Clone)]
pub struct BlockFilterMessage(molecule::bytes::Bytes);
impl ::core::fmt::LowerHex for BlockFilterMessage {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        use molecule::hex_string;
        if f.alternate() {
            write!(f, "0x")?;
        }
        write!(f, "{}", hex_string(self.as_slice()))
    }
}
impl ::core::fmt::Debug for BlockFilterMessage {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{}({:#x})", Self::NAME, self)
    }
}
impl ::core::fmt::Display for BlockFilterMessage {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{}(", Self::NAME)?;
        self.to_enum().display_inner(f)?;
        write!(f, ")")
    }
}
impl ::core::default::Default for BlockFilterMessage {
    fn default() -> Self {
        let v = molecule::bytes::Bytes::from_static(&Self::DEFAULT_VALUE);
        BlockFilterMessage::new_unchecked(v)
    }
}
impl BlockFilterMessage {
    const DEFAULT_VALUE: [u8; 12] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    pub const ITEMS_COUNT: usize = 6;
    pub fn item_id(&self) -> molecule::Number {
        molecule::unpack_number(self.as_slice())
    }
    pub fn to_enum(&self) -> BlockFilterMessageUnion {
        let inner = self.0.slice(molecule::NUMBER_SIZE..);
        match self.item_id() {
            0 => GetBlockFilters::new_unchecked(inner).into(),
            1 => BlockFilters::new_unchecked(inner).into(),
            2 => GetBlockFilterHashes::new_unchecked(inner).into(),
            3 => BlockFilterHashes::new_unchecked(inner).into(),
            4 => GetBlockFilterCheckPoints::new_unchecked(inner).into(),
            5 => BlockFilterCheckPoints::new_unchecked(inner).into(),
            _ => panic!("{}: invalid data", Self::NAME),
        }
    }
    pub fn as_reader<'r>(&'r self) -> BlockFilterMessageReader<'r> {
        BlockFilterMessageReader::new_unchecked(self.as_slice())
    }
}
impl molecule::prelude::Entity for BlockFilterMessage {
    type Builder = BlockFilterMessageBuilder;
    const NAME: &'static str = "BlockFilterMessage";
    fn new_unchecked(data: molecule::bytes::Bytes) -> Self {
        BlockFilterMessage(data)
    }
    fn as_bytes(&self) -> molecule::bytes::Bytes {
        self.0.clone()
    }
    fn as_slice(&self) -> &[u8] {
        &self.0[..]
    }
    fn from_slice(slice: &[u8]) -> molecule::error::VerificationResult<Self> {
        BlockFilterMessageReader::from_slice(slice).map(|reader| reader.to_entity())
    }
    fn from_compatible_slice(slice: &[u8]) -> molecule::error::VerificationResult<Self> {
        BlockFilterMessageReader::from_compatible_slice(slice).map(|reader| reader.to_entity())
    }
    fn new_builder() -> Self::Builder {
        ::core::default::Default::default()
    }
    fn as_builder(self) -> Self::Builder {
        Self::new_builder().set(self.to_enum())
    }
}
#[derive(Clone, Copy)]
pub struct BlockFilterMessageReader<'r>(&'r [u8]);
impl<'r> ::core::fmt::LowerHex for BlockFilterMessageReader<'r> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        use molecule::hex_string;
        if f.alternate() {
            write!(f, "0x")?;
        }
        write!(f, "{}", hex_string(self.as_slice()))
    }
}
impl<'r> ::core::fmt::Debug for BlockFilterMessageReader<'r> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{}({:#x})", Self::NAME, self)
    }
}
impl<'r> ::core::fmt::Display for BlockFilterMessageReader<'r> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{}(", Self::NAME)?;
        self.to_enum().display_inner(f)?;
        write!(f, ")")
    }
}
impl<'r> BlockFilterMessageReader<'r> {
    pub const ITEMS_COUNT: usize = 6;
    pub fn item_id(&self) -> molecule::Number {
        molecule::unpack_number(self.as_slice())
    }
    pub fn to_enum(&self) -> BlockFilterMessageUnionReader<'r> {
        let inner = &self.as_slice()[molecule::NUMBER_SIZE..];
        match self.item_id() {
            0 => GetBlockFiltersReader::new_unchecked(inner).into(),
            1 => BlockFiltersReader::new_unchecked(inner).into(),
            2 => GetBlockFilterHashesReader::new_unchecked(inner).into(),
            3 => BlockFilterHashesReader::new_unchecked(inner).into(),
            4 => GetBlockFilterCheckPointsReader::new_unchecked(inner).into(),
            5 => BlockFilterCheckPointsReader::new_unchecked(inner).into(),
            _ => panic!("{}: invalid data", Self::NAME),
        }
    }
}
impl<'r> molecule::prelude::Reader<'r> for BlockFilterMessageReader<'r> {
    type Entity = BlockFilterMessage;
    const NAME: &'static str = "BlockFilterMessageReader";
    fn to_entity(&self) -> Self::Entity {
        Self::Entity::new_unchecked(self.as_slice().to_owned().into())
    }
    fn new_unchecked(slice: &'r [u8]) -> Self {
        BlockFilterMessageReader(slice)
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
            0 => GetBlockFiltersReader::verify(inner_slice, compatible),
            1 => BlockFiltersReader::verify(inner_slice, compatible),
            2 => GetBlockFilterHashesReader::verify(inner_slice, compatible),
            3 => BlockFilterHashesReader::verify(inner_slice, compatible),
            4 => GetBlockFilterCheckPointsReader::verify(inner_slice, compatible),
            5 => BlockFilterCheckPointsReader::verify(inner_slice, compatible),
            _ => ve!(Self, UnknownItem, Self::ITEMS_COUNT, item_id),
        }?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default)]
pub struct BlockFilterMessageBuilder(pub(crate) BlockFilterMessageUnion);
impl BlockFilterMessageBuilder {
    pub const ITEMS_COUNT: usize = 6;
    pub fn set<I>(mut self, v: I) -> Self
    where
        I: ::core::convert::Into<BlockFilterMessageUnion>,
    {
        self.0 = v.into();
        self
    }
}
impl molecule::prelude::Builder for BlockFilterMessageBuilder {
    type Entity = BlockFilterMessage;
    const NAME: &'static str = "BlockFilterMessageBuilder";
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
        BlockFilterMessage::new_unchecked(inner.into())
    }
}
#[derive(Debug, Clone)]
pub enum BlockFilterMessageUnion {
    GetBlockFilters(GetBlockFilters),
    BlockFilters(BlockFilters),
    GetBlockFilterHashes(GetBlockFilterHashes),
    BlockFilterHashes(BlockFilterHashes),
    GetBlockFilterCheckPoints(GetBlockFilterCheckPoints),
    BlockFilterCheckPoints(BlockFilterCheckPoints),
}
#[derive(Debug, Clone, Copy)]
pub enum BlockFilterMessageUnionReader<'r> {
    GetBlockFilters(GetBlockFiltersReader<'r>),
    BlockFilters(BlockFiltersReader<'r>),
    GetBlockFilterHashes(GetBlockFilterHashesReader<'r>),
    BlockFilterHashes(BlockFilterHashesReader<'r>),
    GetBlockFilterCheckPoints(GetBlockFilterCheckPointsReader<'r>),
    BlockFilterCheckPoints(BlockFilterCheckPointsReader<'r>),
}
impl ::core::default::Default for BlockFilterMessageUnion {
    fn default() -> Self {
        BlockFilterMessageUnion::GetBlockFilters(::core::default::Default::default())
    }
}
impl ::core::fmt::Display for BlockFilterMessageUnion {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            BlockFilterMessageUnion::GetBlockFilters(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, GetBlockFilters::NAME, item)
            }
            BlockFilterMessageUnion::BlockFilters(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, BlockFilters::NAME, item)
            }
            BlockFilterMessageUnion::GetBlockFilterHashes(ref item) => {
                write!(
                    f,
                    "{}::{}({})",
                    Self::NAME,
                    GetBlockFilterHashes::NAME,
                    item
                )
            }
            BlockFilterMessageUnion::BlockFilterHashes(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, BlockFilterHashes::NAME, item)
            }
            BlockFilterMessageUnion::GetBlockFilterCheckPoints(ref item) => {
                write!(
                    f,
                    "{}::{}({})",
                    Self::NAME,
                    GetBlockFilterCheckPoints::NAME,
                    item
                )
            }
            BlockFilterMessageUnion::BlockFilterCheckPoints(ref item) => {
                write!(
                    f,
                    "{}::{}({})",
                    Self::NAME,
                    BlockFilterCheckPoints::NAME,
                    item
                )
            }
        }
    }
}
impl<'r> ::core::fmt::Display for BlockFilterMessageUnionReader<'r> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            BlockFilterMessageUnionReader::GetBlockFilters(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, GetBlockFilters::NAME, item)
            }
            BlockFilterMessageUnionReader::BlockFilters(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, BlockFilters::NAME, item)
            }
            BlockFilterMessageUnionReader::GetBlockFilterHashes(ref item) => {
                write!(
                    f,
                    "{}::{}({})",
                    Self::NAME,
                    GetBlockFilterHashes::NAME,
                    item
                )
            }
            BlockFilterMessageUnionReader::BlockFilterHashes(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, BlockFilterHashes::NAME, item)
            }
            BlockFilterMessageUnionReader::GetBlockFilterCheckPoints(ref item) => {
                write!(
                    f,
                    "{}::{}({})",
                    Self::NAME,
                    GetBlockFilterCheckPoints::NAME,
                    item
                )
            }
            BlockFilterMessageUnionReader::BlockFilterCheckPoints(ref item) => {
                write!(
                    f,
                    "{}::{}({})",
                    Self::NAME,
                    BlockFilterCheckPoints::NAME,
                    item
                )
            }
        }
    }
}
impl BlockFilterMessageUnion {
    pub(crate) fn display_inner(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            BlockFilterMessageUnion::GetBlockFilters(ref item) => write!(f, "{}", item),
            BlockFilterMessageUnion::BlockFilters(ref item) => write!(f, "{}", item),
            BlockFilterMessageUnion::GetBlockFilterHashes(ref item) => write!(f, "{}", item),
            BlockFilterMessageUnion::BlockFilterHashes(ref item) => write!(f, "{}", item),
            BlockFilterMessageUnion::GetBlockFilterCheckPoints(ref item) => write!(f, "{}", item),
            BlockFilterMessageUnion::BlockFilterCheckPoints(ref item) => write!(f, "{}", item),
        }
    }
}
impl<'r> BlockFilterMessageUnionReader<'r> {
    pub(crate) fn display_inner(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            BlockFilterMessageUnionReader::GetBlockFilters(ref item) => write!(f, "{}", item),
            BlockFilterMessageUnionReader::BlockFilters(ref item) => write!(f, "{}", item),
            BlockFilterMessageUnionReader::GetBlockFilterHashes(ref item) => write!(f, "{}", item),
            BlockFilterMessageUnionReader::BlockFilterHashes(ref item) => write!(f, "{}", item),
            BlockFilterMessageUnionReader::GetBlockFilterCheckPoints(ref item) => {
                write!(f, "{}", item)
            }
            BlockFilterMessageUnionReader::BlockFilterCheckPoints(ref item) => {
                write!(f, "{}", item)
            }
        }
    }
}
impl ::core::convert::From<GetBlockFilters> for BlockFilterMessageUnion {
    fn from(item: GetBlockFilters) -> Self {
        BlockFilterMessageUnion::GetBlockFilters(item)
    }
}
impl ::core::convert::From<BlockFilters> for BlockFilterMessageUnion {
    fn from(item: BlockFilters) -> Self {
        BlockFilterMessageUnion::BlockFilters(item)
    }
}
impl ::core::convert::From<GetBlockFilterHashes> for BlockFilterMessageUnion {
    fn from(item: GetBlockFilterHashes) -> Self {
        BlockFilterMessageUnion::GetBlockFilterHashes(item)
    }
}
impl ::core::convert::From<BlockFilterHashes> for BlockFilterMessageUnion {
    fn from(item: BlockFilterHashes) -> Self {
        BlockFilterMessageUnion::BlockFilterHashes(item)
    }
}
impl ::core::convert::From<GetBlockFilterCheckPoints> for BlockFilterMessageUnion {
    fn from(item: GetBlockFilterCheckPoints) -> Self {
        BlockFilterMessageUnion::GetBlockFilterCheckPoints(item)
    }
}
impl ::core::convert::From<BlockFilterCheckPoints> for BlockFilterMessageUnion {
    fn from(item: BlockFilterCheckPoints) -> Self {
        BlockFilterMessageUnion::BlockFilterCheckPoints(item)
    }
}
impl<'r> ::core::convert::From<GetBlockFiltersReader<'r>> for BlockFilterMessageUnionReader<'r> {
    fn from(item: GetBlockFiltersReader<'r>) -> Self {
        BlockFilterMessageUnionReader::GetBlockFilters(item)
    }
}
impl<'r> ::core::convert::From<BlockFiltersReader<'r>> for BlockFilterMessageUnionReader<'r> {
    fn from(item: BlockFiltersReader<'r>) -> Self {
        BlockFilterMessageUnionReader::BlockFilters(item)
    }
}
impl<'r> ::core::convert::From<GetBlockFilterHashesReader<'r>>
    for BlockFilterMessageUnionReader<'r>
{
    fn from(item: GetBlockFilterHashesReader<'r>) -> Self {
        BlockFilterMessageUnionReader::GetBlockFilterHashes(item)
    }
}
impl<'r> ::core::convert::From<BlockFilterHashesReader<'r>> for BlockFilterMessageUnionReader<'r> {
    fn from(item: BlockFilterHashesReader<'r>) -> Self {
        BlockFilterMessageUnionReader::BlockFilterHashes(item)
    }
}
impl<'r> ::core::convert::From<GetBlockFilterCheckPointsReader<'r>>
    for BlockFilterMessageUnionReader<'r>
{
    fn from(item: GetBlockFilterCheckPointsReader<'r>) -> Self {
        BlockFilterMessageUnionReader::GetBlockFilterCheckPoints(item)
    }
}
impl<'r> ::core::convert::From<BlockFilterCheckPointsReader<'r>>
    for BlockFilterMessageUnionReader<'r>
{
    fn from(item: BlockFilterCheckPointsReader<'r>) -> Self {
        BlockFilterMessageUnionReader::BlockFilterCheckPoints(item)
    }
}
impl BlockFilterMessageUnion {
    pub const NAME: &'static str = "BlockFilterMessageUnion";
    pub fn as_bytes(&self) -> molecule::bytes::Bytes {
        match self {
            BlockFilterMessageUnion::GetBlockFilters(item) => item.as_bytes(),
            BlockFilterMessageUnion::BlockFilters(item) => item.as_bytes(),
            BlockFilterMessageUnion::GetBlockFilterHashes(item) => item.as_bytes(),
            BlockFilterMessageUnion::BlockFilterHashes(item) => item.as_bytes(),
            BlockFilterMessageUnion::GetBlockFilterCheckPoints(item) => item.as_bytes(),
            BlockFilterMessageUnion::BlockFilterCheckPoints(item) => item.as_bytes(),
        }
    }
    pub fn as_slice(&self) -> &[u8] {
        match self {
            BlockFilterMessageUnion::GetBlockFilters(item) => item.as_slice(),
            BlockFilterMessageUnion::BlockFilters(item) => item.as_slice(),
            BlockFilterMessageUnion::GetBlockFilterHashes(item) => item.as_slice(),
            BlockFilterMessageUnion::BlockFilterHashes(item) => item.as_slice(),
            BlockFilterMessageUnion::GetBlockFilterCheckPoints(item) => item.as_slice(),
            BlockFilterMessageUnion::BlockFilterCheckPoints(item) => item.as_slice(),
        }
    }
    pub fn item_id(&self) -> molecule::Number {
        match self {
            BlockFilterMessageUnion::GetBlockFilters(_) => 0,
            BlockFilterMessageUnion::BlockFilters(_) => 1,
            BlockFilterMessageUnion::GetBlockFilterHashes(_) => 2,
            BlockFilterMessageUnion::BlockFilterHashes(_) => 3,
            BlockFilterMessageUnion::GetBlockFilterCheckPoints(_) => 4,
            BlockFilterMessageUnion::BlockFilterCheckPoints(_) => 5,
        }
    }
    pub fn item_name(&self) -> &str {
        match self {
            BlockFilterMessageUnion::GetBlockFilters(_) => "GetBlockFilters",
            BlockFilterMessageUnion::BlockFilters(_) => "BlockFilters",
            BlockFilterMessageUnion::GetBlockFilterHashes(_) => "GetBlockFilterHashes",
            BlockFilterMessageUnion::BlockFilterHashes(_) => "BlockFilterHashes",
            BlockFilterMessageUnion::GetBlockFilterCheckPoints(_) => "GetBlockFilterCheckPoints",
            BlockFilterMessageUnion::BlockFilterCheckPoints(_) => "BlockFilterCheckPoints",
        }
    }
    pub fn as_reader<'r>(&'r self) -> BlockFilterMessageUnionReader<'r> {
        match self {
            BlockFilterMessageUnion::GetBlockFilters(item) => item.as_reader().into(),
            BlockFilterMessageUnion::BlockFilters(item) => item.as_reader().into(),
            BlockFilterMessageUnion::GetBlockFilterHashes(item) => item.as_reader().into(),
            BlockFilterMessageUnion::BlockFilterHashes(item) => item.as_reader().into(),
            BlockFilterMessageUnion::GetBlockFilterCheckPoints(item) => item.as_reader().into(),
            BlockFilterMessageUnion::BlockFilterCheckPoints(item) => item.as_reader().into(),
        }
    }
}
impl<'r> BlockFilterMessageUnionReader<'r> {
    pub const NAME: &'r str = "BlockFilterMessageUnionReader";
    pub fn as_slice(&self) -> &'r [u8] {
        match self {
            BlockFilterMessageUnionReader::GetBlockFilters(item) => item.as_slice(),
            BlockFilterMessageUnionReader::BlockFilters(item) => item.as_slice(),
            BlockFilterMessageUnionReader::GetBlockFilterHashes(item) => item.as_slice(),
            BlockFilterMessageUnionReader::BlockFilterHashes(item) => item.as_slice(),
            BlockFilterMessageUnionReader::GetBlockFilterCheckPoints(item) => item.as_slice(),
            BlockFilterMessageUnionReader::BlockFilterCheckPoints(item) => item.as_slice(),
        }
    }
    pub fn item_id(&self) -> molecule::Number {
        match self {
            BlockFilterMessageUnionReader::GetBlockFilters(_) => 0,
            BlockFilterMessageUnionReader::BlockFilters(_) => 1,
            BlockFilterMessageUnionReader::GetBlockFilterHashes(_) => 2,
            BlockFilterMessageUnionReader::BlockFilterHashes(_) => 3,
            BlockFilterMessageUnionReader::GetBlockFilterCheckPoints(_) => 4,
            BlockFilterMessageUnionReader::BlockFilterCheckPoints(_) => 5,
        }
    }
    pub fn item_name(&self) -> &str {
        match self {
            BlockFilterMessageUnionReader::GetBlockFilters(_) => "GetBlockFilters",
            BlockFilterMessageUnionReader::BlockFilters(_) => "BlockFilters",
            BlockFilterMessageUnionReader::GetBlockFilterHashes(_) => "GetBlockFilterHashes",
            BlockFilterMessageUnionReader::BlockFilterHashes(_) => "BlockFilterHashes",
            BlockFilterMessageUnionReader::GetBlockFilterCheckPoints(_) => {
                "GetBlockFilterCheckPoints"
            }
            BlockFilterMessageUnionReader::BlockFilterCheckPoints(_) => "BlockFilterCheckPoints",
        }
    }
}
impl From<GetBlockFilters> for BlockFilterMessage {
    fn from(value: GetBlockFilters) -> Self {
        Self::new_builder().set(value).build()
    }
}
impl From<BlockFilters> for BlockFilterMessage {
    fn from(value: BlockFilters) -> Self {
        Self::new_builder().set(value).build()
    }
}
impl From<GetBlockFilterHashes> for BlockFilterMessage {
    fn from(value: GetBlockFilterHashes) -> Self {
        Self::new_builder().set(value).build()
    }
}
impl From<BlockFilterHashes> for BlockFilterMessage {
    fn from(value: BlockFilterHashes) -> Self {
        Self::new_builder().set(value).build()
    }
}
impl From<GetBlockFilterCheckPoints> for BlockFilterMessage {
    fn from(value: GetBlockFilterCheckPoints) -> Self {
        Self::new_builder().set(value).build()
    }
}
impl From<BlockFilterCheckPoints> for BlockFilterMessage {
    fn from(value: BlockFilterCheckPoints) -> Self {
        Self::new_builder().set(value).build()
    }
}
