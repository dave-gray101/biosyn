#![doc = include_str!("../README.md")]
#![cfg_attr(docsrs, feature(doc_cfg))]

pub mod discriminant;
#[cfg(feature = "split_by_discriminant")]
#[cfg_attr(docsrs, doc(cfg(feature = "split_by_discriminant")))]
pub mod split_by_discriminant;
