#[derive(Clone)]
pub struct Transaction {
    bytes: molecule::bytes::Bytes,
    raw: RawTransaction,
    witnesses: BytesVec,
}
impl ::core::fmt::LowerHex for Transaction {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        use molecule::hex_string;
        if f.alternate() {
            write!(f, "0x")?;
        }
        write!(f, "{}", hex_string(self.as_slice()))
    }
}
impl ::core::fmt::Debug for Transaction {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{}({:#x})", Self::NAME, self)
    }
}
impl ::core::fmt::Display for Transaction {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{} {{ ", Self::NAME)?;
        write!(f, "{}: {}", "raw", self.raw())?;
        write!(f, ", {}: {}", "witnesses", self.witnesses())?;
        let extra_count = self.count_extra_fields();
        if extra_count != 0 {
            write!(f, ", .. ({} fields)", extra_count)?;
        }
        write!(f, " }}")
    }
}
impl ::core::default::Default for Transaction {
    fn default() -> Self {
        Self::new_builder().build()
    }
}
impl Transaction {
    pub const FIELD_COUNT: usize = 2;
    pub fn total_size(&self) -> usize {
        self.bytes.len()
    }
    pub fn count_extra_fields(&self) -> usize {
        0
    }
    pub fn raw(&self) -> RawTransaction {
        self.raw.clone()
    }
    pub fn witnesses(&self) -> BytesVec {
        self.witnesses.clone()
    }
    pub fn as_reader<'r>(&'r self) -> TransactionReader<'r> {
        TransactionReader::new_unchecked(self.as_slice())
    }
}
impl molecule::prelude::Entity for Transaction {
    type Builder = TransactionBuilder;
    const NAME: &'static str = "Transaction";
    fn new_unchecked(data: molecule::bytes::Bytes) -> Self {
        let (raw, witnesses) = if crate::compact::verify(&data, false).is_ok() {
            crate::compact::decode(&data)
        } else {
            (RawTransaction::default(), BytesVec::default())
        };
        Transaction {
            bytes: data,
            raw,
            witnesses,
        }
    }
    fn as_bytes(&self) -> molecule::bytes::Bytes {
        self.bytes.clone()
    }
    fn as_slice(&self) -> &[u8] {
        &self.bytes[..]
    }
    fn from_slice(slice: &[u8]) -> molecule::error::VerificationResult<Self> {
        TransactionReader::from_slice(slice).map(|reader| reader.to_entity())
    }
    fn from_compatible_slice(slice: &[u8]) -> molecule::error::VerificationResult<Self> {
        TransactionReader::from_compatible_slice(slice).map(|reader| reader.to_entity())
    }
    fn new_builder() -> Self::Builder {
        ::core::default::Default::default()
    }
    fn as_builder(self) -> Self::Builder {
        Self::new_builder()
            .raw(self.raw())
            .witnesses(self.witnesses())
    }
}
#[derive(Clone, Copy)]
pub struct TransactionReader<'r>(&'r [u8]);
impl<'r> ::core::fmt::LowerHex for TransactionReader<'r> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        use molecule::hex_string;
        if f.alternate() {
            write!(f, "0x")?;
        }
        write!(f, "{}", hex_string(self.as_slice()))
    }
}
impl<'r> ::core::fmt::Debug for TransactionReader<'r> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{}({:#x})", Self::NAME, self)
    }
}
impl<'r> ::core::fmt::Display for TransactionReader<'r> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        write!(f, "{} {{ ", Self::NAME)?;
        write!(f, "{}: {}", "raw", self.raw())?;
        write!(f, ", {}: {}", "witnesses", self.witnesses())?;
        let extra_count = self.count_extra_fields();
        if extra_count != 0 {
            write!(f, ", .. ({} fields)", extra_count)?;
        }
        write!(f, " }}")
    }
}
impl<'r> TransactionReader<'r> {
    pub const FIELD_COUNT: usize = 2;
    pub fn total_size(&self) -> usize {
        self.as_slice().len()
    }
    pub fn field_count(&self) -> usize {
        Self::FIELD_COUNT
    }
    pub fn count_extra_fields(&self) -> usize {
        0
    }
    pub fn has_extra_fields(&self) -> bool {
        false
    }
    pub fn raw(&self) -> RawTransaction {
        crate::compact::decode(self.as_slice()).0
    }
    pub fn witnesses(&self) -> BytesVec {
        crate::compact::decode(self.as_slice()).1
    }
}
impl<'r> molecule::prelude::Reader<'r> for TransactionReader<'r> {
    type Entity = Transaction;
    const NAME: &'static str = "TransactionReader";
    fn to_entity(&self) -> Self::Entity {
        Self::Entity::new_unchecked(self.as_slice().to_owned().into())
    }
    fn new_unchecked(slice: &'r [u8]) -> Self {
        TransactionReader(slice)
    }
    fn as_slice(&self) -> &'r [u8] {
        self.0
    }
    fn verify(slice: &[u8], compatible: bool) -> molecule::error::VerificationResult<()> {
        crate::compact::verify(slice, compatible)
    }
}
#[derive(Clone, Debug, Default)]
pub struct TransactionBuilder {
    pub(crate) raw: RawTransaction,
    pub(crate) witnesses: BytesVec,
}
impl TransactionBuilder {
    pub const FIELD_COUNT: usize = 2;
    pub fn raw<T>(mut self, v: T) -> Self
    where
        T: ::core::convert::Into<RawTransaction>,
    {
        self.raw = v.into();
        self
    }
    pub fn witnesses<T>(mut self, v: T) -> Self
    where
        T: ::core::convert::Into<BytesVec>,
    {
        self.witnesses = v.into();
        self
    }
}
impl molecule::prelude::Builder for TransactionBuilder {
    type Entity = Transaction;
    const NAME: &'static str = "TransactionBuilder";
    fn expected_length(&self) -> usize {
        crate::compact::encode(&self.raw, &self.witnesses).len()
    }
    fn write<W: molecule::io::Write>(&self, writer: &mut W) -> molecule::io::Result<()> {
        writer.write_all(&crate::compact::encode(&self.raw, &self.witnesses))
    }
    fn build(&self) -> Self::Entity {
        Transaction {
            bytes: crate::compact::encode(&self.raw, &self.witnesses).into(),
            raw: self.raw.clone(),
            witnesses: self.witnesses.clone(),
        }
    }
}
