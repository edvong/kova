#[macro_export]
macro_rules! codec {
    // Encode-only registration: kova::codec!(AppCodec, encode: MyParam);
    ($codec:ty, encode: $($type:ty),+ $(,)?) => {
        $(
            impl<'a, 'b: 'a> $crate::codec::EncodeParam<'a, $codec> for &'b $type {
                #[inline(always)]
                fn encode_param(
                    self,
                ) -> $crate::Result<<$crate::types::Engine as $crate::types::Database>::Value<'a>> {
                    <$type as $crate::codec::Encode<$codec>>::encode(self)
                }
            }

            impl<'a, 'b: 'a, 'c> $crate::codec::EncodeParam<'a, $codec> for &'c &'b $type {
                #[inline(always)]
                fn encode_param(
                    self,
                ) -> $crate::Result<<$crate::types::Engine as $crate::types::Database>::Value<'a>> {
                    <$type as $crate::codec::Encode<$codec>>::encode(*self)
                }
            }

            impl<'a> $crate::codec::EncodeParam<'a, $codec> for $type {
                #[inline(always)]
                fn encode_param(
                    self,
                ) -> $crate::Result<<$crate::types::Engine as $crate::types::Database>::Value<'a>> {
                    <$type as $crate::codec::Encode<$codec>>::encode_owned(self)
                }
            }
        )+
    };

    // Decode-only registration: kova::codec!(AppCodec, decode: MyScalar);
    ($codec:ty, decode: $($type:ty),+ $(,)?) => {
        $(
            impl $crate::codec::DecodeColumn<$crate::types::Engine, $codec> for $type {
                #[inline(always)]
                fn extract_next(
                    row: &<$crate::types::Engine as $crate::types::Database>::Row<'_>,
                    idx: &mut ::core::primitive::usize,
                ) -> $crate::Result<Self> {
                    <Self as $crate::codec::DecodeColumn<$crate::types::Engine, $codec>>::extract_value(row, idx)
                }
            }
        )+
    };

    // Full codec registration: kova::codec!(AppCodec, Uuid, Url);
    ($codec:ty, $($type:ty),+ $(,)?) => {
        $(
            $crate::codec!($codec, encode: $type);
            $crate::codec!($codec, decode: $type);
        )+
    };
}

#[macro_export]
macro_rules! compatible {
    ($codec:ty, str => $($to:ty),+ $(,)? $( ; $($rest:tt)* )?) => {
        $crate::compatible!(@unsized $codec, str => $($to),+);
        $( $crate::compatible!(@next $codec, $($rest)*); )?
    };

    ($codec:ty, [$elem:ty] => $($to:ty),+ $(,)? $( ; $($rest:tt)* )?) => {
        $crate::compatible!(@unsized $codec, [$elem] => $($to),+);
        $( $crate::compatible!(@next $codec, $($rest)*); )?
    };

    // Explicit DST prefix, e.g. `?std::path::Path => MyPath`
    ($codec:ty, ?$from:ty => $($to:ty),+ $(,)? $( ; $($rest:tt)* )?) => {
        $crate::compatible!(@unsized $codec, $from => $($to),+);
        $( $crate::compatible!(@next $codec, $($rest)*); )?
    };

    ($codec:ty, $from:ty => $($to:ty),+ $(,)? $( ; $($rest:tt)* )?) => {
        $(
            $crate::compatible!(@unsized $codec, $from => $to);
            impl $crate::codec::Compatible<
                $crate::codec::Static<::core::option::Option<$to>>,
                $codec,
            > for $crate::codec::Static<::core::option::Option<$from>> {}
            impl<'a> $crate::codec::Compatible<
                $crate::codec::Static<::core::option::Option<$to>>,
                $codec,
            > for $crate::codec::Static<&'a ::core::option::Option<$from>> {}

            impl $crate::codec::UnifyBranch<$crate::codec::Static<$to>, $codec>
                for $crate::codec::Static<$from> {
                type Output = $crate::codec::Static<$to>;
            }
            impl $crate::codec::UnifyBranch<$crate::codec::Static<$from>, $codec>
                for $crate::codec::Static<$to> {
                type Output = $crate::codec::Static<$to>;
            }
            impl $crate::codec::UnifyBranch<
                $crate::codec::Static<::core::option::Option<$to>>,
                $codec,
            > for $crate::codec::Static<$from> {
                type Output = $crate::codec::Static<::core::option::Option<$to>>;
            }
            impl $crate::codec::UnifyBranch<$crate::codec::Static<$from>, $codec>
                for $crate::codec::Static<::core::option::Option<$to>> {
                type Output = $crate::codec::Static<::core::option::Option<$to>>;
            }
            impl $crate::codec::UnifyBranch<$crate::codec::Static<$to>, $codec>
                for $crate::codec::Static<::core::option::Option<$from>> {
                type Output = $crate::codec::Static<::core::option::Option<$to>>;
            }
            impl $crate::codec::UnifyBranch<
                $crate::codec::Static<::core::option::Option<$from>>,
                $codec,
            > for $crate::codec::Static<$to> {
                type Output = $crate::codec::Static<::core::option::Option<$to>>;
            }
            impl $crate::codec::UnifyBranch<
                $crate::codec::Static<::core::option::Option<$to>>,
                $codec,
            > for $crate::codec::Static<::core::option::Option<$from>> {
                type Output = $crate::codec::Static<::core::option::Option<$to>>;
            }
            impl $crate::codec::UnifyBranch<
                $crate::codec::Static<::core::option::Option<$from>>,
                $codec,
            > for $crate::codec::Static<::core::option::Option<$to>> {
                type Output = $crate::codec::Static<::core::option::Option<$to>>;
            }
        )+
        $( $crate::compatible!(@next $codec, $($rest)*); )?
    };

    (@next $codec:ty, ) => {};
    (@next $codec:ty, $($rest:tt)+) => {
        $crate::compatible!($codec, $($rest)+);
    };

    // Skips `Option<$from>` so `?Sized` types compile cleanly
    (@unsized $codec:ty, $from:ty => $($to:ty),+) => {
        $(
            impl $crate::codec::Compatible<$crate::codec::Static<$to>, $codec>
                for $crate::codec::Static<$from> {}
            impl<'a> $crate::codec::Compatible<$crate::codec::Static<$to>, $codec>
                for $crate::codec::Static<&'a $from> {}
            impl<'a, 'b> $crate::codec::Compatible<$crate::codec::Static<$to>, $codec>
                for $crate::codec::Static<&'b &'a $from> {}
            impl $crate::codec::Compatible<
                $crate::codec::Static<::core::option::Option<$to>>,
                $codec,
            > for $crate::codec::Static<$from> {}
            impl<'a> $crate::codec::Compatible<
                $crate::codec::Static<::core::option::Option<$to>>,
                $codec,
            > for $crate::codec::Static<&'a $from> {}
            impl<'a, 'b> $crate::codec::Compatible<
                $crate::codec::Static<::core::option::Option<$to>>,
                $codec,
            > for $crate::codec::Static<&'b &'a $from> {}
            impl<'a> $crate::codec::Compatible<
                $crate::codec::Static<::core::option::Option<$to>>,
                $codec,
            > for $crate::codec::Static<::core::option::Option<&'a $from>> {}
            impl<'a, 'b> $crate::codec::Compatible<
                $crate::codec::Static<::core::option::Option<$to>>,
                $codec,
            > for $crate::codec::Static<&'b ::core::option::Option<&'a $from>> {}

            impl<'a> $crate::codec::UnifyBranch<$crate::codec::Static<$to>, $codec>
                for $crate::codec::Static<&'a $from> {
                type Output = $crate::codec::Static<$to>;
            }
            impl<'a> $crate::codec::UnifyBranch<$crate::codec::Static<&'a $from>, $codec>
                for $crate::codec::Static<$to> {
                type Output = $crate::codec::Static<$to>;
            }
            impl<'a> $crate::codec::UnifyBranch<
                $crate::codec::Static<::core::option::Option<$to>>,
                $codec,
            > for $crate::codec::Static<&'a $from> {
                type Output = $crate::codec::Static<::core::option::Option<$to>>;
            }
            impl<'a> $crate::codec::UnifyBranch<$crate::codec::Static<&'a $from>, $codec>
                for $crate::codec::Static<::core::option::Option<$to>> {
                type Output = $crate::codec::Static<::core::option::Option<$to>>;
            }
            impl<'a> $crate::codec::UnifyBranch<$crate::codec::Static<$to>, $codec>
                for $crate::codec::Static<::core::option::Option<&'a $from>> {
                type Output = $crate::codec::Static<::core::option::Option<$to>>;
            }
            impl<'a> $crate::codec::UnifyBranch<
                $crate::codec::Static<::core::option::Option<&'a $from>>,
                $codec,
            > for $crate::codec::Static<$to> {
                type Output = $crate::codec::Static<::core::option::Option<$to>>;
            }
            impl<'a> $crate::codec::UnifyBranch<
                $crate::codec::Static<::core::option::Option<$to>>,
                $codec,
            > for $crate::codec::Static<::core::option::Option<&'a $from>> {
                type Output = $crate::codec::Static<::core::option::Option<$to>>;
            }
            impl<'a> $crate::codec::UnifyBranch<
                $crate::codec::Static<::core::option::Option<&'a $from>>,
                $codec,
            > for $crate::codec::Static<::core::option::Option<$to>> {
                type Output = $crate::codec::Static<::core::option::Option<$to>>;
            }
        )+
    };
}