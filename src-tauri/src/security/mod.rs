//! Native security boundary. Unsafe code is confined to the Windows handle broker.
#![deny(unsafe_code)]

pub mod gates;
pub mod grants;
pub mod secure_path;
pub mod secure_file;
pub mod serialization;
pub mod directory_broker;

pub mod output_broker;
