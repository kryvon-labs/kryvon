#[derive(Clone)]
pub struct SendBlocksProofV1(molecule::bytes::Bytes);
impl ::core::fmt::LowerHex for SendBlocksProofV1 {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        use molecule::hex_string;
        if f.alternate() {
            write!(f, "0x")?;
        }
        write!(f, "{}", hex_string(self.as_slice()))
    }
}
impl ::core::fmt::Debug for SendBlocksProofV1 {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{}({:#x})", Self::NAME, self)
    }
}
impl ::core::fmt::Display for SendBlocksProofV1 {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{} {{ ", Self::NAME)?;
        write!(f, "{}: {}", "last_header", self.last_header())?;
        write!(f, ", {}: {}", "proof", self.proof())?;
        write!(f, ", {}: {}", "headers", self.headers())?;
        write!(
            f,
            ", {}: {}",
            "missing_block_hashes",
            self.missing_block_hashes()
        )?;
        write!(
            f,
            ", {}: {}",
            "blocks_uncles_hash",
            self.blocks_uncles_hash()
        )?;
        write!(f, ", {}: {}", "blocks_extension", self.blocks_extension())?;
        let extra_count = self.count_extra_fields();
        if extra_count != 0 {
            write!(f, ", .. ({} fields)", extra_count)?;
        }
        write!(f, " }}")
    }
}
impl ::core::default::Default for SendBlocksProofV1 {
    fn default() -> Self {
        let v = molecule::bytes::Bytes::from_static(&Self::DEFAULT_VALUE);
        SendBlocksProofV1::new_unchecked(v)
    }
}
impl SendBlocksProofV1 {
    const DEFAULT_VALUE: [u8; 396] = [
        140, 1, 0, 0, 28, 0, 0, 0, 120, 1, 0, 0, 124, 1, 0, 0, 128, 1, 0, 0, 132, 1, 0, 0, 136, 1,
        0, 0, 92, 1, 0, 0, 20, 0, 0, 0, 196, 0, 0, 0, 228, 0, 0, 0, 228, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0,
    ];
    pub const FIELD_COUNT: usize = 6;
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
    pub fn last_header(&self) -> VerifiableHeader {
        let slice = self.as_slice();
        let start = molecule::unpack_number(&slice[4..]) as usize;
        let end = molecule::unpack_number(&slice[8..]) as usize;
        VerifiableHeader::new_unchecked(self.0.slice(start..end))
    }
    pub fn proof(&self) -> HeaderDigestVec {
        let slice = self.as_slice();
        let start = molecule::unpack_number(&slice[8..]) as usize;
        let end = molecule::unpack_number(&slice[12..]) as usize;
        HeaderDigestVec::new_unchecked(self.0.slice(start..end))
    }
    pub fn headers(&self) -> HeaderVec {
        let slice = self.as_slice();
        let start = molecule::unpack_number(&slice[12..]) as usize;
        let end = molecule::unpack_number(&slice[16..]) as usize;
        HeaderVec::new_unchecked(self.0.slice(start..end))
    }
    pub fn missing_block_hashes(&self) -> Byte32Vec {
        let slice = self.as_slice();
        let start = molecule::unpack_number(&slice[16..]) as usize;
        let end = molecule::unpack_number(&slice[20..]) as usize;
        Byte32Vec::new_unchecked(self.0.slice(start..end))
    }
    pub fn blocks_uncles_hash(&self) -> Byte32Vec {
        let slice = self.as_slice();
        let start = molecule::unpack_number(&slice[20..]) as usize;
        let end = molecule::unpack_number(&slice[24..]) as usize;
        Byte32Vec::new_unchecked(self.0.slice(start..end))
    }
    pub fn blocks_extension(&self) -> BytesOptVec {
        let slice = self.as_slice();
        let start = molecule::unpack_number(&slice[24..]) as usize;
        if self.has_extra_fields() {
            let end = molecule::unpack_number(&slice[28..]) as usize;
            BytesOptVec::new_unchecked(self.0.slice(start..end))
        } else {
            BytesOptVec::new_unchecked(self.0.slice(start..))
        }
    }
    pub fn as_reader<'r>(&'r self) -> SendBlocksProofV1Reader<'r> {
        SendBlocksProofV1Reader::new_unchecked(self.as_slice())
    }
}
impl molecule::prelude::Entity for SendBlocksProofV1 {
    type Builder = SendBlocksProofV1Builder;
    const NAME: &'static str = "SendBlocksProofV1";
    fn new_unchecked(data: molecule::bytes::Bytes) -> Self {
        SendBlocksProofV1(data)
    }
    fn as_bytes(&self) -> molecule::bytes::Bytes {
        self.0.clone()
    }
    fn as_slice(&self) -> &[u8] {
        &self.0[..]
    }
    fn from_slice(slice: &[u8]) -> molecule::error::VerificationResult<Self> {
        SendBlocksProofV1Reader::from_slice(slice).map(|reader| reader.to_entity())
    }
    fn from_compatible_slice(slice: &[u8]) -> molecule::error::VerificationResult<Self> {
        SendBlocksProofV1Reader::from_compatible_slice(slice).map(|reader| reader.to_entity())
    }
    fn new_builder() -> Self::Builder {
        ::core::default::Default::default()
    }
    fn as_builder(self) -> Self::Builder {
        Self::new_builder()
            .last_header(self.last_header())
            .proof(self.proof())
            .headers(self.headers())
            .missing_block_hashes(self.missing_block_hashes())
            .blocks_uncles_hash(self.blocks_uncles_hash())
            .blocks_extension(self.blocks_extension())
    }
}
#[derive(Clone, Copy)]
pub struct SendBlocksProofV1Reader<'r>(&'r [u8]);
impl<'r> ::core::fmt::LowerHex for SendBlocksProofV1Reader<'r> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        use molecule::hex_string;
        if f.alternate() {
            write!(f, "0x")?;
        }
        write!(f, "{}", hex_string(self.as_slice()))
    }
}
impl<'r> ::core::fmt::Debug for SendBlocksProofV1Reader<'r> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{}({:#x})", Self::NAME, self)
    }
}
impl<'r> ::core::fmt::Display for SendBlocksProofV1Reader<'r> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{} {{ ", Self::NAME)?;
        write!(f, "{}: {}", "last_header", self.last_header())?;
        write!(f, ", {}: {}", "proof", self.proof())?;
        write!(f, ", {}: {}", "headers", self.headers())?;
        write!(
            f,
            ", {}: {}",
            "missing_block_hashes",
            self.missing_block_hashes()
        )?;
        write!(
            f,
            ", {}: {}",
            "blocks_uncles_hash",
            self.blocks_uncles_hash()
        )?;
        write!(f, ", {}: {}", "blocks_extension", self.blocks_extension())?;
        let extra_count = self.count_extra_fields();
        if extra_count != 0 {
            write!(f, ", .. ({} fields)", extra_count)?;
        }
        write!(f, " }}")
    }
}
impl<'r> SendBlocksProofV1Reader<'r> {
    pub const FIELD_COUNT: usize = 6;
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
    pub fn last_header(&self) -> VerifiableHeaderReader<'r> {
        let slice = self.as_slice();
        let start = molecule::unpack_number(&slice[4..]) as usize;
        let end = molecule::unpack_number(&slice[8..]) as usize;
        VerifiableHeaderReader::new_unchecked(&self.as_slice()[start..end])
    }
    pub fn proof(&self) -> HeaderDigestVecReader<'r> {
        let slice = self.as_slice();
        let start = molecule::unpack_number(&slice[8..]) as usize;
        let end = molecule::unpack_number(&slice[12..]) as usize;
        HeaderDigestVecReader::new_unchecked(&self.as_slice()[start..end])
    }
    pub fn headers(&self) -> HeaderVecReader<'r> {
        let slice = self.as_slice();
        let start = molecule::unpack_number(&slice[12..]) as usize;
        let end = molecule::unpack_number(&slice[16..]) as usize;
        HeaderVecReader::new_unchecked(&self.as_slice()[start..end])
    }
    pub fn missing_block_hashes(&self) -> Byte32VecReader<'r> {
        let slice = self.as_slice();
        let start = molecule::unpack_number(&slice[16..]) as usize;
        let end = molecule::unpack_number(&slice[20..]) as usize;
        Byte32VecReader::new_unchecked(&self.as_slice()[start..end])
    }
    pub fn blocks_uncles_hash(&self) -> Byte32VecReader<'r> {
        let slice = self.as_slice();
        let start = molecule::unpack_number(&slice[20..]) as usize;
        let end = molecule::unpack_number(&slice[24..]) as usize;
        Byte32VecReader::new_unchecked(&self.as_slice()[start..end])
    }
    pub fn blocks_extension(&self) -> BytesOptVecReader<'r> {
        let slice = self.as_slice();
        let start = molecule::unpack_number(&slice[24..]) as usize;
        if self.has_extra_fields() {
            let end = molecule::unpack_number(&slice[28..]) as usize;
            BytesOptVecReader::new_unchecked(&self.as_slice()[start..end])
        } else {
            BytesOptVecReader::new_unchecked(&self.as_slice()[start..])
        }
    }
}
impl<'r> molecule::prelude::Reader<'r> for SendBlocksProofV1Reader<'r> {
    type Entity = SendBlocksProofV1;
    const NAME: &'static str = "SendBlocksProofV1Reader";
    fn to_entity(&self) -> Self::Entity {
        Self::Entity::new_unchecked(self.as_slice().to_owned().into())
    }
    fn new_unchecked(slice: &'r [u8]) -> Self {
        SendBlocksProofV1Reader(slice)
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
        VerifiableHeaderReader::verify(&slice[offsets[0]..offsets[1]], compatible)?;
        HeaderDigestVecReader::verify(&slice[offsets[1]..offsets[2]], compatible)?;
        HeaderVecReader::verify(&slice[offsets[2]..offsets[3]], compatible)?;
        Byte32VecReader::verify(&slice[offsets[3]..offsets[4]], compatible)?;
        Byte32VecReader::verify(&slice[offsets[4]..offsets[5]], compatible)?;
        BytesOptVecReader::verify(&slice[offsets[5]..offsets[6]], compatible)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default)]
pub struct SendBlocksProofV1Builder {
    pub(crate) last_header: VerifiableHeader,
    pub(crate) proof: HeaderDigestVec,
    pub(crate) headers: HeaderVec,
    pub(crate) missing_block_hashes: Byte32Vec,
    pub(crate) blocks_uncles_hash: Byte32Vec,
    pub(crate) blocks_extension: BytesOptVec,
}
impl SendBlocksProofV1Builder {
    pub const FIELD_COUNT: usize = 6;
    pub fn last_header<T>(mut self, v: T) -> Self
    where
        T: ::core::convert::Into<VerifiableHeader>,
    {
        self.last_header = v.into();
        self
    }
    pub fn proof<T>(mut self, v: T) -> Self
    where
        T: ::core::convert::Into<HeaderDigestVec>,
    {
        self.proof = v.into();
        self
    }
    pub fn headers<T>(mut self, v: T) -> Self
    where
        T: ::core::convert::Into<HeaderVec>,
    {
        self.headers = v.into();
        self
    }
    pub fn missing_block_hashes<T>(mut self, v: T) -> Self
    where
        T: ::core::convert::Into<Byte32Vec>,
    {
        self.missing_block_hashes = v.into();
        self
    }
    pub fn blocks_uncles_hash<T>(mut self, v: T) -> Self
    where
        T: ::core::convert::Into<Byte32Vec>,
    {
        self.blocks_uncles_hash = v.into();
        self
    }
    pub fn blocks_extension<T>(mut self, v: T) -> Self
    where
        T: ::core::convert::Into<BytesOptVec>,
    {
        self.blocks_extension = v.into();
        self
    }
}
impl molecule::prelude::Builder for SendBlocksProofV1Builder {
    type Entity = SendBlocksProofV1;
    const NAME: &'static str = "SendBlocksProofV1Builder";
    fn expected_length(&self) -> usize {
        molecule::NUMBER_SIZE * (Self::FIELD_COUNT + 1)
            + self.last_header.as_slice().len()
            + self.proof.as_slice().len()
            + self.headers.as_slice().len()
            + self.missing_block_hashes.as_slice().len()
            + self.blocks_uncles_hash.as_slice().len()
            + self.blocks_extension.as_slice().len()
    }
    fn write<W: molecule::io::Write>(&self, writer: &mut W) -> molecule::io::Result<()> {
        let mut total_size = molecule::NUMBER_SIZE * (Self::FIELD_COUNT + 1);
        let mut offsets = Vec::with_capacity(Self::FIELD_COUNT);
        offsets.push(total_size);
        total_size += self.last_header.as_slice().len();
        offsets.push(total_size);
        total_size += self.proof.as_slice().len();
        offsets.push(total_size);
        total_size += self.headers.as_slice().len();
        offsets.push(total_size);
        total_size += self.missing_block_hashes.as_slice().len();
        offsets.push(total_size);
        total_size += self.blocks_uncles_hash.as_slice().len();
        offsets.push(total_size);
        total_size += self.blocks_extension.as_slice().len();
        writer.write_all(&molecule::pack_number(total_size as molecule::Number))?;
        for offset in offsets.into_iter() {
            writer.write_all(&molecule::pack_number(offset as molecule::Number))?;
        }
        writer.write_all(self.last_header.as_slice())?;
        writer.write_all(self.proof.as_slice())?;
        writer.write_all(self.headers.as_slice())?;
        writer.write_all(self.missing_block_hashes.as_slice())?;
        writer.write_all(self.blocks_uncles_hash.as_slice())?;
        writer.write_all(self.blocks_extension.as_slice())?;
        Ok(())
    }
    fn build(&self) -> Self::Entity {
        let mut inner = Vec::with_capacity(self.expected_length());
        self.write(&mut inner)
            .unwrap_or_else(|_| panic!("{} build should be ok", Self::NAME));
        SendBlocksProofV1::new_unchecked(inner.into())
    }
}
