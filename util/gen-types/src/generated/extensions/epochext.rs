#[derive(Clone)]
pub struct EpochExt(molecule::bytes::Bytes);
impl ::core::fmt::LowerHex for EpochExt {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        use molecule::hex_string;
        if f.alternate() {
            write!(f, "0x")?;
        }
        write!(f, "{}", hex_string(self.as_slice()))
    }
}
impl ::core::fmt::Debug for EpochExt {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{}({:#x})", Self::NAME, self)
    }
}
impl ::core::fmt::Display for EpochExt {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{} {{ ", Self::NAME)?;
        write!(
            f,
            "{}: {}",
            "previous_epoch_hash_rate",
            self.previous_epoch_hash_rate()
        )?;
        write!(
            f,
            ", {}: {}",
            "last_block_hash_in_previous_epoch",
            self.last_block_hash_in_previous_epoch()
        )?;
        write!(f, ", {}: {}", "compact_target", self.compact_target())?;
        write!(f, ", {}: {}", "number", self.number())?;
        write!(f, ", {}: {}", "start_number", self.start_number())?;
        write!(f, ", {}: {}", "length", self.length())?;
        write!(f, " }}")
    }
}
impl ::core::default::Default for EpochExt {
    fn default() -> Self {
        let v = molecule::bytes::Bytes::from_static(&Self::DEFAULT_VALUE);
        EpochExt::new_unchecked(v)
    }
}
impl EpochExt {
    const DEFAULT_VALUE: [u8; 92] = [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ];
    pub const TOTAL_SIZE: usize = 92;
    pub const FIELD_SIZES: [usize; 6] = [32, 32, 4, 8, 8, 8];
    pub const FIELD_COUNT: usize = 6;
    pub fn previous_epoch_hash_rate(&self) -> Uint256 {
        Uint256::new_unchecked(self.0.slice(0..32))
    }
    pub fn last_block_hash_in_previous_epoch(&self) -> Byte32 {
        Byte32::new_unchecked(self.0.slice(32..64))
    }
    pub fn compact_target(&self) -> Uint32 {
        Uint32::new_unchecked(self.0.slice(64..68))
    }
    pub fn number(&self) -> Uint64 {
        Uint64::new_unchecked(self.0.slice(68..76))
    }
    pub fn start_number(&self) -> Uint64 {
        Uint64::new_unchecked(self.0.slice(76..84))
    }
    pub fn length(&self) -> Uint64 {
        Uint64::new_unchecked(self.0.slice(84..92))
    }
    pub fn as_reader<'r>(&'r self) -> EpochExtReader<'r> {
        EpochExtReader::new_unchecked(self.as_slice())
    }
}
impl molecule::prelude::Entity for EpochExt {
    type Builder = EpochExtBuilder;
    const NAME: &'static str = "EpochExt";
    fn new_unchecked(data: molecule::bytes::Bytes) -> Self {
        EpochExt(data)
    }
    fn as_bytes(&self) -> molecule::bytes::Bytes {
        self.0.clone()
    }
    fn as_slice(&self) -> &[u8] {
        &self.0[..]
    }
    fn from_slice(slice: &[u8]) -> molecule::error::VerificationResult<Self> {
        EpochExtReader::from_slice(slice).map(|reader| reader.to_entity())
    }
    fn from_compatible_slice(slice: &[u8]) -> molecule::error::VerificationResult<Self> {
        EpochExtReader::from_compatible_slice(slice).map(|reader| reader.to_entity())
    }
    fn new_builder() -> Self::Builder {
        ::core::default::Default::default()
    }
    fn as_builder(self) -> Self::Builder {
        Self::new_builder()
            .previous_epoch_hash_rate(self.previous_epoch_hash_rate())
            .last_block_hash_in_previous_epoch(self.last_block_hash_in_previous_epoch())
            .compact_target(self.compact_target())
            .number(self.number())
            .start_number(self.start_number())
            .length(self.length())
    }
}
#[derive(Clone, Copy)]
pub struct EpochExtReader<'r>(&'r [u8]);
impl<'r> ::core::fmt::LowerHex for EpochExtReader<'r> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        use molecule::hex_string;
        if f.alternate() {
            write!(f, "0x")?;
        }
        write!(f, "{}", hex_string(self.as_slice()))
    }
}
impl<'r> ::core::fmt::Debug for EpochExtReader<'r> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{}({:#x})", Self::NAME, self)
    }
}
impl<'r> ::core::fmt::Display for EpochExtReader<'r> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{} {{ ", Self::NAME)?;
        write!(
            f,
            "{}: {}",
            "previous_epoch_hash_rate",
            self.previous_epoch_hash_rate()
        )?;
        write!(
            f,
            ", {}: {}",
            "last_block_hash_in_previous_epoch",
            self.last_block_hash_in_previous_epoch()
        )?;
        write!(f, ", {}: {}", "compact_target", self.compact_target())?;
        write!(f, ", {}: {}", "number", self.number())?;
        write!(f, ", {}: {}", "start_number", self.start_number())?;
        write!(f, ", {}: {}", "length", self.length())?;
        write!(f, " }}")
    }
}
impl<'r> EpochExtReader<'r> {
    pub const TOTAL_SIZE: usize = 92;
    pub const FIELD_SIZES: [usize; 6] = [32, 32, 4, 8, 8, 8];
    pub const FIELD_COUNT: usize = 6;
    pub fn previous_epoch_hash_rate(&self) -> Uint256Reader<'r> {
        Uint256Reader::new_unchecked(&self.as_slice()[0..32])
    }
    pub fn last_block_hash_in_previous_epoch(&self) -> Byte32Reader<'r> {
        Byte32Reader::new_unchecked(&self.as_slice()[32..64])
    }
    pub fn compact_target(&self) -> Uint32Reader<'r> {
        Uint32Reader::new_unchecked(&self.as_slice()[64..68])
    }
    pub fn number(&self) -> Uint64Reader<'r> {
        Uint64Reader::new_unchecked(&self.as_slice()[68..76])
    }
    pub fn start_number(&self) -> Uint64Reader<'r> {
        Uint64Reader::new_unchecked(&self.as_slice()[76..84])
    }
    pub fn length(&self) -> Uint64Reader<'r> {
        Uint64Reader::new_unchecked(&self.as_slice()[84..92])
    }
}
impl<'r> molecule::prelude::Reader<'r> for EpochExtReader<'r> {
    type Entity = EpochExt;
    const NAME: &'static str = "EpochExtReader";
    fn to_entity(&self) -> Self::Entity {
        Self::Entity::new_unchecked(self.as_slice().to_owned().into())
    }
    fn new_unchecked(slice: &'r [u8]) -> Self {
        EpochExtReader(slice)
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
pub struct EpochExtBuilder {
    pub(crate) previous_epoch_hash_rate: Uint256,
    pub(crate) last_block_hash_in_previous_epoch: Byte32,
    pub(crate) compact_target: Uint32,
    pub(crate) number: Uint64,
    pub(crate) start_number: Uint64,
    pub(crate) length: Uint64,
}
impl EpochExtBuilder {
    pub const TOTAL_SIZE: usize = 92;
    pub const FIELD_SIZES: [usize; 6] = [32, 32, 4, 8, 8, 8];
    pub const FIELD_COUNT: usize = 6;
    pub fn previous_epoch_hash_rate<T>(mut self, v: T) -> Self
    where
        T: ::core::convert::Into<Uint256>,
    {
        self.previous_epoch_hash_rate = v.into();
        self
    }
    pub fn last_block_hash_in_previous_epoch<T>(mut self, v: T) -> Self
    where
        T: ::core::convert::Into<Byte32>,
    {
        self.last_block_hash_in_previous_epoch = v.into();
        self
    }
    pub fn compact_target<T>(mut self, v: T) -> Self
    where
        T: ::core::convert::Into<Uint32>,
    {
        self.compact_target = v.into();
        self
    }
    pub fn number<T>(mut self, v: T) -> Self
    where
        T: ::core::convert::Into<Uint64>,
    {
        self.number = v.into();
        self
    }
    pub fn start_number<T>(mut self, v: T) -> Self
    where
        T: ::core::convert::Into<Uint64>,
    {
        self.start_number = v.into();
        self
    }
    pub fn length<T>(mut self, v: T) -> Self
    where
        T: ::core::convert::Into<Uint64>,
    {
        self.length = v.into();
        self
    }
}
impl molecule::prelude::Builder for EpochExtBuilder {
    type Entity = EpochExt;
    const NAME: &'static str = "EpochExtBuilder";
    fn expected_length(&self) -> usize {
        Self::TOTAL_SIZE
    }
    fn write<W: molecule::io::Write>(&self, writer: &mut W) -> molecule::io::Result<()> {
        writer.write_all(self.previous_epoch_hash_rate.as_slice())?;
        writer.write_all(self.last_block_hash_in_previous_epoch.as_slice())?;
        writer.write_all(self.compact_target.as_slice())?;
        writer.write_all(self.number.as_slice())?;
        writer.write_all(self.start_number.as_slice())?;
        writer.write_all(self.length.as_slice())?;
        Ok(())
    }
    fn build(&self) -> Self::Entity {
        let mut inner = Vec::with_capacity(self.expected_length());
        self.write(&mut inner)
            .unwrap_or_else(|_| panic!("{} build should be ok", Self::NAME));
        EpochExt::new_unchecked(inner.into())
    }
}
