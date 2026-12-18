//! Read multiple fields from a hash with [HMGET](https://redis.io/commands/hmget/).
//!
//! Both RESP2 and RESP3 return one result per requested field in order, including duplicates.
//! Missing fields yield `None`. If the key is missing, every result is `None`.
//!
//! ```
//! # async_std::task::block_on(async {
//! # use std_embedded_nal_async::Stack;
//! # use std_embedded_time::StandardClock;
//! # use embedded_redis::network::ConnectionHandler;
//! use embedded_redis::commands::hmget::HashMultiGetCommand;
//! # let stack = Stack::default();
//! # let clock = StandardClock::default();
//! # let handler = ConnectionHandler::resp3("127.0.0.1:6379".parse().unwrap());
//! # let client = handler.connect(&stack, Some(&clock)).await.unwrap();
//!
//! client.hset("hmget_example", "color", "blue").await.unwrap();
//! let values = client.hmget("hmget_example", ["color", "size"]).await.unwrap();
//! assert_eq!(values[0].as_ref().unwrap().as_str(), Some("blue"));
//! assert!(values[1].is_none());
//!
//! // The same lookup with an explicit command.
//! let command = HashMultiGetCommand::new("hmget_example", ["color", "size"]);
//! let values = client.send(command).await.unwrap();
//! # });
//! ```
use crate::commands::auth::AuthCommand;
use crate::commands::builder::{CommandBuilder, IntoArray, IsNullFrame, ToStringBytes};
use crate::commands::get::GetResponse;
use crate::commands::hello::HelloCommand;
use crate::commands::{Command, ResponseTypeError};
use crate::network::protocol::Protocol;
use crate::network::{Client, CommandErrors};
use alloc::vec::Vec;
use bytes::Bytes;
use embedded_io_async::{Read, Write};
use embedded_time::Clock;

/// Fetches selected fields from a single hash in one request.
pub struct HashMultiGetCommand {
    /// Key identifying the hash.
    key: Bytes,

    /// Field names in the order expected in the reply.
    fields: Vec<Bytes>,
}

impl HashMultiGetCommand {
    /// Accepts a key and one or more fields convertible to [Bytes].
    /// Redis returns an error if the field list is empty.
    pub fn new<K, I>(key: K, fields: I) -> Self
    where
        K: Into<Bytes>,
        I: IntoIterator,
        I::Item: Into<Bytes>,
    {
        Self {
            key: key.into(),
            fields: fields.into_iter().map(Into::into).collect(),
        }
    }
}

impl<F> Command<F> for HashMultiGetCommand
where
    F: From<CommandBuilder> + IntoArray + IsNullFrame + ToStringBytes,
{
    /// One optional value per field, including repeated fields.
    type Response = Vec<Option<GetResponse>>;

    /// Appends each field as a separate binary-safe argument.
    fn encode(&self) -> F {
        let mut builder = CommandBuilder::new("HMGET").arg(&self.key);

        for field in &self.fields {
            builder = builder.arg(field);
        }

        builder.into()
    }

    /// Rejects replies that cannot be matched to the requested fields.
    fn eval_response(&self, frame: F) -> Result<Self::Response, ResponseTypeError> {
        let values = frame.into_array().ok_or(ResponseTypeError {})?;
        if values.len() != self.fields.len() {
            return Err(ResponseTypeError {});
        }

        values.into_iter().map(GetResponse::from_frame).collect()
    }
}

impl<'a, T: Read + Write, C: Clock, P: Protocol> Client<'a, T, C, P>
where
    AuthCommand: Command<P::FrameType>,
    HelloCommand: Command<P::FrameType>,
{
    /// Reads one or more hash fields in order, returning `None` for each missing field.
    /// See [HashMultiGetCommand] for an example.
    pub async fn hmget<K, I>(&self, key: K, fields: I) -> Result<Vec<Option<GetResponse>>, CommandErrors>
    where
        K: Into<Bytes>,
        I: IntoIterator,
        I::Item: Into<Bytes>,
        P::FrameType: From<CommandBuilder> + IntoArray + IsNullFrame + ToStringBytes,
    {
        self.send(HashMultiGetCommand::new(key, fields)).await
    }
}
