#[derive(Clone)]
pub struct HeaderDigest(molecule::bytes::Bytes);
impl ::core::fmt::LowerHex for HeaderDigest {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        use molecule::hex_string;
        if f.alternate() {
            write!(f, "0x")?;
        }
        write!(f, "{}", hex_string(self.as_slice()))
    }
}
impl ::core::fmt::Debug for HeaderDigest {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{}({:#x})", Self::NAME, self)
    }
}
impl ::core::fmt::Display for HeaderDigest {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{} {{ ", Self::NAME)?;
        write!(f, "{}: {}", "children_hash", self.children_hash())?;
        write!(f, ", {}: {}", "total_difficulty", self.total_difficulty())?;
        write!(f, ", {}: {}", "start_number", self.start_number())?;
        write!(f, ", {}: {}", "end_number", self.end_number())?;
        write!(f, ", {}: {}", "start_epoch", self.start_epoch())?;
        write!(f, ", {}: {}", "end_epoch", self.end_epoch())?;
        write!(f, ", {}: {}", "start_timestamp", self.start_timestamp())?;
        write!(f, ", {}: {}", "end_timestamp", self.end_timestamp())?;
        write!(
            f,
            ", {}: {}",
            "start_compact_target",
            self.start_compact_target()
        )?;
        write!(
            f,
            ", {}: {}",
            "end_compact_target",
            self.end_compact_target()
        )?;
        write!(f, " }}")
    }
}
impl ::core::default::Default for HeaderDigest {
    fn default() -> Self {
        let v = molecule::bytes::Bytes::from_static(&Self::DEFAULT_VALUE);
        HeaderDigest::new_unchecked(v)
    }
}
impl HeaderDigest {
    const DEFAULT_VALUE: [u8; 120] = [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ];
    pub const TOTAL_SIZE: usize = 120;
    pub const FIELD_SIZES: [usize; 10] = [32, 32, 8, 8, 8, 8, 8, 8, 4, 4];
    pub const FIELD_COUNT: usize = 10;
    pub fn children_hash(&self) -> Byte32 {
        Byte32::new_unchecked(self.0.slice(0..32))
    }
    pub fn total_difficulty(&self) -> Uint256 {
        Uint256::new_unchecked(self.0.slice(32..64))
    }
    pub fn start_number(&self) -> Uint64 {
        Uint64::new_unchecked(self.0.slice(64..72))
    }
    pub fn end_number(&self) -> Uint64 {
        Uint64::new_unchecked(self.0.slice(72..80))
    }
    pub fn start_epoch(&self) -> Uint64 {
        Uint64::new_unchecked(self.0.slice(80..88))
    }
    pub fn end_epoch(&self) -> Uint64 {
        Uint64::new_unchecked(self.0.slice(88..96))
    }
    pub fn start_timestamp(&self) -> Uint64 {
        Uint64::new_unchecked(self.0.slice(96..104))
    }
    pub fn end_timestamp(&self) -> Uint64 {
        Uint64::new_unchecked(self.0.slice(104..112))
    }
    pub fn start_compact_target(&self) -> Uint32 {
        Uint32::new_unchecked(self.0.slice(112..116))
    }
    pub fn end_compact_target(&self) -> Uint32 {
        Uint32::new_unchecked(self.0.slice(116..120))
    }
    pub fn as_reader<'r>(&'r self) -> HeaderDigestReader<'r> {
        HeaderDigestReader::new_unchecked(self.as_slice())
    }
}
impl molecule::prelude::Entity for HeaderDigest {
    type Builder = HeaderDigestBuilder;
    const NAME: &'static str = "HeaderDigest";
    fn new_unchecked(data: molecule::bytes::Bytes) -> Self {
        HeaderDigest(data)
    }
    fn as_bytes(&self) -> molecule::bytes::Bytes {
        self.0.clone()
    }
    fn as_slice(&self) -> &[u8] {
        &self.0[..]
    }
    fn from_slice(slice: &[u8]) -> molecule::error::VerificationResult<Self> {
        HeaderDigestReader::from_slice(slice).map(|reader| reader.to_entity())
    }
    fn from_compatible_slice(slice: &[u8]) -> molecule::error::VerificationResult<Self> {
        HeaderDigestReader::from_compatible_slice(slice).map(|reader| reader.to_entity())
    }
    fn new_builder() -> Self::Builder {
        ::core::default::Default::default()
    }
    fn as_builder(self) -> Self::Builder {
        Self::new_builder()
            .children_hash(self.children_hash())
            .total_difficulty(self.total_difficulty())
            .start_number(self.start_number())
            .end_number(self.end_number())
            .start_epoch(self.start_epoch())
            .end_epoch(self.end_epoch())
            .start_timestamp(self.start_timestamp())
            .end_timestamp(self.end_timestamp())
            .start_compact_target(self.start_compact_target())
            .end_compact_target(self.end_compact_target())
    }
}
#[derive(Clone, Copy)]
pub struct HeaderDigestReader<'r>(&'r [u8]);
impl<'r> ::core::fmt::LowerHex for HeaderDigestReader<'r> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        use molecule::hex_string;
        if f.alternate() {
            write!(f, "0x")?;
        }
        write!(f, "{}", hex_string(self.as_slice()))
    }
}
impl<'r> ::core::fmt::Debug for HeaderDigestReader<'r> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{}({:#x})", Self::NAME, self)
    }
}
impl<'r> ::core::fmt::Display for HeaderDigestReader<'r> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{} {{ ", Self::NAME)?;
        write!(f, "{}: {}", "children_hash", self.children_hash())?;
        write!(f, ", {}: {}", "total_difficulty", self.total_difficulty())?;
        write!(f, ", {}: {}", "start_number", self.start_number())?;
        write!(f, ", {}: {}", "end_number", self.end_number())?;
        write!(f, ", {}: {}", "start_epoch", self.start_epoch())?;
        write!(f, ", {}: {}", "end_epoch", self.end_epoch())?;
        write!(f, ", {}: {}", "start_timestamp", self.start_timestamp())?;
        write!(f, ", {}: {}", "end_timestamp", self.end_timestamp())?;
        write!(
            f,
            ", {}: {}",
            "start_compact_target",
            self.start_compact_target()
        )?;
        write!(
            f,
            ", {}: {}",
            "end_compact_target",
            self.end_compact_target()
        )?;
        write!(f, " }}")
    }
}
impl<'r> HeaderDigestReader<'r> {
    pub const TOTAL_SIZE: usize = 120;
    pub const FIELD_SIZES: [usize; 10] = [32, 32, 8, 8, 8, 8, 8, 8, 4, 4];
    pub const FIELD_COUNT: usize = 10;
    pub fn children_hash(&self) -> Byte32Reader<'r> {
        Byte32Reader::new_unchecked(&self.as_slice()[0..32])
    }
    pub fn total_difficulty(&self) -> Uint256Reader<'r> {
        Uint256Reader::new_unchecked(&self.as_slice()[32..64])
    }
    pub fn start_number(&self) -> Uint64Reader<'r> {
        Uint64Reader::new_unchecked(&self.as_slice()[64..72])
    }
    pub fn end_number(&self) -> Uint64Reader<'r> {
        Uint64Reader::new_unchecked(&self.as_slice()[72..80])
    }
    pub fn start_epoch(&self) -> Uint64Reader<'r> {
        Uint64Reader::new_unchecked(&self.as_slice()[80..88])
    }
    pub fn end_epoch(&self) -> Uint64Reader<'r> {
        Uint64Reader::new_unchecked(&self.as_slice()[88..96])
    }
    pub fn start_timestamp(&self) -> Uint64Reader<'r> {
        Uint64Reader::new_unchecked(&self.as_slice()[96..104])
    }
    pub fn end_timestamp(&self) -> Uint64Reader<'r> {
        Uint64Reader::new_unchecked(&self.as_slice()[104..112])
    }
    pub fn start_compact_target(&self) -> Uint32Reader<'r> {
        Uint32Reader::new_unchecked(&self.as_slice()[112..116])
    }
    pub fn end_compact_target(&self) -> Uint32Reader<'r> {
        Uint32Reader::new_unchecked(&self.as_slice()[116..120])
    }
}
impl<'r> molecule::prelude::Reader<'r> for HeaderDigestReader<'r> {
    type Entity = HeaderDigest;
    const NAME: &'static str = "HeaderDigestReader";
    fn to_entity(&self) -> Self::Entity {
        Self::Entity::new_unchecked(self.as_slice().to_owned().into())
    }
    fn new_unchecked(slice: &'r [u8]) -> Self {
        HeaderDigestReader(slice)
    }
    fn as_slice(&self) -> &'r [u8] {
        self.0
    }
    fn verify(slice: &[u8], _compatible: bool) -> molecule::error::VerificationResult<()> {
        use molecule::verification_error as ve;
        let slice_len = slice.len();
        if slice_len != Self::TOTAL_SIZE {
            return ve!(Self, TotalSizeNotMatch, Self::TOTAL_SIZE, slice_len);
        }
        Ok(())
    }
}
#[derive(Clone, Debug, Default)]
pub struct HeaderDigestBuilder {
    pub(crate) children_hash: Byte32,
    pub(crate) total_difficulty: Uint256,
    pub(crate) start_number: Uint64,
    pub(crate) end_number: Uint64,
    pub(crate) start_epoch: Uint64,
    pub(crate) end_epoch: Uint64,
    pub(crate) start_timestamp: Uint64,
    pub(crate) end_timestamp: Uint64,
    pub(crate) start_compact_target: Uint32,
    pub(crate) end_compact_target: Uint32,
}
impl HeaderDigestBuilder {
    pub const TOTAL_SIZE: usize = 120;
    pub const FIELD_SIZES: [usize; 10] = [32, 32, 8, 8, 8, 8, 8, 8, 4, 4];
    pub const FIELD_COUNT: usize = 10;
    pub fn children_hash<T>(mut self, v: T) -> Self
    where
        T: ::core::convert::Into<Byte32>,
    {
        self.children_hash = v.into();
        self
    }
    pub fn total_difficulty<T>(mut self, v: T) -> Self
    where
        T: ::core::convert::Into<Uint256>,
    {
        self.total_difficulty = v.into();
        self
    }
    pub fn start_number<T>(mut self, v: T) -> Self
    where
        T: ::core::convert::Into<Uint64>,
    {
        self.start_number = v.into();
        self
    }
    pub fn end_number<T>(mut self, v: T) -> Self
    where
        T: ::core::convert::Into<Uint64>,
    {
        self.end_number = v.into();
        self
    }
    pub fn start_epoch<T>(mut self, v: T) -> Self
    where
        T: ::core::convert::Into<Uint64>,
    {
        self.start_epoch = v.into();
        self
    }
    pub fn end_epoch<T>(mut self, v: T) -> Self
    where
        T: ::core::convert::Into<Uint64>,
    {
        self.end_epoch = v.into();
        self
    }
    pub fn start_timestamp<T>(mut self, v: T) -> Self
    where
        T: ::core::convert::Into<Uint64>,
    {
        self.start_timestamp = v.into();
        self
    }
    pub fn end_timestamp<T>(mut self, v: T) -> Self
    where
        T: ::core::convert::Into<Uint64>,
    {
        self.end_timestamp = v.into();
        self
    }
    pub fn start_compact_target<T>(mut self, v: T) -> Self
    where
        T: ::core::convert::Into<Uint32>,
    {
        self.start_compact_target = v.into();
        self
    }
    pub fn end_compact_target<T>(mut self, v: T) -> Self
    where
        T: ::core::convert::Into<Uint32>,
    {
        self.end_compact_target = v.into();
        self
    }
}
impl molecule::prelude::Builder for HeaderDigestBuilder {
    type Entity = HeaderDigest;
    const NAME: &'static str = "HeaderDigestBuilder";
    fn expected_length(&self) -> usize {
        Self::TOTAL_SIZE
    }
    fn write<W: molecule::io::Write>(&self, writer: &mut W) -> molecule::io::Result<()> {
        writer.write_all(self.children_hash.as_slice())?;
        writer.write_all(self.total_difficulty.as_slice())?;
        writer.write_all(self.start_number.as_slice())?;
        writer.write_all(self.end_number.as_slice())?;
        writer.write_all(self.start_epoch.as_slice())?;
        writer.write_all(self.end_epoch.as_slice())?;
        writer.write_all(self.start_timestamp.as_slice())?;
        writer.write_all(self.end_timestamp.as_slice())?;
        writer.write_all(self.start_compact_target.as_slice())?;
        writer.write_all(self.end_compact_target.as_slice())?;
        Ok(())
    }
    fn build(&self) -> Self::Entity {
        let mut inner = Vec::with_capacity(self.expected_length());
        self.write(&mut inner)
            .unwrap_or_else(|_| panic!("{} build should be ok", Self::NAME));
        HeaderDigest::new_unchecked(inner.into())
    }
}
