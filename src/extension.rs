pub mod factory;
pub mod uom;

use std::sync::Arc;

use polars::error::PolarsResult;
use polars_core::datatypes::extension::register_extension_type;

use crate::factory::UomExtensionTypeFactory;

/// Register all GeoArrow extension types into the Polars extension registry.
pub fn register_all_extensions() -> PolarsResult<()> {
    let factory = Arc::new(UomExtensionTypeFactory);

    register_extension_type(uom_schema::UomType::NAME, Some(factory.clone()))?;

    Ok(())
}