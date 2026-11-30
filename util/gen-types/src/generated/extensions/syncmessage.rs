#[derive(Clone)]
pub struct SyncMessage(molecule::bytes::Bytes);
impl ::core::fmt::LowerHex for SyncMessage {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        use molecule::hex_string;
        if f.alternate() {
            write!(f, "0x")?;
        }
        write!(f, "{}", hex_string(self.as_slice()))
    }
}
impl ::core::fmt::Debug for SyncMessage {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{}({:#x})", Self::NAME, self)
    }
}
impl ::core::fmt::Display for SyncMessage {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{}(", Self::NAME)?;
        self.to_enum().display_inner(f)?;
        write!(f, ")")
    }
}
impl ::core::default::Default for SyncMessage {
    fn default() -> Self {
        let v = molecule::bytes::Bytes::from_static(&Self::DEFAULT_VALUE);
        SyncMessage::new_unchecked(v)
    }
}
impl SyncMessage {
    const DEFAULT_VALUE: [u8; 52] = [
        0, 0, 0, 0, 48, 0, 0, 0, 12, 0, 0, 0, 44, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ];
    pub const ITEMS_COUNT: usize = 5;
    pub fn item_id(&self) -> molecule::Number {
        molecule::unpack_number(self.as_slice())
    }
    pub fn to_enum(&self) -> SyncMessageUnion {
        let inner = self.0.slice(molecule::NUMBER_SIZE..);
        match self.item_id() {
            0 => GetHeaders::new_unchecked(inner).into(),
            1 => SendHeaders::new_unchecked(inner).into(),
            2 => GetBlocks::new_unchecked(inner).into(),
            3 => SendBlock::new_unchecked(inner).into(),
            8 => InIBD::new_unchecked(inner).into(),
            _ => panic!("{}: invalid data", Self::NAME),
        }
    }
    pub fn as_reader<'r>(&'r self) -> SyncMessageReader<'r> {
        SyncMessageReader::new_unchecked(self.as_slice())
    }
}
impl molecule::prelude::Entity for SyncMessage {
    type Builder = SyncMessageBuilder;
    const NAME: &'static str = "SyncMessage";
    fn new_unchecked(data: molecule::bytes::Bytes) -> Self {
        SyncMessage(data)
    }
    fn as_bytes(&self) -> molecule::bytes::Bytes {
        self.0.clone()
    }
    fn as_slice(&self) -> &[u8] {
        &self.0[..]
    }
    fn from_slice(slice: &[u8]) -> molecule::error::VerificationResult<Self> {
        SyncMessageReader::from_slice(slice).map(|reader| reader.to_entity())
    }
    fn from_compatible_slice(slice: &[u8]) -> molecule::error::VerificationResult<Self> {
        SyncMessageReader::from_compatible_slice(slice).map(|reader| reader.to_entity())
    }
    fn new_builder() -> Self::Builder {
        ::core::default::Default::default()
    }
    fn as_builder(self) -> Self::Builder {
        Self::new_builder().set(self.to_enum())
    }
}
#[derive(Clone, Copy)]
pub struct SyncMessageReader<'r>(&'r [u8]);
impl<'r> ::core::fmt::LowerHex for SyncMessageReader<'r> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        use molecule::hex_string;
        if f.alternate() {
            write!(f, "0x")?;
        }
        write!(f, "{}", hex_string(self.as_slice()))
    }
}
impl<'r> ::core::fmt::Debug for SyncMessageReader<'r> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{}({:#x})", Self::NAME, self)
    }
}
impl<'r> ::core::fmt::Display for SyncMessageReader<'r> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{}(", Self::NAME)?;
        self.to_enum().display_inner(f)?;
        write!(f, ")")
    }
}
impl<'r> SyncMessageReader<'r> {
    pub const ITEMS_COUNT: usize = 5;
    pub fn item_id(&self) -> molecule::Number {
        molecule::unpack_number(self.as_slice())
    }
    pub fn to_enum(&self) -> SyncMessageUnionReader<'r> {
        let inner = &self.as_slice()[molecule::NUMBER_SIZE..];
        match self.item_id() {
            0 => GetHeadersReader::new_unchecked(inner).into(),
            1 => SendHeadersReader::new_unchecked(inner).into(),
            2 => GetBlocksReader::new_unchecked(inner).into(),
            3 => SendBlockReader::new_unchecked(inner).into(),
            8 => InIBDReader::new_unchecked(inner).into(),
            _ => panic!("{}: invalid data", Self::NAME),
        }
    }
}
impl<'r> molecule::prelude::Reader<'r> for SyncMessageReader<'r> {
    type Entity = SyncMessage;
    const NAME: &'static str = "SyncMessageReader";
    fn to_entity(&self) -> Self::Entity {
        Self::Entity::new_unchecked(self.as_slice().to_owned().into())
    }
    fn new_unchecked(slice: &'r [u8]) -> Self {
        SyncMessageReader(slice)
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
            0 => GetHeadersReader::verify(inner_slice, compatible),
            1 => SendHeadersReader::verify(inner_slice, compatible),
            2 => GetBlocksReader::verify(inner_slice, compatible),
            3 => SendBlockReader::verify(inner_slice, compatible),
            8 => InIBDReader::verify(inner_slice, compatible),
            _ => ve!(Self, UnknownItem, Self::ITEMS_COUNT, item_id),
        }?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default)]
pub struct SyncMessageBuilder(pub(crate) SyncMessageUnion);
impl SyncMessageBuilder {
    pub const ITEMS_COUNT: usize = 5;
    pub fn set<I>(mut self, v: I) -> Self
    where
        I: ::core::convert::Into<SyncMessageUnion>,
    {
        self.0 = v.into();
        self
    }
}
impl molecule::prelude::Builder for SyncMessageBuilder {
    type Entity = SyncMessage;
    const NAME: &'static str = "SyncMessageBuilder";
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
        SyncMessage::new_unchecked(inner.into())
    }
}
#[derive(Debug, Clone)]
pub enum SyncMessageUnion {
    GetHeaders(GetHeaders),
    SendHeaders(SendHeaders),
    GetBlocks(GetBlocks),
    SendBlock(SendBlock),
    InIBD(InIBD),
}
#[derive(Debug, Clone, Copy)]
pub enum SyncMessageUnionReader<'r> {
    GetHeaders(GetHeadersReader<'r>),
    SendHeaders(SendHeadersReader<'r>),
    GetBlocks(GetBlocksReader<'r>),
    SendBlock(SendBlockReader<'r>),
    InIBD(InIBDReader<'r>),
}
impl ::core::default::Default for SyncMessageUnion {
    fn default() -> Self {
        SyncMessageUnion::GetHeaders(::core::default::Default::default())
    }
}
impl ::core::fmt::Display for SyncMessageUnion {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            SyncMessageUnion::GetHeaders(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, GetHeaders::NAME, item)
            }
            SyncMessageUnion::SendHeaders(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, SendHeaders::NAME, item)
            }
            SyncMessageUnion::GetBlocks(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, GetBlocks::NAME, item)
            }
            SyncMessageUnion::SendBlock(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, SendBlock::NAME, item)
            }
            SyncMessageUnion::InIBD(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, InIBD::NAME, item)
            }
        }
    }
}
impl<'r> ::core::fmt::Display for SyncMessageUnionReader<'r> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            SyncMessageUnionReader::GetHeaders(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, GetHeaders::NAME, item)
            }
            SyncMessageUnionReader::SendHeaders(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, SendHeaders::NAME, item)
            }
            SyncMessageUnionReader::GetBlocks(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, GetBlocks::NAME, item)
            }
            SyncMessageUnionReader::SendBlock(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, SendBlock::NAME, item)
            }
            SyncMessageUnionReader::InIBD(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, InIBD::NAME, item)
            }
        }
    }
}
impl SyncMessageUnion {
    pub(crate) fn display_inner(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            SyncMessageUnion::GetHeaders(ref item) => write!(f, "{}", item),
            SyncMessageUnion::SendHeaders(ref item) => write!(f, "{}", item),
            SyncMessageUnion::GetBlocks(ref item) => write!(f, "{}", item),
            SyncMessageUnion::SendBlock(ref item) => write!(f, "{}", item),
            SyncMessageUnion::InIBD(ref item) => write!(f, "{}", item),
        }
    }
}
impl<'r> SyncMessageUnionReader<'r> {
    pub(crate) fn display_inner(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            SyncMessageUnionReader::GetHeaders(ref item) => write!(f, "{}", item),
            SyncMessageUnionReader::SendHeaders(ref item) => write!(f, "{}", item),
            SyncMessageUnionReader::GetBlocks(ref item) => write!(f, "{}", item),
            SyncMessageUnionReader::SendBlock(ref item) => write!(f, "{}", item),
            SyncMessageUnionReader::InIBD(ref item) => write!(f, "{}", item),
        }
    }
}
impl ::core::convert::From<GetHeaders> for SyncMessageUnion {
    fn from(item: GetHeaders) -> Self {
        SyncMessageUnion::GetHeaders(item)
    }
}
impl ::core::convert::From<SendHeaders> for SyncMessageUnion {
    fn from(item: SendHeaders) -> Self {
        SyncMessageUnion::SendHeaders(item)
    }
}
impl ::core::convert::From<GetBlocks> for SyncMessageUnion {
    fn from(item: GetBlocks) -> Self {
        SyncMessageUnion::GetBlocks(item)
    }
}
impl ::core::convert::From<SendBlock> for SyncMessageUnion {
    fn from(item: SendBlock) -> Self {
        SyncMessageUnion::SendBlock(item)
    }
}
impl ::core::convert::From<InIBD> for SyncMessageUnion {
    fn from(item: InIBD) -> Self {
        SyncMessageUnion::InIBD(item)
    }
}
impl<'r> ::core::convert::From<GetHeadersReader<'r>> for SyncMessageUnionReader<'r> {
    fn from(item: GetHeadersReader<'r>) -> Self {
        SyncMessageUnionReader::GetHeaders(item)
    }
}
impl<'r> ::core::convert::From<SendHeadersReader<'r>> for SyncMessageUnionReader<'r> {
    fn from(item: SendHeadersReader<'r>) -> Self {
        SyncMessageUnionReader::SendHeaders(item)
    }
}
impl<'r> ::core::convert::From<GetBlocksReader<'r>> for SyncMessageUnionReader<'r> {
    fn from(item: GetBlocksReader<'r>) -> Self {
        SyncMessageUnionReader::GetBlocks(item)
    }
}
impl<'r> ::core::convert::From<SendBlockReader<'r>> for SyncMessageUnionReader<'r> {
    fn from(item: SendBlockReader<'r>) -> Self {
        SyncMessageUnionReader::SendBlock(item)
    }
}
impl<'r> ::core::convert::From<InIBDReader<'r>> for SyncMessageUnionReader<'r> {
    fn from(item: InIBDReader<'r>) -> Self {
        SyncMessageUnionReader::InIBD(item)
    }
}
impl SyncMessageUnion {
    pub const NAME: &'static str = "SyncMessageUnion";
    pub fn as_bytes(&self) -> molecule::bytes::Bytes {
        match self {
            SyncMessageUnion::GetHeaders(item) => item.as_bytes(),
            SyncMessageUnion::SendHeaders(item) => item.as_bytes(),
            SyncMessageUnion::GetBlocks(item) => item.as_bytes(),
            SyncMessageUnion::SendBlock(item) => item.as_bytes(),
            SyncMessageUnion::InIBD(item) => item.as_bytes(),
        }
    }
    pub fn as_slice(&self) -> &[u8] {
        match self {
            SyncMessageUnion::GetHeaders(item) => item.as_slice(),
            SyncMessageUnion::SendHeaders(item) => item.as_slice(),
            SyncMessageUnion::GetBlocks(item) => item.as_slice(),
            SyncMessageUnion::SendBlock(item) => item.as_slice(),
            SyncMessageUnion::InIBD(item) => item.as_slice(),
        }
    }
    pub fn item_id(&self) -> molecule::Number {
        match self {
            SyncMessageUnion::GetHeaders(_) => 0,
            SyncMessageUnion::SendHeaders(_) => 1,
            SyncMessageUnion::GetBlocks(_) => 2,
            SyncMessageUnion::SendBlock(_) => 3,
            SyncMessageUnion::InIBD(_) => 8,
        }
    }
    pub fn item_name(&self) -> &str {
        match self {
            SyncMessageUnion::GetHeaders(_) => "GetHeaders",
            SyncMessageUnion::SendHeaders(_) => "SendHeaders",
            SyncMessageUnion::GetBlocks(_) => "GetBlocks",
            SyncMessageUnion::SendBlock(_) => "SendBlock",
            SyncMessageUnion::InIBD(_) => "InIBD",
        }
    }
    pub fn as_reader<'r>(&'r self) -> SyncMessageUnionReader<'r> {
        match self {
            SyncMessageUnion::GetHeaders(item) => item.as_reader().into(),
            SyncMessageUnion::SendHeaders(item) => item.as_reader().into(),
            SyncMessageUnion::GetBlocks(item) => item.as_reader().into(),
            SyncMessageUnion::SendBlock(item) => item.as_reader().into(),
            SyncMessageUnion::InIBD(item) => item.as_reader().into(),
        }
    }
}
impl<'r> SyncMessageUnionReader<'r> {
    pub const NAME: &'r str = "SyncMessageUnionReader";
    pub fn as_slice(&self) -> &'r [u8] {
        match self {
            SyncMessageUnionReader::GetHeaders(item) => item.as_slice(),
            SyncMessageUnionReader::SendHeaders(item) => item.as_slice(),
            SyncMessageUnionReader::GetBlocks(item) => item.as_slice(),
            SyncMessageUnionReader::SendBlock(item) => item.as_slice(),
            SyncMessageUnionReader::InIBD(item) => item.as_slice(),
        }
    }
    pub fn item_id(&self) -> molecule::Number {
        match self {
            SyncMessageUnionReader::GetHeaders(_) => 0,
            SyncMessageUnionReader::SendHeaders(_) => 1,
            SyncMessageUnionReader::GetBlocks(_) => 2,
            SyncMessageUnionReader::SendBlock(_) => 3,
            SyncMessageUnionReader::InIBD(_) => 8,
        }
    }
    pub fn item_name(&self) -> &str {
        match self {
            SyncMessageUnionReader::GetHeaders(_) => "GetHeaders",
            SyncMessageUnionReader::SendHeaders(_) => "SendHeaders",
            SyncMessageUnionReader::GetBlocks(_) => "GetBlocks",
            SyncMessageUnionReader::SendBlock(_) => "SendBlock",
            SyncMessageUnionReader::InIBD(_) => "InIBD",
        }
    }
}
impl From<GetHeaders> for SyncMessage {
    fn from(value: GetHeaders) -> Self {
        Self::new_builder().set(value).build()
    }
}
impl From<SendHeaders> for SyncMessage {
    fn from(value: SendHeaders) -> Self {
        Self::new_builder().set(value).build()
    }
}
impl From<GetBlocks> for SyncMessage {
    fn from(value: GetBlocks) -> Self {
        Self::new_builder().set(value).build()
    }
}
impl From<SendBlock> for SyncMessage {
    fn from(value: SendBlock) -> Self {
        Self::new_builder().set(value).build()
    }
}
impl From<InIBD> for SyncMessage {
    fn from(value: InIBD) -> Self {
        Self::new_builder().set(value).build()
    }
}
