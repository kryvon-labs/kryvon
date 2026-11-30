#[derive(Clone)]
pub struct HolePunchingMessage(molecule::bytes::Bytes);
impl ::core::fmt::LowerHex for HolePunchingMessage {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        use molecule::hex_string;
        if f.alternate() {
            write!(f, "0x")?;
        }
        write!(f, "{}", hex_string(self.as_slice()))
    }
}
impl ::core::fmt::Debug for HolePunchingMessage {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{}({:#x})", Self::NAME, self)
    }
}
impl ::core::fmt::Display for HolePunchingMessage {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{}(", Self::NAME)?;
        self.to_enum().display_inner(f)?;
        write!(f, ")")
    }
}
impl ::core::default::Default for HolePunchingMessage {
    fn default() -> Self {
        let v = molecule::bytes::Bytes::from_static(&Self::DEFAULT_VALUE);
        HolePunchingMessage::new_unchecked(v)
    }
}
impl HolePunchingMessage {
    const DEFAULT_VALUE: [u8; 45] = [
        0, 0, 0, 0, 41, 0, 0, 0, 24, 0, 0, 0, 28, 0, 0, 0, 32, 0, 0, 0, 33, 0, 0, 0, 37, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 4, 0, 0, 0,
    ];
    pub const ITEMS_COUNT: usize = 3;
    pub fn item_id(&self) -> molecule::Number {
        molecule::unpack_number(self.as_slice())
    }
    pub fn to_enum(&self) -> HolePunchingMessageUnion {
        let inner = self.0.slice(molecule::NUMBER_SIZE..);
        match self.item_id() {
            0 => ConnectionRequest::new_unchecked(inner).into(),
            1 => ConnectionRequestDelivered::new_unchecked(inner).into(),
            2 => ConnectionSync::new_unchecked(inner).into(),
            _ => panic!("{}: invalid data", Self::NAME),
        }
    }
    pub fn as_reader<'r>(&'r self) -> HolePunchingMessageReader<'r> {
        HolePunchingMessageReader::new_unchecked(self.as_slice())
    }
}
impl molecule::prelude::Entity for HolePunchingMessage {
    type Builder = HolePunchingMessageBuilder;
    const NAME: &'static str = "HolePunchingMessage";
    fn new_unchecked(data: molecule::bytes::Bytes) -> Self {
        HolePunchingMessage(data)
    }
    fn as_bytes(&self) -> molecule::bytes::Bytes {
        self.0.clone()
    }
    fn as_slice(&self) -> &[u8] {
        &self.0[..]
    }
    fn from_slice(slice: &[u8]) -> molecule::error::VerificationResult<Self> {
        HolePunchingMessageReader::from_slice(slice).map(|reader| reader.to_entity())
    }
    fn from_compatible_slice(slice: &[u8]) -> molecule::error::VerificationResult<Self> {
        HolePunchingMessageReader::from_compatible_slice(slice).map(|reader| reader.to_entity())
    }
    fn new_builder() -> Self::Builder {
        ::core::default::Default::default()
    }
    fn as_builder(self) -> Self::Builder {
        Self::new_builder().set(self.to_enum())
    }
}
#[derive(Clone, Copy)]
pub struct HolePunchingMessageReader<'r>(&'r [u8]);
impl<'r> ::core::fmt::LowerHex for HolePunchingMessageReader<'r> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        use molecule::hex_string;
        if f.alternate() {
            write!(f, "0x")?;
        }
        write!(f, "{}", hex_string(self.as_slice()))
    }
}
impl<'r> ::core::fmt::Debug for HolePunchingMessageReader<'r> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{}({:#x})", Self::NAME, self)
    }
}
impl<'r> ::core::fmt::Display for HolePunchingMessageReader<'r> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{}(", Self::NAME)?;
        self.to_enum().display_inner(f)?;
        write!(f, ")")
    }
}
impl<'r> HolePunchingMessageReader<'r> {
    pub const ITEMS_COUNT: usize = 3;
    pub fn item_id(&self) -> molecule::Number {
        molecule::unpack_number(self.as_slice())
    }
    pub fn to_enum(&self) -> HolePunchingMessageUnionReader<'r> {
        let inner = &self.as_slice()[molecule::NUMBER_SIZE..];
        match self.item_id() {
            0 => ConnectionRequestReader::new_unchecked(inner).into(),
            1 => ConnectionRequestDeliveredReader::new_unchecked(inner).into(),
            2 => ConnectionSyncReader::new_unchecked(inner).into(),
            _ => panic!("{}: invalid data", Self::NAME),
        }
    }
}
impl<'r> molecule::prelude::Reader<'r> for HolePunchingMessageReader<'r> {
    type Entity = HolePunchingMessage;
    const NAME: &'static str = "HolePunchingMessageReader";
    fn to_entity(&self) -> Self::Entity {
        Self::Entity::new_unchecked(self.as_slice().to_owned().into())
    }
    fn new_unchecked(slice: &'r [u8]) -> Self {
        HolePunchingMessageReader(slice)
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
            0 => ConnectionRequestReader::verify(inner_slice, compatible),
            1 => ConnectionRequestDeliveredReader::verify(inner_slice, compatible),
            2 => ConnectionSyncReader::verify(inner_slice, compatible),
            _ => ve!(Self, UnknownItem, Self::ITEMS_COUNT, item_id),
        }?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default)]
pub struct HolePunchingMessageBuilder(pub(crate) HolePunchingMessageUnion);
impl HolePunchingMessageBuilder {
    pub const ITEMS_COUNT: usize = 3;
    pub fn set<I>(mut self, v: I) -> Self
    where
        I: ::core::convert::Into<HolePunchingMessageUnion>,
    {
        self.0 = v.into();
        self
    }
}
impl molecule::prelude::Builder for HolePunchingMessageBuilder {
    type Entity = HolePunchingMessage;
    const NAME: &'static str = "HolePunchingMessageBuilder";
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
        HolePunchingMessage::new_unchecked(inner.into())
    }
}
#[derive(Debug, Clone)]
pub enum HolePunchingMessageUnion {
    ConnectionRequest(ConnectionRequest),
    ConnectionRequestDelivered(ConnectionRequestDelivered),
    ConnectionSync(ConnectionSync),
}
#[derive(Debug, Clone, Copy)]
pub enum HolePunchingMessageUnionReader<'r> {
    ConnectionRequest(ConnectionRequestReader<'r>),
    ConnectionRequestDelivered(ConnectionRequestDeliveredReader<'r>),
    ConnectionSync(ConnectionSyncReader<'r>),
}
impl ::core::default::Default for HolePunchingMessageUnion {
    fn default() -> Self {
        HolePunchingMessageUnion::ConnectionRequest(::core::default::Default::default())
    }
}
impl ::core::fmt::Display for HolePunchingMessageUnion {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            HolePunchingMessageUnion::ConnectionRequest(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, ConnectionRequest::NAME, item)
            }
            HolePunchingMessageUnion::ConnectionRequestDelivered(ref item) => {
                write!(
                    f,
                    "{}::{}({})",
                    Self::NAME,
                    ConnectionRequestDelivered::NAME,
                    item
                )
            }
            HolePunchingMessageUnion::ConnectionSync(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, ConnectionSync::NAME, item)
            }
        }
    }
}
impl<'r> ::core::fmt::Display for HolePunchingMessageUnionReader<'r> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            HolePunchingMessageUnionReader::ConnectionRequest(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, ConnectionRequest::NAME, item)
            }
            HolePunchingMessageUnionReader::ConnectionRequestDelivered(ref item) => {
                write!(
                    f,
                    "{}::{}({})",
                    Self::NAME,
                    ConnectionRequestDelivered::NAME,
                    item
                )
            }
            HolePunchingMessageUnionReader::ConnectionSync(ref item) => {
                write!(f, "{}::{}({})", Self::NAME, ConnectionSync::NAME, item)
            }
        }
    }
}
impl HolePunchingMessageUnion {
    pub(crate) fn display_inner(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            HolePunchingMessageUnion::ConnectionRequest(ref item) => write!(f, "{}", item),
            HolePunchingMessageUnion::ConnectionRequestDelivered(ref item) => write!(f, "{}", item),
            HolePunchingMessageUnion::ConnectionSync(ref item) => write!(f, "{}", item),
        }
    }
}
impl<'r> HolePunchingMessageUnionReader<'r> {
    pub(crate) fn display_inner(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            HolePunchingMessageUnionReader::ConnectionRequest(ref item) => write!(f, "{}", item),
            HolePunchingMessageUnionReader::ConnectionRequestDelivered(ref item) => {
                write!(f, "{}", item)
            }
            HolePunchingMessageUnionReader::ConnectionSync(ref item) => write!(f, "{}", item),
        }
    }
}
impl ::core::convert::From<ConnectionRequest> for HolePunchingMessageUnion {
    fn from(item: ConnectionRequest) -> Self {
        HolePunchingMessageUnion::ConnectionRequest(item)
    }
}
impl ::core::convert::From<ConnectionRequestDelivered> for HolePunchingMessageUnion {
    fn from(item: ConnectionRequestDelivered) -> Self {
        HolePunchingMessageUnion::ConnectionRequestDelivered(item)
    }
}
impl ::core::convert::From<ConnectionSync> for HolePunchingMessageUnion {
    fn from(item: ConnectionSync) -> Self {
        HolePunchingMessageUnion::ConnectionSync(item)
    }
}
impl<'r> ::core::convert::From<ConnectionRequestReader<'r>> for HolePunchingMessageUnionReader<'r> {
    fn from(item: ConnectionRequestReader<'r>) -> Self {
        HolePunchingMessageUnionReader::ConnectionRequest(item)
    }
}
impl<'r> ::core::convert::From<ConnectionRequestDeliveredReader<'r>>
    for HolePunchingMessageUnionReader<'r>
{
    fn from(item: ConnectionRequestDeliveredReader<'r>) -> Self {
        HolePunchingMessageUnionReader::ConnectionRequestDelivered(item)
    }
}
impl<'r> ::core::convert::From<ConnectionSyncReader<'r>> for HolePunchingMessageUnionReader<'r> {
    fn from(item: ConnectionSyncReader<'r>) -> Self {
        HolePunchingMessageUnionReader::ConnectionSync(item)
    }
}
impl HolePunchingMessageUnion {
    pub const NAME: &'static str = "HolePunchingMessageUnion";
    pub fn as_bytes(&self) -> molecule::bytes::Bytes {
        match self {
            HolePunchingMessageUnion::ConnectionRequest(item) => item.as_bytes(),
            HolePunchingMessageUnion::ConnectionRequestDelivered(item) => item.as_bytes(),
            HolePunchingMessageUnion::ConnectionSync(item) => item.as_bytes(),
        }
    }
    pub fn as_slice(&self) -> &[u8] {
        match self {
            HolePunchingMessageUnion::ConnectionRequest(item) => item.as_slice(),
            HolePunchingMessageUnion::ConnectionRequestDelivered(item) => item.as_slice(),
            HolePunchingMessageUnion::ConnectionSync(item) => item.as_slice(),
        }
    }
    pub fn item_id(&self) -> molecule::Number {
        match self {
            HolePunchingMessageUnion::ConnectionRequest(_) => 0,
            HolePunchingMessageUnion::ConnectionRequestDelivered(_) => 1,
            HolePunchingMessageUnion::ConnectionSync(_) => 2,
        }
    }
    pub fn item_name(&self) -> &str {
        match self {
            HolePunchingMessageUnion::ConnectionRequest(_) => "ConnectionRequest",
            HolePunchingMessageUnion::ConnectionRequestDelivered(_) => "ConnectionRequestDelivered",
            HolePunchingMessageUnion::ConnectionSync(_) => "ConnectionSync",
        }
    }
    pub fn as_reader<'r>(&'r self) -> HolePunchingMessageUnionReader<'r> {
        match self {
            HolePunchingMessageUnion::ConnectionRequest(item) => item.as_reader().into(),
            HolePunchingMessageUnion::ConnectionRequestDelivered(item) => item.as_reader().into(),
            HolePunchingMessageUnion::ConnectionSync(item) => item.as_reader().into(),
        }
    }
}
impl<'r> HolePunchingMessageUnionReader<'r> {
    pub const NAME: &'r str = "HolePunchingMessageUnionReader";
    pub fn as_slice(&self) -> &'r [u8] {
        match self {
            HolePunchingMessageUnionReader::ConnectionRequest(item) => item.as_slice(),
            HolePunchingMessageUnionReader::ConnectionRequestDelivered(item) => item.as_slice(),
            HolePunchingMessageUnionReader::ConnectionSync(item) => item.as_slice(),
        }
    }
    pub fn item_id(&self) -> molecule::Number {
        match self {
            HolePunchingMessageUnionReader::ConnectionRequest(_) => 0,
            HolePunchingMessageUnionReader::ConnectionRequestDelivered(_) => 1,
            HolePunchingMessageUnionReader::ConnectionSync(_) => 2,
        }
    }
    pub fn item_name(&self) -> &str {
        match self {
            HolePunchingMessageUnionReader::ConnectionRequest(_) => "ConnectionRequest",
            HolePunchingMessageUnionReader::ConnectionRequestDelivered(_) => {
                "ConnectionRequestDelivered"
            }
            HolePunchingMessageUnionReader::ConnectionSync(_) => "ConnectionSync",
        }
    }
}
impl From<ConnectionRequest> for HolePunchingMessage {
    fn from(value: ConnectionRequest) -> Self {
        Self::new_builder().set(value).build()
    }
}
impl From<ConnectionRequestDelivered> for HolePunchingMessage {
    fn from(value: ConnectionRequestDelivered) -> Self {
        Self::new_builder().set(value).build()
    }
}
impl From<ConnectionSync> for HolePunchingMessage {
    fn from(value: ConnectionSync) -> Self {
        Self::new_builder().set(value).build()
    }
}
