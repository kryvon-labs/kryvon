#[derive(Clone)]
pub struct LightClientMessage(molecule::bytes::Bytes);
impl ::core::fmt::LowerHex for LightClientMessage {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        use molecule::hex_string;
        if f.alternate() {
            write!(f, "0x")?;
        }
        write!(f, "{}", hex_string(self.as_slice()))
    }
}
impl ::core::fmt::Debug for LightClientMessage {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{}({:#x})", Self::NAME, self)
    }
}
impl ::core::fmt::Display for LightClientMessage {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{}(", Self::NAME)?;
        self.to_enum().display_inner(f)?;
        write!(f, ")")
    }
}
impl ::core::default::Default for LightClientMessage {
    fn default() -> Self {
        let v = molecule::bytes::Bytes::from_static(&Self::DEFAULT_VALUE);
        LightClientMessage::new_unchecked(v)
    }
}
impl LightClientMessage {
    const DEFAULT_VALUE: [u8; 13] = [0, 0, 0, 0, 9, 0, 0, 0, 8, 0, 0, 0, 0];
    pub const ITEMS_COUNT: usize = 8;
    pub fn item_id(&self) -> molecule::Number {
        molecule::unpack_number(self.as_slice())
    }
    pub fn to_enum(&self) -> LightClientMessageUnion {
        let inner = self.0.slice(molecule::NUMBER_SIZE..);
        match self.item_id() {
            0 => GetLastState::new_unchecked(inner).into(),
            1 => SendLastState::new_unchecked(inner).into(),
            2 => GetLastStateProof::new_unchecked(inner).into(),
            3 => SendLastStateProof::new_unchecked(inner).into(),
            4 => GetBlocksProof::new_unchecked(inner).into(),
            5 => SendBlocksProof::new_unchecked(inner).into(),
            6 => GetTransactionsProof::new_unchecked(inner).into(),
            7 => SendTransactionsProof::new_unchecked(inner).into(),
            _ => panic!("{}: invalid data", Self::NAME),
        }
    }
    pub fn as_reader<'r>(&'r self) -> LightClientMessageReader<'r> {
        LightClientMessageReader::new_unchecked(self.as_slice())
    }
}
impl molecule::prelude::Entity for LightClientMessage {
    type Builder = LightClientMessageBuilder;
    const NAME: &'static str = "LightClientMessage";
    fn new_unchecked(data: molecule::bytes::Bytes) -> Self {
        LightClientMessage(data)
    }
    fn as_bytes(&self) -> molecule::bytes::Bytes {
        self.0.clone()
    }
    fn as_slice(&self) -> &[u8] {
        &self.0[..]
    }
    fn from_slice(slice: &[u8]) -> molecule::error::VerificationResult<Self> {
        LightClientMessageReader::from_slice(slice).map(|reader| reader.to_entity())
    }
    fn from_compatible_slice(slice: &[u8]) -> molecule::error::VerificationResult<Self> {
        LightClientMessageReader::from_compatible_slice(slice).map(|reader| reader.to_entity())
    }
    fn new_builder() -> Self::Builder {
        ::core::default::Default::default()
    }
    fn as_builder(self) -> Self::Builder {
        Self::new_builder().set(self.to_enum())
    }
}
#[derive(Clone, Copy)]
pub struct LightClientMessageReader<'r>(&'r [u8]);
impl<'r> ::core::fmt::LowerHex for LightClientMessageReader<'r> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        use molecule::hex_string;
        if f.alternate() {
            write!(f, "0x")?;
        }
        write!(f, "{}", hex_string(self.as_slice()))
    }
}
impl<'r> ::core::fmt::Debug for LightClientMessageReader<'r> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{}({:#x})", Self::NAME, self)
    }
}
impl<'r> ::core::fmt::Display for LightClientMessageReader<'r> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{}(", Self::NAME)?;
        self.to_enum().display_inner(f)?;
        write!(f, ")")
    }
}
impl<'r> LightClientMessageReader<'r> {
    pub const ITEMS_COUNT: usize = 8;
    pub fn item_id(&self) -> molecule::Number {
        molecule::unpack_number(self.as_slice())
    }
    pub fn to_enum(&self) -> LightClientMessageUnionReader<'r> {
        let inner = &self.as_slice()[molecule::NUMBER_SIZE..];
        match self.item_id() {
            0 => GetLastStateReader::new_unchecked(inner).into(),
            1 => SendLastStateReader::new_unchecked(inner).into(),
            2 => GetLastStateProofReader::new_unchecked(inner).into(),
            3 => SendLastStateProofReader::new_unchecked(inner).into(),
            4 => GetBlocksProofReader::new_unchecked(inner).into(),
            5 => SendBlocksProofReader::new_unchecked(inner).into(),
            6 => GetTransactionsProofReader::new_unchecked(inner).into(),
            7 => SendTransactionsProofReader::new_unchecked(inner).into(),
            _ => panic!("{}: invalid data", Self::NAME),
        }
    }
}
impl<'r> molecule::prelude::Reader<'r> for LightClientMessageReader<'r> {
    type Entity = LightClientMessage;
    const NAME: &'static str = "LightClientMessageReader";
    fn to_entity(&self) -> Self::Entity {
        Self::Entity::new_unchecked(self.as_slice().to_owned().into())
    }
    fn new_unchecked(slice: &'r [u8]) -> Self {
        LightClientMessageReader(slice)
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
            0 => GetLastStateReader::verify(inner_slice, compatible),
            1 => SendLastStateReader::verify(inner_slice, compatible),
            2 => GetLastStateProofReader::verify(inner_slice, compatible),
            3 => SendLastStateProofReader::verify(inner_slice, compatible),
            4 => GetBlocksProofReader::verify(inner_slice, compatible),
            5 => SendBlocksProofReader::verify(inner_slice, compatible),
            6 => GetTransactionsProofReader::verify(inner_slice, compatible),
            7 => SendTransactionsProofReader::verify(inner_slice, compatible),
            _ => ve!(Self, UnknownItem, Self::ITEMS_COUNT, item_id),
        }?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default)]
pub struct LightClientMessageBuilder(pub(crate) LightClientMessageUnion);
impl LightClientMessageBuilder {
    pub const ITEMS_COUNT: usize = 8;
    pub fn set<I>(mut self, v: I) -> Self
    where
        I: ::core::convert::Into<LightClientMessageUnion>,
    {
        self.0 = v.into();
        self
    }
}
impl molecule::prelude::Builder for LightClientMessageBuilder {
    type Entity = LightClientMessage;
    const NAME: &'static str = "LightClientMessageBuilder";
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
        LightClientMessage::new_unchecked(inner.into())
    }
}
#[derive(Debug, Clone)]
pub enum LightClientMessageUnion {
    GetLastState(GetLastState),
    SendLastState(SendLastState),
    GetLastStateProof(GetLastStateProof),
    SendLastStateProof(SendLastStateProof),
    GetBlocksProof(GetBlocksProof),
    SendBlocksProof(SendBlocksProof),
    GetTransactionsProof(GetTransactionsProof),
    SendTransactionsProof(SendTransactionsProof),
}
#[derive(Debug, Clone, Copy)]
pub enum LightClientMessageUnionReader<'r> {
    GetLastState(GetLastStateReader<'r>),
    SendLastState(SendLastStateReader<'r>),
    GetLastStateProof(GetLastStateProofReader<'r>),
    SendLastStateProof(SendLastStateProofReader<'r>),
    GetBlocksProof(GetBlocksProofReader<'r>),
    SendBlocksProof(SendBlocksProofReader<'r>),
    GetTransactionsProof(GetTransactionsProofReader<'r>),
    SendTransactionsProof(SendTransactionsProofReader<'r>),
}
impl ::core::default::Default for LightClientMessageUnion {
    fn default() -> Self {
        LightClientMessageUnion::GetLastState(::core::default::Default::default())
    }
}
impl ::core::fmt::Display for LightClientMessageUnion {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            LightClientMessageUnion::GetLastState(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, GetLastState::NAME, item)
            }
            LightClientMessageUnion::SendLastState(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, SendLastState::NAME, item)
            }
            LightClientMessageUnion::GetLastStateProof(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, GetLastStateProof::NAME, item)
            }
            LightClientMessageUnion::SendLastStateProof(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, SendLastStateProof::NAME, item)
            }
            LightClientMessageUnion::GetBlocksProof(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, GetBlocksProof::NAME, item)
            }
            LightClientMessageUnion::SendBlocksProof(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, SendBlocksProof::NAME, item)
            }
            LightClientMessageUnion::GetTransactionsProof(ref item) => {
                write!(
                    f,
                    "{}::{}({})",
                    Self::NAME,
                    GetTransactionsProof::NAME,
                    item
                )
            }
            LightClientMessageUnion::SendTransactionsProof(ref item) => {
                write!(
                    f,
                    "{}::{}({})",
                    Self::NAME,
                    SendTransactionsProof::NAME,
                    item
                )
            }
        }
    }
}
impl<'r> ::core::fmt::Display for LightClientMessageUnionReader<'r> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            LightClientMessageUnionReader::GetLastState(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, GetLastState::NAME, item)
            }
            LightClientMessageUnionReader::SendLastState(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, SendLastState::NAME, item)
            }
            LightClientMessageUnionReader::GetLastStateProof(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, GetLastStateProof::NAME, item)
            }
            LightClientMessageUnionReader::SendLastStateProof(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, SendLastStateProof::NAME, item)
            }
            LightClientMessageUnionReader::GetBlocksProof(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, GetBlocksProof::NAME, item)
            }
            LightClientMessageUnionReader::SendBlocksProof(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, SendBlocksProof::NAME, item)
            }
            LightClientMessageUnionReader::GetTransactionsProof(ref item) => {
                write!(
                    f,
                    "{}::{}({})",
                    Self::NAME,
                    GetTransactionsProof::NAME,
                    item
                )
            }
            LightClientMessageUnionReader::SendTransactionsProof(ref item) => {
                write!(
                    f,
                    "{}::{}({})",
                    Self::NAME,
                    SendTransactionsProof::NAME,
                    item
                )
            }
        }
    }
}
impl LightClientMessageUnion {
    pub(crate) fn display_inner(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            LightClientMessageUnion::GetLastState(ref item) => write!(f, "{}", item),
            LightClientMessageUnion::SendLastState(ref item) => write!(f, "{}", item),
            LightClientMessageUnion::GetLastStateProof(ref item) => write!(f, "{}", item),
            LightClientMessageUnion::SendLastStateProof(ref item) => write!(f, "{}", item),
            LightClientMessageUnion::GetBlocksProof(ref item) => write!(f, "{}", item),
            LightClientMessageUnion::SendBlocksProof(ref item) => write!(f, "{}", item),
            LightClientMessageUnion::GetTransactionsProof(ref item) => write!(f, "{}", item),
            LightClientMessageUnion::SendTransactionsProof(ref item) => write!(f, "{}", item),
        }
    }
}
impl<'r> LightClientMessageUnionReader<'r> {
    pub(crate) fn display_inner(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            LightClientMessageUnionReader::GetLastState(ref item) => write!(f, "{}", item),
            LightClientMessageUnionReader::SendLastState(ref item) => write!(f, "{}", item),
            LightClientMessageUnionReader::GetLastStateProof(ref item) => write!(f, "{}", item),
            LightClientMessageUnionReader::SendLastStateProof(ref item) => write!(f, "{}", item),
            LightClientMessageUnionReader::GetBlocksProof(ref item) => write!(f, "{}", item),
            LightClientMessageUnionReader::SendBlocksProof(ref item) => write!(f, "{}", item),
            LightClientMessageUnionReader::GetTransactionsProof(ref item) => write!(f, "{}", item),
            LightClientMessageUnionReader::SendTransactionsProof(ref item) => write!(f, "{}", item),
        }
    }
}
impl ::core::convert::From<GetLastState> for LightClientMessageUnion {
    fn from(item: GetLastState) -> Self {
        LightClientMessageUnion::GetLastState(item)
    }
}
impl ::core::convert::From<SendLastState> for LightClientMessageUnion {
    fn from(item: SendLastState) -> Self {
        LightClientMessageUnion::SendLastState(item)
    }
}
impl ::core::convert::From<GetLastStateProof> for LightClientMessageUnion {
    fn from(item: GetLastStateProof) -> Self {
        LightClientMessageUnion::GetLastStateProof(item)
    }
}
impl ::core::convert::From<SendLastStateProof> for LightClientMessageUnion {
    fn from(item: SendLastStateProof) -> Self {
        LightClientMessageUnion::SendLastStateProof(item)
    }
}
impl ::core::convert::From<GetBlocksProof> for LightClientMessageUnion {
    fn from(item: GetBlocksProof) -> Self {
        LightClientMessageUnion::GetBlocksProof(item)
    }
}
impl ::core::convert::From<SendBlocksProof> for LightClientMessageUnion {
    fn from(item: SendBlocksProof) -> Self {
        LightClientMessageUnion::SendBlocksProof(item)
    }
}
impl ::core::convert::From<GetTransactionsProof> for LightClientMessageUnion {
    fn from(item: GetTransactionsProof) -> Self {
        LightClientMessageUnion::GetTransactionsProof(item)
    }
}
impl ::core::convert::From<SendTransactionsProof> for LightClientMessageUnion {
    fn from(item: SendTransactionsProof) -> Self {
        LightClientMessageUnion::SendTransactionsProof(item)
    }
}
impl<'r> ::core::convert::From<GetLastStateReader<'r>> for LightClientMessageUnionReader<'r> {
    fn from(item: GetLastStateReader<'r>) -> Self {
        LightClientMessageUnionReader::GetLastState(item)
    }
}
impl<'r> ::core::convert::From<SendLastStateReader<'r>> for LightClientMessageUnionReader<'r> {
    fn from(item: SendLastStateReader<'r>) -> Self {
        LightClientMessageUnionReader::SendLastState(item)
    }
}
impl<'r> ::core::convert::From<GetLastStateProofReader<'r>> for LightClientMessageUnionReader<'r> {
    fn from(item: GetLastStateProofReader<'r>) -> Self {
        LightClientMessageUnionReader::GetLastStateProof(item)
    }
}
impl<'r> ::core::convert::From<SendLastStateProofReader<'r>> for LightClientMessageUnionReader<'r> {
    fn from(item: SendLastStateProofReader<'r>) -> Self {
        LightClientMessageUnionReader::SendLastStateProof(item)
    }
}
impl<'r> ::core::convert::From<GetBlocksProofReader<'r>> for LightClientMessageUnionReader<'r> {
    fn from(item: GetBlocksProofReader<'r>) -> Self {
        LightClientMessageUnionReader::GetBlocksProof(item)
    }
}
impl<'r> ::core::convert::From<SendBlocksProofReader<'r>> for LightClientMessageUnionReader<'r> {
    fn from(item: SendBlocksProofReader<'r>) -> Self {
        LightClientMessageUnionReader::SendBlocksProof(item)
    }
}
impl<'r> ::core::convert::From<GetTransactionsProofReader<'r>>
    for LightClientMessageUnionReader<'r>
{
    fn from(item: GetTransactionsProofReader<'r>) -> Self {
        LightClientMessageUnionReader::GetTransactionsProof(item)
    }
}
impl<'r> ::core::convert::From<SendTransactionsProofReader<'r>>
    for LightClientMessageUnionReader<'r>
{
    fn from(item: SendTransactionsProofReader<'r>) -> Self {
        LightClientMessageUnionReader::SendTransactionsProof(item)
    }
}
impl LightClientMessageUnion {
    pub const NAME: &'static str = "LightClientMessageUnion";
    pub fn as_bytes(&self) -> molecule::bytes::Bytes {
        match self {
            LightClientMessageUnion::GetLastState(item) => item.as_bytes(),
            LightClientMessageUnion::SendLastState(item) => item.as_bytes(),
            LightClientMessageUnion::GetLastStateProof(item) => item.as_bytes(),
            LightClientMessageUnion::SendLastStateProof(item) => item.as_bytes(),
            LightClientMessageUnion::GetBlocksProof(item) => item.as_bytes(),
            LightClientMessageUnion::SendBlocksProof(item) => item.as_bytes(),
            LightClientMessageUnion::GetTransactionsProof(item) => item.as_bytes(),
            LightClientMessageUnion::SendTransactionsProof(item) => item.as_bytes(),
        }
    }
    pub fn as_slice(&self) -> &[u8] {
        match self {
            LightClientMessageUnion::GetLastState(item) => item.as_slice(),
            LightClientMessageUnion::SendLastState(item) => item.as_slice(),
            LightClientMessageUnion::GetLastStateProof(item) => item.as_slice(),
            LightClientMessageUnion::SendLastStateProof(item) => item.as_slice(),
            LightClientMessageUnion::GetBlocksProof(item) => item.as_slice(),
            LightClientMessageUnion::SendBlocksProof(item) => item.as_slice(),
            LightClientMessageUnion::GetTransactionsProof(item) => item.as_slice(),
            LightClientMessageUnion::SendTransactionsProof(item) => item.as_slice(),
        }
    }
    pub fn item_id(&self) -> molecule::Number {
        match self {
            LightClientMessageUnion::GetLastState(_) => 0,
            LightClientMessageUnion::SendLastState(_) => 1,
            LightClientMessageUnion::GetLastStateProof(_) => 2,
            LightClientMessageUnion::SendLastStateProof(_) => 3,
            LightClientMessageUnion::GetBlocksProof(_) => 4,
            LightClientMessageUnion::SendBlocksProof(_) => 5,
            LightClientMessageUnion::GetTransactionsProof(_) => 6,
            LightClientMessageUnion::SendTransactionsProof(_) => 7,
        }
    }
    pub fn item_name(&self) -> &str {
        match self {
            LightClientMessageUnion::GetLastState(_) => "GetLastState",
            LightClientMessageUnion::SendLastState(_) => "SendLastState",
            LightClientMessageUnion::GetLastStateProof(_) => "GetLastStateProof",
            LightClientMessageUnion::SendLastStateProof(_) => "SendLastStateProof",
            LightClientMessageUnion::GetBlocksProof(_) => "GetBlocksProof",
            LightClientMessageUnion::SendBlocksProof(_) => "SendBlocksProof",
            LightClientMessageUnion::GetTransactionsProof(_) => "GetTransactionsProof",
            LightClientMessageUnion::SendTransactionsProof(_) => "SendTransactionsProof",
        }
    }
    pub fn as_reader<'r>(&'r self) -> LightClientMessageUnionReader<'r> {
        match self {
            LightClientMessageUnion::GetLastState(item) => item.as_reader().into(),
            LightClientMessageUnion::SendLastState(item) => item.as_reader().into(),
            LightClientMessageUnion::GetLastStateProof(item) => item.as_reader().into(),
            LightClientMessageUnion::SendLastStateProof(item) => item.as_reader().into(),
            LightClientMessageUnion::GetBlocksProof(item) => item.as_reader().into(),
            LightClientMessageUnion::SendBlocksProof(item) => item.as_reader().into(),
            LightClientMessageUnion::GetTransactionsProof(item) => item.as_reader().into(),
            LightClientMessageUnion::SendTransactionsProof(item) => item.as_reader().into(),
        }
    }
}
impl<'r> LightClientMessageUnionReader<'r> {
    pub const NAME: &'r str = "LightClientMessageUnionReader";
    pub fn as_slice(&self) -> &'r [u8] {
        match self {
            LightClientMessageUnionReader::GetLastState(item) => item.as_slice(),
            LightClientMessageUnionReader::SendLastState(item) => item.as_slice(),
            LightClientMessageUnionReader::GetLastStateProof(item) => item.as_slice(),
            LightClientMessageUnionReader::SendLastStateProof(item) => item.as_slice(),
            LightClientMessageUnionReader::GetBlocksProof(item) => item.as_slice(),
            LightClientMessageUnionReader::SendBlocksProof(item) => item.as_slice(),
            LightClientMessageUnionReader::GetTransactionsProof(item) => item.as_slice(),
            LightClientMessageUnionReader::SendTransactionsProof(item) => item.as_slice(),
        }
    }
    pub fn item_id(&self) -> molecule::Number {
        match self {
            LightClientMessageUnionReader::GetLastState(_) => 0,
            LightClientMessageUnionReader::SendLastState(_) => 1,
            LightClientMessageUnionReader::GetLastStateProof(_) => 2,
            LightClientMessageUnionReader::SendLastStateProof(_) => 3,
            LightClientMessageUnionReader::GetBlocksProof(_) => 4,
            LightClientMessageUnionReader::SendBlocksProof(_) => 5,
            LightClientMessageUnionReader::GetTransactionsProof(_) => 6,
            LightClientMessageUnionReader::SendTransactionsProof(_) => 7,
        }
    }
    pub fn item_name(&self) -> &str {
        match self {
            LightClientMessageUnionReader::GetLastState(_) => "GetLastState",
            LightClientMessageUnionReader::SendLastState(_) => "SendLastState",
            LightClientMessageUnionReader::GetLastStateProof(_) => "GetLastStateProof",
            LightClientMessageUnionReader::SendLastStateProof(_) => "SendLastStateProof",
            LightClientMessageUnionReader::GetBlocksProof(_) => "GetBlocksProof",
            LightClientMessageUnionReader::SendBlocksProof(_) => "SendBlocksProof",
            LightClientMessageUnionReader::GetTransactionsProof(_) => "GetTransactionsProof",
            LightClientMessageUnionReader::SendTransactionsProof(_) => "SendTransactionsProof",
        }
    }
}
impl From<GetLastState> for LightClientMessage {
    fn from(value: GetLastState) -> Self {
        Self::new_builder().set(value).build()
    }
}
impl From<SendLastState> for LightClientMessage {
    fn from(value: SendLastState) -> Self {
        Self::new_builder().set(value).build()
    }
}
impl From<GetLastStateProof> for LightClientMessage {
    fn from(value: GetLastStateProof) -> Self {
        Self::new_builder().set(value).build()
    }
}
impl From<SendLastStateProof> for LightClientMessage {
    fn from(value: SendLastStateProof) -> Self {
        Self::new_builder().set(value).build()
    }
}
impl From<GetBlocksProof> for LightClientMessage {
    fn from(value: GetBlocksProof) -> Self {
        Self::new_builder().set(value).build()
    }
}
impl From<SendBlocksProof> for LightClientMessage {
    fn from(value: SendBlocksProof) -> Self {
        Self::new_builder().set(value).build()
    }
}
impl From<GetTransactionsProof> for LightClientMessage {
    fn from(value: GetTransactionsProof) -> Self {
        Self::new_builder().set(value).build()
    }
}
impl From<SendTransactionsProof> for LightClientMessage {
    fn from(value: SendTransactionsProof) -> Self {
        Self::new_builder().set(value).build()
    }
}
