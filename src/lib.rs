//! MCP server for [Taiga](https://taiga.io) project management.
//!
//! The crate exposes a [`TaigaServer`] that can be served over the Model
//! Context Protocol, plus the underlying [`client::TaigaClient`] used to talk
//! to the Taiga REST API v1.
//!
//! Configuration is read from the environment (see [`config::Config`]).

pub mod client;
pub mod config;
pub mod error;
pub mod mcp;
pub mod tools;

pub use client::TaigaClient;
pub use config::Config;
pub use error::TaigaError;
pub use mcp::TaigaServer;
