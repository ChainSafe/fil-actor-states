// Copyright 2019-2022 ChainSafe Systems
// SPDX-License-Identifier: Apache-2.0, MIT

use fvm_ipld_encoding::tuple::*;
use fvm_shared4::METHOD_CONSTRUCTOR;
use num_derive::FromPrimitive;

/// System actor methods.
#[derive(FromPrimitive)]
#[repr(u64)]
pub enum Method {
    Constructor = METHOD_CONSTRUCTOR,
}

/// The state root's `ActorTypes` links to the builtin actor manifest.
/// See [FIP-0123](https://github.com/filecoin-project/FIPs/blob/master/FIPS/fip-0123.md#actortypes).
#[derive(Default, Deserialize_tuple, Serialize_tuple, Debug, Clone)]
pub struct State {}
