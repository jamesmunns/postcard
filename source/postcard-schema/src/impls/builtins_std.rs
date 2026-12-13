//! Implementations of the [`Schema`] trait for `std` types

use crate::{schema::DataModelType, Schema};

#[cfg_attr(docsrs, doc(cfg(any(feature = "alloc", feature = "std"))))]
impl<T: Schema> Schema for std::vec::Vec<T> {
    const SCHEMA: &'static DataModelType = &DataModelType::seq(T::SCHEMA, None);
}

#[cfg_attr(docsrs, doc(cfg(any(feature = "alloc", feature = "std"))))]
impl Schema for std::string::String {
    const SCHEMA: &'static DataModelType = &DataModelType::string(None);
}

#[cfg_attr(docsrs, doc(cfg(feature = "std")))]
impl Schema for std::path::PathBuf {
    const SCHEMA: &'static DataModelType = &DataModelType::string(None);
}

#[cfg_attr(docsrs, doc(cfg(any(feature = "alloc", feature = "std"))))]
impl<K: Schema, V: Schema> Schema for std::collections::HashMap<K, V> {
    const SCHEMA: &'static DataModelType = &DataModelType::map(K::SCHEMA, V::SCHEMA, None);
}

#[cfg_attr(docsrs, doc(cfg(any(feature = "alloc", feature = "std"))))]
impl<K: Schema, V: Schema> Schema for std::collections::BTreeMap<K, V> {
    const SCHEMA: &'static DataModelType = &DataModelType::map(K::SCHEMA, V::SCHEMA, None);
}

#[cfg_attr(docsrs, doc(cfg(any(feature = "alloc", feature = "std"))))]
impl<K: Schema> Schema for std::collections::HashSet<K> {
    const SCHEMA: &'static DataModelType = &DataModelType::seq(K::SCHEMA, None);
}

#[cfg_attr(docsrs, doc(cfg(any(feature = "alloc", feature = "std"))))]
impl<K: Schema> Schema for std::collections::BTreeSet<K> {
    const SCHEMA: &'static DataModelType = &DataModelType::seq(K::SCHEMA, None);
}

#[cfg_attr(docsrs, doc(cfg(any(feature = "alloc", feature = "std"))))]
impl<T: Schema> Schema for std::collections::VecDeque<T> {
    const SCHEMA: &'static DataModelType = &DataModelType::seq(T::SCHEMA, None);
}

#[cfg_attr(docsrs, doc(cfg(any(feature = "alloc", feature = "std"))))]
impl<T: ?Sized + Schema> Schema for std::boxed::Box<T> {
    const SCHEMA: &'static DataModelType = T::SCHEMA;
}

#[cfg_attr(docsrs, doc(cfg(any(feature = "alloc", feature = "std"))))]
impl<T: ?Sized + Schema + std::borrow::ToOwned> Schema for std::borrow::Cow<'_, T> {
    const SCHEMA: &'static DataModelType = T::SCHEMA;
}

#[cfg_attr(docsrs, doc(cfg(any(feature = "alloc", feature = "std"))))]
impl<T: ?Sized + Schema> Schema for std::rc::Rc<T> {
    const SCHEMA: &'static DataModelType = T::SCHEMA;
}

#[cfg_attr(docsrs, doc(cfg(any(feature = "alloc", feature = "std"))))]
impl<T: ?Sized + Schema> Schema for std::sync::Arc<T> {
    const SCHEMA: &'static DataModelType = T::SCHEMA;
}
