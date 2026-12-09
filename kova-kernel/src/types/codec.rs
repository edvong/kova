use crate::Result;
use crate::types::Database;

pub trait Encode<'a, T, X>: Database {
    fn encode(val: T) -> Result<Self::Value<'a>>;
}

pub trait Decode<T, X>: Database {
    fn decode(val: Self::Value<'_>) -> Result<T>;
}

pub trait EncodeRef<T: ?Sized, X>: Database {
    fn encode_ref<'a>(val: &'a T) -> Result<Self::Value<'a>>;
}

#[macro_export]
macro_rules! impl_platform_prim_codec {
    ($db:ty, $($prim:ty),+ $(,)?) => {
        $(
            $crate::impl_platform_encode_only!($db, $prim);
            $crate::impl_platform_decode_only!($db, $prim);
        )+
    };
}

#[macro_export]
macro_rules! impl_platform_encode_only {
    ($db:ty, $($prim:ty),+ $(,)?) => {
        $(
            impl<X> Encode<X> for $prim {
                #[inline(always)]
                fn encode(&self) -> $crate::Result<<$db as $crate::types::Database>::Value<'_>> {
                    $crate::types::IntoValue::into_value(self)
                }

                #[inline(always)]
                fn encode_owned<'a>(self) -> $crate::Result<<$db as $crate::types::Database>::Value<'a>> {
                    $crate::types::IntoValue::into_value(self)
                }
            }

            impl<'a, X> EncodeParam<'a, X> for $prim {
                #[inline(always)]
                fn encode_param(self) -> $crate::Result<<$db as $crate::types::Database>::Value<'a>> {
                    $crate::types::IntoValue::into_value(self)
                }
            }

            impl<'a, 'b: 'a, X> EncodeParam<'a, X> for &'b $prim {
                #[inline(always)]
                fn encode_param(self) -> $crate::Result<<$db as $crate::types::Database>::Value<'a>> {
                    <&'a $prim as $crate::types::IntoValue<'a, $db>>::into_value(self)
                }
            }

            impl<'a, 'b: 'a, 'c, X> EncodeParam<'a, X> for &'c &'b $prim {
                #[inline(always)]
                fn encode_param(self) -> $crate::Result<<$db as $crate::types::Database>::Value<'a>> {
                    <&'a $prim as $crate::types::IntoValue<'a, $db>>::into_value(*self)
                }
            }
        )+
    };
}

#[macro_export]
macro_rules! impl_platform_decode_only {
    ($db:ty, $($prim:ty),+ $(,)?) => {
        $(
            impl<X> Decode<X> for $prim {
                #[inline(always)]
                fn decode(value: <$db as $crate::types::Database>::Value<'_>) -> $crate::Result<Self> {
                    use $crate::types::Value as _;
                    if value.is_none() {
                        return Err($crate::Error::UnexpectedNull(
                            concat!("Unexpected NULL for ", stringify!($prim)).into(),
                        ));
                    }
                    $crate::types::FromValue::from_value(value)
                }
            }

            impl<X> $crate::types::DecodeColumn<$db, X> for $prim where $prim: Decode<X> {
                #[inline(always)]
                fn extract_next(row: &<$db as $crate::types::Database>::Row<'_>, idx: &mut usize)
                    -> $crate::Result<Self> {
                    <Self as $crate::types::DecodeColumn<$db, X>>::extract_value(row, idx)
                }
            }
        )+
    };
}

#[macro_export]
macro_rules! impl_platform_codec {
    ($db:ty, $($prim:ty),+ $(,)?) => {
        impl<'a, T, X> $crate::types::Encode<'a, T, X> for $db where T: EncodeParam<'a, X> {
            #[inline(always)]
            fn encode(val: T) -> $crate::Result<Self::Value<'a>> {
                <T as EncodeParam<'a, X>>::encode_param(val)
            }
        }

        impl<T, X> $crate::types::Decode<T, X> for $db where T: Decode<X> {
            #[inline(always)]
            fn decode(val: Self::Value<'_>) -> $crate::Result<T> {
                use $crate::types::Value as _;
                let is_null = val.is_none();
                <T as Decode<X>>::decode(val).map_err(|e| match is_null {
                    true if !matches!(e, $crate::Error::UnexpectedNull(_)) => {
                        $crate::Error::UnexpectedNull(std::any::type_name::<T>().into())
                    }
                    _ => e,
                })
            }
        }

        impl<X, T: Encode<X>> Encode<X> for Option<T> {
            #[inline(always)]
            fn encode(&self) -> $crate::Result<<$db as $crate::types::Database>::Value<'_>> {
                use $crate::types::Value as _;
                match self {
                    Some(val) => val.encode(),
                    None => Ok(<$db as $crate::types::Database>::Value::none()),
                }
            }

            #[inline(always)]
            fn encode_owned<'a>(self) -> $crate::Result<<$db as $crate::types::Database>::Value<'a>> {
                use $crate::types::Value as _;
                match self {
                    Some(val) => val.encode_owned(),
                    None => Ok(<$db as $crate::types::Database>::Value::none()),
                }
            }
        }

        impl<'a, X, T> EncodeParam<'a, X> for Option<T> where T: EncodeParam<'a, X> {
            #[inline(always)]
            fn encode_param(self) -> $crate::Result<<$db as $crate::types::Database>::Value<'a>> {
                use $crate::types::Value as _;
                match self {
                    Some(val) => val.encode_param(),
                    None => Ok(<$db as $crate::types::Database>::Value::none()),
                }
            }
        }

        impl<'a, 'b: 'a, X, T> EncodeParam<'a, X> for &'b Option<T> where &'b T: EncodeParam<'a, X> {
            #[inline(always)]
            fn encode_param(self) -> $crate::Result<<$db as $crate::types::Database>::Value<'a>> {
                use $crate::types::Value as _;
                match self {
                    Some(val) => val.encode_param(),
                    None => Ok(<$db as $crate::types::Database>::Value::none()),
                }
            }
        }

        impl<X, T> Decode<X> for Option<T> where T: Decode<X> {
            #[inline(always)]
            fn decode(value: <$db as $crate::types::Database>::Value<'_>) -> $crate::Result<Self> {
                use $crate::types::Value as _;
                if value.is_none() {
                    Ok(None)
                } else {
                    T::decode(value).map(Some)
                }
            }
        }

        impl<X, T: Encode<X>> Encode<X> for Box<T> {
            #[inline(always)]
            fn encode(&self) -> $crate::Result<<$db as $crate::types::Database>::Value<'_>> {
                (**self).encode()
            }

            #[inline(always)]
            fn encode_owned<'a>(self) -> $crate::Result<<$db as $crate::types::Database>::Value<'a>> {
                (*self).encode_owned()
            }
        }

        impl<'a, X, T> EncodeParam<'a, X> for Box<T> where T: EncodeParam<'a, X> {
            #[inline(always)]
            fn encode_param(self) -> $crate::Result<<$db as $crate::types::Database>::Value<'a>> {
                (*self).encode_param()
            }
        }

        impl<'a, 'b: 'a, X, T> EncodeParam<'a, X> for &'b Box<T> where &'b T: EncodeParam<'a, X> {
            #[inline(always)]
            fn encode_param(self) -> $crate::Result<<$db as $crate::types::Database>::Value<'a>> {
                (&**self).encode_param()
            }
        }

        impl<X, T> Decode<X> for Box<T> where T: Decode<X> {
            #[inline(always)]
            fn decode(value: <$db as $crate::types::Database>::Value<'_>) -> $crate::Result<Self> {
                T::decode(value).map(Box::new)
            }
        }

        impl<X> Encode<X> for str
            where
                for<'a> &'a str: $crate::types::IntoValue<'a, $db> {
            #[inline(always)]
            fn encode(&self) -> $crate::Result<<$db as $crate::types::Database>::Value<'_>> {
                $crate::types::IntoValue::into_value(self)
            }
        }

        impl<X> Encode<X> for [u8]
            where
                for<'a> &'a [u8]: $crate::types::IntoValue<'a, $db> {
            #[inline(always)]
            fn encode(&self) -> $crate::Result<<$db as $crate::types::Database>::Value<'_>> {
                $crate::types::IntoValue::into_value(self)
            }
        }

        impl<X, T: ?Sized + Encode<X>> Encode<X> for &T {
            #[inline(always)]
            fn encode(&self) -> $crate::Result<<$db as $crate::types::Database>::Value<'_>> {
                (**self).encode()
            }
        }

        impl<'a, 'b: 'a, X> EncodeParam<'a, X> for &'b str
            where
                &'a str: $crate::types::IntoValue<'a, $db> {
            #[inline(always)]
            fn encode_param(self) -> $crate::Result<<$db as $crate::types::Database>::Value<'a>> {
                <&'a str as $crate::types::IntoValue<'a, $db>>::into_value(self)
            }
        }

        impl<'a, 'b: 'a, 'c, X> EncodeParam<'a, X> for &'c &'b str
            where
                &'a str: $crate::types::IntoValue<'a, $db> {
            #[inline(always)]
            fn encode_param(self) -> $crate::Result<<$db as $crate::types::Database>::Value<'a>> {
                <&'a str as $crate::types::IntoValue<'a, $db>>::into_value(*self)
            }
        }

        impl<'a, 'b: 'a, X> EncodeParam<'a, X> for &'b [u8]
            where
                &'a [u8]: $crate::types::IntoValue<'a, $db> {
            #[inline(always)]
            fn encode_param(self) -> $crate::Result<<$db as $crate::types::Database>::Value<'a>> {
                <&'a [u8] as $crate::types::IntoValue<'a, $db>>::into_value(self)
            }
        }

        impl<'a, 'b: 'a, 'c, X> EncodeParam<'a, X> for &'c &'b [u8]
            where
                &'a [u8]: $crate::types::IntoValue<'a, $db> {
            #[inline(always)]
            fn encode_param(self) -> $crate::Result<<$db as $crate::types::Database>::Value<'a>> {
                <&'a [u8] as $crate::types::IntoValue<'a, $db>>::into_value(*self)
            }
        }

        impl<X, const N: usize> Encode<X> for [u8; N]
            where
                for<'a> [u8; N]: $crate::types::IntoValue<'a, $db>,
                for<'a> &'a [u8; N]: $crate::types::IntoValue<'a, $db> {
            #[inline(always)]
            fn encode(&self) -> $crate::Result<<$db as $crate::types::Database>::Value<'_>> {
                $crate::types::IntoValue::into_value(self)
            }

            #[inline(always)]
            fn encode_owned<'a>(self) -> $crate::Result<<$db as $crate::types::Database>::Value<'a>> {
                $crate::types::IntoValue::into_value(self)
            }
        }

        impl<'a, X, const N: usize> EncodeParam<'a, X> for [u8; N]
            where
                [u8; N]: $crate::types::IntoValue<'a, $db> {
            #[inline(always)]
            fn encode_param(self) -> $crate::Result<<$db as $crate::types::Database>::Value<'a>> {
                $crate::types::IntoValue::into_value(self)
            }
        }

        impl<'a, 'b: 'a, X, const N: usize> EncodeParam<'a, X> for &'b [u8; N]
            where
                &'a [u8; N]: $crate::types::IntoValue<'a, $db> {
            #[inline(always)]
            fn encode_param(self) -> $crate::Result<<$db as $crate::types::Database>::Value<'a>> {
                <&'a [u8; N] as $crate::types::IntoValue<'a, $db>>::into_value(self)
            }
        }

        impl<'a, 'b: 'a, 'c, X, const N: usize> EncodeParam<'a, X> for &'c &'b [u8; N]
            where
                &'a [u8; N]: $crate::types::IntoValue<'a, $db> {
            #[inline(always)]
            fn encode_param(self) -> $crate::Result<<$db as $crate::types::Database>::Value<'a>> {
                <&'a [u8; N] as $crate::types::IntoValue<'a, $db>>::into_value(*self)
            }
        }

        impl<X, const N: usize> Decode<X> for [u8; N]
            where
                [u8; N]: $crate::types::FromValue<$db> {
            #[inline(always)]
            fn decode(value: <$db as $crate::types::Database>::Value<'_>) -> $crate::Result<Self> {
                use $crate::types::Value as _;
                if value.is_none() {
                    return Err($crate::Error::UnexpectedNull("Unexpected NULL for [u8; N]".into()));
                }
                $crate::types::FromValue::from_value(value)
            }
        }

        impl<T: ?Sized, X> $crate::types::EncodeRef<T, X> for $db
            where
                T: Encode<X> {
            #[inline(always)]
            fn encode_ref<'a>(val: &'a T) -> $crate::Result<Self::Value<'a>> {
                <T as Encode<X>>::encode(val)
            }
        }

        $crate::impl_platform_prim_codec!($db, $($prim),+);
    };
}