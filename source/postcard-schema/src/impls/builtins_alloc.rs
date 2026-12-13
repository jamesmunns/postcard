//! Implementations of the [`Schema`] trait for `alloc` types

use crate::{schema::DataModelType, Schema};

extern crate alloc;

#[cfg_attr(docsrs, doc(cfg(any(feature = "alloc", feature = "std"))))]
impl<T: Schema> Schema for alloc::vec::Vec<T> {
    const SCHEMA: &'static DataModelType = &DataModelType::seq(T::SCHEMA, None);
}

#[cfg_attr(docsrs, doc(cfg(any(feature = "alloc", feature = "std"))))]
impl Schema for alloc::string::String {
    const SCHEMA: &'static DataModelType = &DataModelType::string(None);
}

#[cfg_attr(docsrs, doc(cfg(any(feature = "alloc", feature = "std"))))]
impl<K: Schema, V: Schema> Schema for alloc::collections::BTreeMap<K, V> {
    const SCHEMA: &'static DataModelType = &DataModelType::map(K::SCHEMA, V::SCHEMA, None);
}

#[cfg_attr(docsrs, doc(cfg(any(feature = "alloc", feature = "std"))))]
impl<K: Schema> Schema for alloc::collections::BTreeSet<K> {
    const SCHEMA: &'static DataModelType = &DataModelType::seq(K::SCHEMA, None);
}

#[cfg_attr(docsrs, doc(cfg(any(feature = "alloc", feature = "std"))))]
impl<T: Schema> Schema for alloc::collections::VecDeque<T> {
    const SCHEMA: &'static DataModelType = &DataModelType::seq(T::SCHEMA, None);
}

#[cfg_attr(docsrs, doc(cfg(any(feature = "alloc", feature = "std"))))]
impl<T: ?Sized + Schema> Schema for alloc::boxed::Box<T> {
    const SCHEMA: &'static DataModelType = T::SCHEMA;
}

#[cfg_attr(docsrs, doc(cfg(any(feature = "alloc", feature = "std"))))]
impl<T: ?Sized + Schema + alloc::borrow::ToOwned> Schema for alloc::borrow::Cow<'_, T> {
    const SCHEMA: &'static DataModelType = T::SCHEMA;
}

#[cfg_attr(docsrs, doc(cfg(any(feature = "alloc", feature = "std"))))]
impl<T: ?Sized + Schema> Schema for alloc::rc::Rc<T> {
    const SCHEMA: &'static DataModelType = T::SCHEMA;
}
