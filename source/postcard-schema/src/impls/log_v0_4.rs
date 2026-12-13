//! Implementations of the [`Schema`] trait for the `log` crate v0.4

use crate::{
    schema::{Data, DataModelType, Variant},
    Schema,
};

#[cfg_attr(docsrs, doc(cfg(feature = "log-v0_4")))]
impl Schema for log_v0_4::Level {
    const SCHEMA: &'static DataModelType = &DataModelType::enumeration(
        "Level",
        &[
            &Variant::new("ERROR", Data::Unit),
            &Variant::new("WARN", Data::Unit),
            &Variant::new("INFO", Data::Unit),
            &Variant::new("DEBUG", Data::Unit),
            &Variant::new("TRACE", Data::Unit),
        ],
    );
}

#[cfg_attr(docsrs, doc(cfg(feature = "log-v0_4")))]
impl Schema for log_v0_4::LevelFilter {
    const SCHEMA: &'static DataModelType = &DataModelType::enumeration(
        "LevelFilter",
        &[
            &Variant::new("OFF", Data::Unit),
            &Variant::new("ERROR", Data::Unit),
            &Variant::new("WARN", Data::Unit),
            &Variant::new("INFO", Data::Unit),
            &Variant::new("DEBUG", Data::Unit),
            &Variant::new("TRACE", Data::Unit),
        ],
    );
}
