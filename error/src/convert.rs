use crate::{
    Error, InternalError, InternalErrorKind, impl_error_conversion_with_adaptor,
    impl_error_conversion_with_kind,
};

impl_error_conversion_with_kind!(
    kryvon_occupied_capacity::Error,
    InternalErrorKind::CapacityOverflow,
    InternalError
);
impl_error_conversion_with_adaptor!(kryvon_occupied_capacity::Error, InternalError, Error);
