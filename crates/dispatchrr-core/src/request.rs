//! This module reads the ID of a request and makes a fingerprint of the
//! request's contents. See record 0012, section 3, for how Dispatch-R uses
//! them.

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::{Number, Value};
use sha2::{Digest, Sha256};

use crate::PermanentId;

/// A sender adds this field to accept what the program that keeps the layout
/// would do. The fingerprint leaves this field out. See record 0012, section 3.
const AGREED: &str = "agreed";

/// RFC 8785 writes every number as a 64-bit float. From this size on, a float
/// cannot hold every whole number.
const FIRST_UNSAFE_NUMBER: f64 = 9_007_199_254_740_992.0;

/// This type holds the ID and the fingerprint of a request. Dispatch-R refuses
/// a repeated ID if the fingerprint differs or the sender differs. The sender
/// is not part of this type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RequestStamp {
    /// The ID that the sender chose.
    pub id: PermanentId,
    /// The fingerprint of the request.
    pub fingerprint: RequestFingerprint,
}

/// The SHA-256 hash of a request. Saved files store the hash in hex. A sender
/// that sends a request again has to send the same content.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequestFingerprint(#[serde(with = "hex::serde")] [u8; 32]);

/// The reason that Dispatch-R could not make a [`RequestStamp`].
#[derive(Debug)]
#[non_exhaustive]
pub enum RequestError {
    /// The `id` field of the request is missing, or its value is not a
    /// [`PermanentId`].
    NoId,
    /// The request holds a value of 2^53 or more, or of -2^53 or less. The
    /// fingerprint could not tell that value from the value next to it.
    NumberTooLarge,
    /// Dispatch-R could not write out the JSON that it hashes.
    Unwritable(serde_json::Error),
}

impl fmt::Display for RequestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoId => write!(f, "the request has no readable ID"),
            Self::NumberTooLarge => write!(f, "a number in the request is too large"),
            Self::Unwritable(cause) => write!(f, "the request could not be written: {cause}"),
        }
    }
}

impl std::error::Error for RequestError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::NoId | Self::NumberTooLarge => None,
            Self::Unwritable(cause) => Some(cause),
        }
    }
}

impl RequestStamp {
    /// Reads the ID of a request and makes its fingerprint. If you pass the
    /// request as the sender sent it, a new field in a type cannot change the
    /// fingerprint.
    ///
    /// # Errors
    ///
    /// Returns [`RequestError::NoId`] if the request has no readable ID.
    /// Returns [`RequestError::NumberTooLarge`] for a value of 2^53 or more, or
    /// of -2^53 or less. Returns [`RequestError::Unwritable`] if the request
    /// cannot be written out.
    pub fn of(request: &Value) -> Result<Self, RequestError> {
        let fields = request.as_object().ok_or(RequestError::NoId)?;
        let id = fields
            .get("id")
            .and_then(Value::as_str)
            .and_then(|text| text.parse().ok())
            .ok_or(RequestError::NoId)?;

        let content: BTreeMap<_, _> = fields.iter().filter(|(name, _)| *name != AGREED).collect();

        if content.values().copied().any(holds_a_large_number) {
            return Err(RequestError::NumberTooLarge);
        }

        // RFC 8785 gives one way to write a JSON value. As a result, the order
        // of the fields and the white space do not change the fingerprint.
        let written =
            serde_json_canonicalizer::to_vec(&content).map_err(RequestError::Unwritable)?;

        Ok(Self {
            id,
            fingerprint: RequestFingerprint(Sha256::digest(written).into()),
        })
    }
}

fn holds_a_large_number(value: &Value) -> bool {
    match value {
        Value::Number(number) => is_large(number),
        Value::Array(items) => items.iter().any(holds_a_large_number),
        Value::Object(fields) => fields.values().any(holds_a_large_number),
        _ => false,
    }
}

fn is_large(number: &Number) -> bool {
    number
        .as_f64()
        .is_some_and(|float| float.abs() >= FIRST_UNSAFE_NUMBER)
}
