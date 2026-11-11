use chrono::{DateTime, Utc};
use jiff::Timestamp;
use kova::codec::*;
use kova::{Error, Result};
use models::runtime::event_log::{AuditPayload, Decimal, TagList};
use models::runtime::post_view::{Author, CommentDto};
use std::borrow::Cow;
use std::collections::HashMap;
use std::str::FromStr;
use url::Url;
use uuid::Uuid;

// Intentionally does NOT implement `Clone` to verify that `Client<AppCodec>`
// supports `.clone()` and `#[derive(Clone)]` on repositories without `AppCodec: Clone`.
pub struct AppCodec;

pub struct ViewCodec;

impl Encode<AppCodec> for Uuid {
    fn encode(&self) -> Result<Value<'_>> {
        Ok(Value::Blob(Cow::Borrowed(self.as_bytes())))
    }
}
impl Decode<AppCodec> for Uuid {
    fn decode(value: Value<'_>) -> Result<Self> {
        match value {
            Value::Blob(b) => Uuid::from_slice(&b).map_err(|e| Error::ParseError(e.to_string())),
            Value::Text(t) => Uuid::parse_str(&t).map_err(|e| Error::ParseError(e.to_string())),
            _ => Err(Error::TypeMismatch("Expected Blob or Text for Uuid".into())),
        }
    }
}

impl Encode<AppCodec> for Url {
    fn encode(&self) -> Result<Value<'_>> {
        Ok(Value::Text(Cow::Borrowed(self.as_str())))
    }

    fn encode_owned<'a>(self) -> Result<Value<'a>> {
        Ok(Value::Text(Cow::Owned(String::from(self))))
    }
}
impl Decode<AppCodec> for Url {
    fn decode(value: Value<'_>) -> Result<Self> {
        match value {
            Value::Text(t) => Url::parse(&t).map_err(|e| Error::ParseError(e.to_string())),
            _ => Err(Error::TypeMismatch("Expected Text for Url".into())),
        }
    }
}

impl Encode<AppCodec> for DateTime<Utc> {
    fn encode(&self) -> Result<Value<'_>> {
        Ok(Value::Int8(self.timestamp_millis()))
    }
}
impl Decode<AppCodec> for DateTime<Utc> {
    fn decode(value: Value<'_>) -> Result<Self> {
        match value {
            Value::Int8(ts) => DateTime::from_timestamp_millis(ts)
                .ok_or_else(|| Error::ParseError("Invalid timestamp millis".into())),
            _ => Err(Error::TypeMismatch("Expected Int8 for DateTime<Utc>".into())),
        }
    }
}

impl Encode<AppCodec> for Timestamp {
    fn encode(&self) -> Result<Value<'_>> {
        Ok(Value::Text(Cow::Owned(self.to_string())))
    }
}
impl Decode<AppCodec> for Timestamp {
    fn decode(value: Value<'_>) -> Result<Self> {
        match value {
            Value::Text(t) => Timestamp::from_str(&t).map_err(|e| Error::ParseError(e.to_string())),
            _ => Err(Error::TypeMismatch("Expected Text for Timestamp".into())),
        }
    }
}

impl Encode<AppCodec> for HashMap<String, String> {
    fn encode(&self) -> Result<Value<'_>> {
        let json_str =
            serde_json::to_string(self).map_err(|e| Error::ConversionError(e.to_string()))?;
        Ok(Value::Text(Cow::Owned(json_str)))
    }
}
impl Decode<AppCodec> for HashMap<String, String> {
    fn decode(value: Value<'_>) -> Result<Self> {
        match value {
            Value::Text(t) => {
                serde_json::from_str(&t).map_err(|e| Error::ParseError(e.to_string()))
            }
            _ => Err(Error::TypeMismatch("Expected Text for HashMap".into())),
        }
    }
}

impl Encode<AppCodec> for Decimal {
    fn encode(&self) -> Result<Value<'_>> {
        Ok(Value::Int8(self.0))
    }
}
impl Decode<AppCodec> for Decimal {
    fn decode(value: Value<'_>) -> Result<Self> {
        match value {
            Value::Int8(v) => Ok(Decimal(v)),
            _ => Err(Error::TypeMismatch("Expected Int8 for Decimal".into())),
        }
    }
}

impl Encode<AppCodec> for AuditPayload {
    fn encode(&self) -> Result<Value<'_>> {
        let s = serde_json::to_string(self).map_err(|e| Error::ConversionError(e.to_string()))?;
        Ok(Value::Text(Cow::Owned(s)))
    }
}
impl Decode<AppCodec> for AuditPayload {
    fn decode(value: Value<'_>) -> Result<Self> {
        match value {
            Value::Text(t) => serde_json::from_str(&t).map_err(|e| Error::ParseError(e.to_string())),
            _ => Err(Error::TypeMismatch("Expected Text for AuditPayload".into())),
        }
    }
}

impl Encode<AppCodec> for TagList {
    fn encode(&self) -> Result<Value<'_>> {
        Encode::<AppCodec>::encode(&self.0)
    }

    fn encode_owned<'a>(self) -> Result<Value<'a>> {
        Encode::<AppCodec>::encode_owned(self.0)
    }
}
impl Decode<AppCodec> for TagList {
    fn decode(value: Value<'_>) -> Result<Self> {
        <Vec<String> as Decode<AppCodec>>::decode(value).map(TagList)
    }
}

// Custom domain capabilities under AppCodec
impl CanString<AppCodec> for Url {}
impl CanMath<AppCodec> for Decimal {}
impl CanPgJsonb<AppCodec> for AuditPayload {}
impl CanPgArray<AppCodec> for TagList {}

codec!(
    AppCodec,
    Uuid,
    Url,
    DateTime<Utc>,
    Timestamp,
    HashMap<String, String>,
    Decimal,
    AuditPayload,
    TagList,
);

compatible!(
    AppCodec,
    str => Url;
    String => Url;
    i64 => Decimal;
);
impl<'a> Compatible<Static<TagList>, AppCodec> for Static<&'a [&'a str]> {}
impl<'a> Compatible<Static<Option<TagList>>, AppCodec> for Static<&'a [&'a str]> {}

// ViewCodec for PostView JSONB projections
impl Decode<ViewCodec> for Author {
    fn decode(value: Value<'_>) -> Result<Self> {
        match value {
            Value::Text(t) => {
                serde_json::from_str(&t).map_err(|e| Error::ParseError(e.to_string()))
            }
            _ => Err(Error::TypeMismatch("Expected Text(JSON) for Author".into())),
        }
    }
}

impl Decode<ViewCodec> for Vec<CommentDto> {
    fn decode(value: Value<'_>) -> Result<Self> {
        match value {
            Value::Text(t) => {
                serde_json::from_str(&t).map_err(|e| Error::ParseError(e.to_string()))
            }
            _ => Err(Error::TypeMismatch("Expected Text(JSON) for Vec<CommentDto>".into())),
        }
    }
}

codec!(ViewCodec, decode: Author, Vec<CommentDto>);