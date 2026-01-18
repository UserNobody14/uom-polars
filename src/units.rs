/**
* Units of Measurement
* This module contains the uom library implementations for polars extensions typing
*/
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct UomType(uom::Uom);

impl UomType {
    pub fn new(inner: uom::Uom) -> Self {
        Self(inner)
    }

    pub fn inner(&self) -> &uom::Uom {
        &self.0
    }
}

impl ExtensionTypeImpl for UomType {
    fn name(&self) -> Cow<'_, str> {
        Cow::Borrowed(uom::Uom::NAME)
    }

    fn serialize_metadata(&self) -> Option<Cow<'_, str>> {
        self.0.serialize_metadata().map(Cow::Owned)
    }

    fn dyn_clone(&self) -> Box<dyn ExtensionTypeImpl> {
        Box::new(self.clone())
    }

    fn dyn_eq(&self, other: &dyn ExtensionTypeImpl) -> bool {
        let Some(other) = (other as &dyn Any).downcast_ref::<Self>() else {
            return false;
        };

        self == other
    }

    fn dyn_hash(&self) -> u64 {
        PlFixedStateQuality::default().hash_one(self)
    }

    fn dyn_display(&self) -> Cow<'_, str> {
        Cow::Owned(format!("{:?}", self.0))
    }

    fn dyn_debug(&self) -> Cow<'_, str> {
        Cow::Owned(format!("{:?}", self.0))
    }
}
