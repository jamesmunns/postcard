//! Implementations of the [`Schema`] trait for foreign crates
//!
//! Each module requires the matching feature flag to be enabled.

pub(crate) mod builtins_maxlen;
pub mod builtins_nostd;

#[cfg(all(not(feature = "std"), feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(all(not(feature = "std"), feature = "alloc"))))]
pub mod builtins_alloc;

#[cfg(feature = "std")]
#[cfg_attr(docsrs, doc(cfg(feature = "std")))]
pub mod builtins_std;

#[cfg(feature = "bytes-v1_0")]
#[cfg_attr(docsrs, doc(cfg(feature = "bytes-v1_0")))]
pub mod bytes_v1_0;

#[cfg(feature = "chrono-v0_4")]
#[cfg_attr(docsrs, doc(cfg(feature = "chrono-v0_4")))]
pub mod chrono_v0_4;

#[cfg(feature = "enum-map-v3_0")]
#[cfg_attr(docsrs, doc(cfg(feature = "enum-map-v3_0")))]
pub mod enum_map_v3_0;

#[cfg(feature = "fixed-v1_0")]
#[cfg_attr(docsrs, doc(cfg(feature = "fixed-v1_0")))]
pub mod fixed_v1_0;

#[cfg(feature = "heapless-v0_7")]
#[cfg_attr(docsrs, doc(cfg(feature = "heapless-v0_7")))]
pub mod heapless_v0_7;

#[cfg(feature = "heapless-v0_8")]
#[cfg_attr(docsrs, doc(cfg(feature = "heapless-v0_8")))]
pub mod heapless_v0_8;

#[cfg(feature = "heapless-v0_9")]
#[cfg_attr(docsrs, doc(cfg(feature = "heapless-v0_9")))]
pub mod heapless_v0_9;

#[cfg(feature = "indexmap-v2_0")]
#[cfg_attr(docsrs, doc(cfg(feature = "indexmap-v2_0")))]
pub mod indexmap_v2_0;

#[cfg(feature = "log-v0_4")]
#[cfg_attr(docsrs, doc(cfg(feature = "log-v0_4")))]
pub mod log_v0_4;

#[cfg(feature = "nalgebra-v0_33")]
#[cfg_attr(docsrs, doc(cfg(feature = "nalgebra-v0_33")))]
pub mod nalgebra_v0_33;

#[cfg(feature = "nalgebra-v0_34")]
#[cfg_attr(docsrs, doc(cfg(feature = "nalgebra-v0_34")))]
pub mod nalgebra_v0_34;

#[cfg(feature = "nalgebra-v0_35")]
#[cfg_attr(docsrs, doc(cfg(feature = "nalgebra-v0_35")))]
pub mod nalgebra_v0_35;

#[cfg(feature = "num-complex-v0_4")]
#[cfg_attr(docsrs, doc(cfg(feature = "num-complex-v0_4")))]
pub mod num_complex_v0_4;

#[cfg(feature = "serde-big-array-v0_5")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde-big-array-v0_5")))]
pub mod serde_big_array_v0_5;

#[cfg(feature = "uom-v0_37")]
#[cfg_attr(docsrs, doc(cfg(feature = "uom-v0_37")))]
pub mod uom_v0_37;

#[cfg(feature = "uom-v0_38")]
#[cfg_attr(docsrs, doc(cfg(feature = "uom-v0_38")))]
pub mod uom_v0_38;

#[cfg(feature = "uuid-v1_0")]
#[cfg_attr(docsrs, doc(cfg(feature = "uuid-v1_0")))]
pub mod uuid_v1_0;
