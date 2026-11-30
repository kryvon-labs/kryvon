#[derive(Clone)]
pub struct BlockExtV1(molecule::bytes::Bytes);
impl ::core::fmt::LowerHex for BlockExtV1 {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        use molecule::hex_string;
        if f.alternate() {
            write!(f, "0x")?;
        }
        write!(f, "{}", hex_string(self.as_slice()))
    }
}
impl ::core::fmt::Debug for BlockExtV1 {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{}({:#x})", Self::NAME, self)
    }
}
impl ::core::fmt::Display for BlockExtV1 {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{} {{ ", Self::NAME)?;
        write!(f, "{}: {}", "total_difficulty", self.total_difficulty())?;
        write!(
            f,
            ", {}: {}",
            "total_uncles_count",
            self.total_uncles_count()
        )?;
        write!(f, ", {}: {}", "received_at", self.received_at())?;
        write!(f, ", {}: {}", "txs_fees", self.txs_fees())?;
        write!(f, ", {}: {}", "verified", self.verified())?;
        write!(f, ", {}: {}", "cycles", self.cycles())?;
        write!(f, ", {}: {}", "txs_sizes", self.txs_sizes())?;
        let extra_count = self.count_extra_fields();
        if extra_count != 0 {
            write!(f, ", .. ({} fields)", extra_count)?;
        }
        write!(f, " }}")
    }
}
impl ::core::default::Default for BlockExtV1 {
    fn default() -> Self {
        let v = molecule::bytes::Bytes::from_static(&Self::DEFAULT_VALUE);
        BlockExtV1::new_unchecked(v)
    }
}
impl BlockExtV1 {
    const DEFAULT_VALUE: [u8; 84] = [
        84, 0, 0, 0, 32, 0, 0, 0, 64, 0, 0, 0, 72, 0, 0, 0, 80, 0, 0, 0, 84, 0, 0, 0, 84, 0, 0, 0,
        84, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ];
    pub const FIELD_COUNT: usize = 7;
    pub fn total_size(&self) -> usize {
        molecule::unpack_number(self.as_slice()) as usize
    }
    pub fn field_count(&self) -> usize {
        if self.total_size() == molecule::NUMBER_SIZE {
            0
        } else {
            (molecule::unpack_number(&self.as_slice()[molecule::NUMBER_SIZE..]) as usize / 4) - 1
        }
    }
    pub fn count_extra_fields(&self) -> usize {
        self.field_count() - Self::FIELD_COUNT
    }
    pub fn has_extra_fields(&self) -> bool {
        Self::FIELD_COUNT != self.field_count()
    }
    pub fn total_difficulty(&self) -> Uint256 {
        let slice = self.as_slice();
        let start = molecule::unpack_number(&slice[4..]) as usize;
        let end = molecule::unpack_number(&slice[8..]) as usize;
        Uint256::new_unchecked(self.0.slice(start..end))
    }
    pub fn total_uncles_count(&self) -> Uint64 {
        let slice = self.as_slice();
        let start = molecule::unpack_number(&slice[8..]) as usize;
        let end = molecule::unpack_number(&slice[12..]) as usize;
        Uint64::new_unchecked(self.0.slice(start..end))
    }
    pub fn received_at(&self) -> Uint64 {
        let slice = self.as_slice();
        let start = molecule::unpack_number(&slice[12..]) as usize;
        let end = molecule::unpack_number(&slice[16..]) as usize;
        Uint64::new_unchecked(self.0.slice(start..end))
    }
    pub fn txs_fees(&self) -> Uint64Vec {
        let slice = self.as_slice();
        let start = molecule::unpack_number(&slice[16..]) as usize;
        let end = molecule::unpack_number(&slice[20..]) as usize;
        Uint64Vec::new_unchecked(self.0.slice(start..end))
    }
    pub fn verified(&self) -> BoolOpt {
        let slice = self.as_slice();
        let start = molecule::unpack_number(&slice[20..]) as usize;
        let end = molecule::unpack_number(&slice[24..]) as usize;
        BoolOpt::new_unchecked(self.0.slice(start..end))
    }
    pub fn cycles(&self) -> Uint64VecOpt {
        let slice = self.as_slice();
        let start = molecule::unpack_number(&slice[24..]) as usize;
        let end = molecule::unpack_number(&slice[28..]) as usize;
        Uint64VecOpt::new_unchecked(self.0.slice(start..end))
    }
    pub fn txs_sizes(&self) -> Uint64VecOpt {
        let slice = self.as_slice();
        let start = molecule::unpack_number(&slice[28..]) as usize;
        if self.has_extra_fields() {
            let end = molecule::unpack_number(&slice[32..]) as usize;
            Uint64VecOpt::new_unchecked(self.0.slice(start..end))
        } else {
            Uint64VecOpt::new_unchecked(self.0.slice(start..))
        }
    }
    pub fn as_reader<'r>(&'r self) -> BlockExtV1Reader<'r> {
        BlockExtV1Reader::new_unchecked(self.as_slice())
    }
}
impl molecule::prelude::Entity for BlockExtV1 {
    type Builder = BlockExtV1Builder;
    const NAME: &'static str = "BlockExtV1";
    fn new_unchecked(data: molecule::bytes::Bytes) -> Self {
        BlockExtV1(data)
    }
    fn as_bytes(&self) -> molecule::bytes::Bytes {
        self.0.clone()
    }
    fn as_slice(&self) -> &[u8] {
        &self.0[..]
    }
    fn from_slice(slice: &[u8]) -> molecule::error::VerificationResult<Self> {
        BlockExtV1Reader::from_slice(slice).map(|reader| reader.to_entity())
    }
    fn from_compatible_slice(slice: &[u8]) -> molecule::error::VerificationResult<Self> {
        BlockExtV1Reader::from_compatible_slice(slice).map(|reader| reader.to_entity())
    }
    fn new_builder() -> Self::Builder {
        ::core::default::Default::default()
    }
    fn as_builder(self) -> Self::Builder {
        Self::new_builder()
            .total_difficulty(self.total_difficulty())
            .total_uncles_count(self.total_uncles_count())
            .received_at(self.received_at())
            .txs_fees(self.txs_fees())
            .verified(self.verified())
            .cycles(self.cycles())
            .txs_sizes(self.txs_sizes())
    }
}
#[derive(Clone, Copy)]
pub struct BlockExtV1Reader<'r>(&'r [u8]);
impl<'r> ::core::fmt::LowerHex for BlockExtV1Reader<'r> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        use molecule::hex_string;
        if f.alternate() {
            write!(f, "0x")?;
        }
        write!(f, "{}", hex_string(self.as_slice()))
    }
}
impl<'r> ::core::fmt::Debug for BlockExtV1Reader<'r> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{}({:#x})", Self::NAME, self)
    }
}
impl<'r> ::core::fmt::Display for BlockExtV1Reader<'r> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{} {{ ", Self::NAME)?;
        write!(f, "{}: {}", "total_difficulty", self.total_difficulty())?;
        write!(
            f,
            ", {}: {}",
            "total_uncles_count",
            self.total_uncles_count()
        )?;
        write!(f, ", {}: {}", "received_at", self.received_at())?;
        write!(f, ", {}: {}", "txs_fees", self.txs_fees())?;
        write!(f, ", {}: {}", "verified", self.verified())?;
        write!(f, ", {}: {}", "cycles", self.cycles())?;
        write!(f, ", {}: {}", "txs_sizes", self.txs_sizes())?;
        let extra_count = self.count_extra_fields();
        if extra_count != 0 {
            write!(f, ", .. ({} fields)", extra_count)?;
        }
        write!(f, " }}")
    }
}
impl<'r> BlockExtV1Reader<'r> {
    pub const FIELD_COUNT: usize = 7;
    pub fn total_size(&self) -> usize {
        molecule::unpack_number(self.as_slice()) as usize
    }
    pub fn field_count(&self) -> usize {
        if self.total_size() == molecule::NUMBER_SIZE {
            0
        } else {
            (molecule::unpack_number(&self.as_slice()[molecule::NUMBER_SIZE..]) as usize / 4) - 1
        }
    }
    pub fn count_extra_fields(&self) -> usize {
        self.field_count() - Self::FIELD_COUNT
    }
    pub fn has_extra_fields(&self) -> bool {
        Self::FIELD_COUNT != self.field_count()
    }
    pub fn total_difficulty(&self) -> Uint256Reader<'r> {
        let slice = self.as_slice();
        let start = molecule::unpack_number(&slice[4..]) as usize;
        let end = molecule::unpack_number(&slice[8..]) as usize;
        Uint256Reader::new_unchecked(&self.as_slice()[start..end])
    }
    pub fn total_uncles_count(&self) -> Uint64Reader<'r> {
        let slice = self.as_slice();
        let start = molecule::unpack_number(&slice[8..]) as usize;
        let end = molecule::unpack_number(&slice[12..]) as usize;
        Uint64Reader::new_unchecked(&self.as_slice()[start..end])
    }
    pub fn received_at(&self) -> Uint64Reader<'r> {
        let slice = self.as_slice();
        let start = molecule::unpack_number(&slice[12..]) as usize;
        let end = molecule::unpack_number(&slice[16..]) as usize;
        Uint64Reader::new_unchecked(&self.as_slice()[start..end])
    }
    pub fn txs_fees(&self) -> Uint64VecReader<'r> {
        let slice = self.as_slice();
        let start = molecule::unpack_number(&slice[16..]) as usize;
        let end = molecule::unpack_number(&slice[20..]) as usize;
        Uint64VecReader::new_unchecked(&self.as_slice()[start..end])
    }
    pub fn verified(&self) -> BoolOptReader<'r> {
        let slice = self.as_slice();
        let start = molecule::unpack_number(&slice[20..]) as usize;
        let end = molecule::unpack_number(&slice[24..]) as usize;
        BoolOptReader::new_unchecked(&self.as_slice()[start..end])
    }
    pub fn cycles(&self) -> Uint64VecOptReader<'r> {
        let slice = self.as_slice();
        let start = molecule::unpack_number(&slice[24..]) as usize;
        let end = molecule::unpack_number(&slice[28..]) as usize;
        Uint64VecOptReader::new_unchecked(&self.as_slice()[start..end])
    }
    pub fn txs_sizes(&self) -> Uint64VecOptReader<'r> {
        let slice = self.as_slice();
        let start = molecule::unpack_number(&slice[28..]) as usize;
        if self.has_extra_fields() {
            let end = molecule::unpack_number(&slice[32..]) as usize;
            Uint64VecOptReader::new_unchecked(&self.as_slice()[start..end])
        } else {
            Uint64VecOptReader::new_unchecked(&self.as_slice()[start..])
        }
    }
}
impl<'r> molecule::prelude::Reader<'r> for BlockExtV1Reader<'r> {
    type Entity = BlockExtV1;
    const NAME: &'static str = "BlockExtV1Reader";
    fn to_entity(&self) -> Self::Entity {
        Self::Entity::new_unchecked(self.as_slice().to_owned().into())
    }
    fn new_unchecked(slice: &'r [u8]) -> Self {
        BlockExtV1Reader(slice)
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
        let total_size = molecule::unpack_number(slice) as usize;
        if slice_len != total_size {
            return ve!(Self, TotalSizeNotMatch, total_size, slice_len);
        }
        if slice_len < molecule::NUMBER_SIZE * 2 {
            return ve!(Self, HeaderIsBroken, molecule::NUMBER_SIZE * 2, slice_len);
        }
        let offset_first = molecule::unpack_number(&slice[molecule::NUMBER_SIZE..]) as usize;
        if offset_first % molecule::NUMBER_SIZE != 0 || offset_first < molecule::NUMBER_SIZE * 2 {
            return ve!(Self, OffsetsNotMatch);
        }
        if slice_len < offset_first {
            return ve!(Self, HeaderIsBroken, offset_first, slice_len);
        }
        let field_count = offset_first / molecule::NUMBER_SIZE - 1;
        if field_count < Self::FIELD_COUNT {
            return ve!(Self, FieldCountNotMatch, Self::FIELD_COUNT, field_count);
        } else if !compatible && field_count > Self::FIELD_COUNT {
            return ve!(Self, FieldCountNotMatch, Self::FIELD_COUNT, field_count);
        };
        let mut offsets: Vec<usize> = slice[molecule::NUMBER_SIZE..offset_first]
            .chunks_exact(molecule::NUMBER_SIZE)
            .map(|x| molecule::unpack_number(x) as usize)
            .collect();
        offsets.push(total_size);
        if offsets.windows(2).any(|i| i[0] > i[1]) {
            return ve!(Self, OffsetsNotMatch);
        }
        Uint256Reader::verify(&slice[offsets[0]..offsets[1]], compatible)?;
        Uint64Reader::verify(&slice[offsets[1]..offsets[2]], compatible)?;
        Uint64Reader::verify(&slice[offsets[2]..offsets[3]], compatible)?;
        Uint64VecReader::verify(&slice[offsets[3]..offsets[4]], compatible)?;
        BoolOptReader::verify(&slice[offsets[4]..offsets[5]], compatible)?;
        Uint64VecOptReader::verify(&slice[offsets[5]..offsets[6]], compatible)?;
        Uint64VecOptReader::verify(&slice[offsets[6]..offsets[7]], compatible)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default)]
pub struct BlockExtV1Builder {
    pub(crate) total_difficulty: Uint256,
    pub(crate) total_uncles_count: Uint64,
    pub(crate) received_at: Uint64,
    pub(crate) txs_fees: Uint64Vec,
    pub(crate) verified: BoolOpt,
    pub(crate) cycles: Uint64VecOpt,
    pub(crate) txs_sizes: Uint64VecOpt,
}
impl BlockExtV1Builder {
    pub const FIELD_COUNT: usize = 7;
    pub fn total_difficulty<T>(mut self, v: T) -> Self
    where
        T: ::core::convert::Into<Uint256>,
    {
        self.total_difficulty = v.into();
        self
    }
    pub fn total_uncles_count<T>(mut self, v: T) -> Self
    where
        T: ::core::convert::Into<Uint64>,
    {
        self.total_uncles_count = v.into();
        self
    }
    pub fn received_at<T>(mut self, v: T) -> Self
    where
        T: ::core::convert::Into<Uint64>,
    {
        self.received_at = v.into();
        self
    }
    pub fn txs_fees<T>(mut self, v: T) -> Self
    where
        T: ::core::convert::Into<Uint64Vec>,
    {
        self.txs_fees = v.into();
        self
    }
    pub fn verified<T>(mut self, v: T) -> Self
    where
        T: ::core::convert::Into<BoolOpt>,
    {
        self.verified = v.into();
        self
    }
    pub fn cycles<T>(mut self, v: T) -> Self
    where
        T: ::core::convert::Into<Uint64VecOpt>,
    {
        self.cycles = v.into();
        self
    }
    pub fn txs_sizes<T>(mut self, v: T) -> Self
    where
        T: ::core::convert::Into<Uint64VecOpt>,
    {
        self.txs_sizes = v.into();
        self
    }
}
impl molecule::prelude::Builder for BlockExtV1Builder {
    type Entity = BlockExtV1;
    const NAME: &'static str = "BlockExtV1Builder";
    fn expected_length(&self) -> usize {
        molecule::NUMBER_SIZE * (Self::FIELD_COUNT + 1)
            + self.total_difficulty.as_slice().len()
            + self.total_uncles_count.as_slice().len()
            + self.received_at.as_slice().len()
            + self.txs_fees.as_slice().len()
            + self.verified.as_slice().len()
            + self.cycles.as_slice().len()
            + self.txs_sizes.as_slice().len()
    }
    fn write<W: molecule::io::Write>(&self, writer: &mut W) -> molecule::io::Result<()> {
        let mut total_size = molecule::NUMBER_SIZE * (Self::FIELD_COUNT + 1);
        let mut offsets = Vec::with_capacity(Self::FIELD_COUNT);
        offsets.push(total_size);
        total_size += self.total_difficulty.as_slice().len();
        offsets.push(total_size);
        total_size += self.total_uncles_count.as_slice().len();
        offsets.push(total_size);
        total_size += self.received_at.as_slice().len();
        offsets.push(total_size);
        total_size += self.txs_fees.as_slice().len();
        offsets.push(total_size);
        total_size += self.verified.as_slice().len();
        offsets.push(total_size);
        total_size += self.cycles.as_slice().len();
        offsets.push(total_size);
        total_size += self.txs_sizes.as_slice().len();
        writer.write_all(&molecule::pack_number(total_size as molecule::Number))?;
        for offset in offsets.into_iter() {
            writer.write_all(&molecule::pack_number(offset as molecule::Number))?;
        }
        writer.write_all(self.total_difficulty.as_slice())?;
        writer.write_all(self.total_uncles_count.as_slice())?;
        writer.write_all(self.received_at.as_slice())?;
        writer.write_all(self.txs_fees.as_slice())?;
        writer.write_all(self.verified.as_slice())?;
        writer.write_all(self.cycles.as_slice())?;
        writer.write_all(self.txs_sizes.as_slice())?;
        Ok(())
    }
    fn build(&self) -> Self::Entity {
        let mut inner = Vec::with_capacity(self.expected_length());
        self.write(&mut inner)
            .unwrap_or_else(|_| panic!("{} build should be ok", Self::NAME));
        BlockExtV1::new_unchecked(inner.into())
    }
}
