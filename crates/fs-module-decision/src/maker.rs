//! The maker of the decision module for a program that links it in.
//!
//! Pattern: Abstract Factory (`fs_rpc::Maker`, key = provider id) over the one [`build`]. It needs the module `person` made
//! first (the root learns the owner there) and asks no other module. It reads no environment, no user id and no time zone.
//! The catalog is compiled in from copies inside the crate (`data/`), held byte for byte equal to `catalog/` by a test.

use std::io;
use std::pin::Pin;

use fs_kernel_registry::Keyed;
use fs_rpc::{CatalogFile, Guarded, Made, Maker, Start, prepare_data_dir};

use crate::core::{DecisionCore, PROVIDER};
use crate::store::Store;

const CATALOG: &[CatalogFile] = &[
    CatalogFile::new("commands.json", include_bytes!("../data/commands.json")),
    CatalogFile::new("forms.json", include_bytes!("../data/forms.json")),
];

/// The module over its store `objects.db` in [`Start::data`], behind its door. Call it inside the `LocalSet` of the program.
///
/// # Errors
/// The start value has no owner (nothing is made or opened then), the data folder is not private to this user or cannot be
/// made, or the store does not open.
pub async fn build(start: &Start) -> io::Result<Guarded<DecisionCore>> {
    let ports = start.ports()?;
    let data = prepare_data_dir(start.data())?;
    let file = data.join("objects.db");
    let path = file
        .to_str()
        .ok_or_else(|| io::Error::other("the data folder has no text name"))?;
    let refused = |e: fs_interfaces::module::Refusal| io::Error::other(e.detail());
    let store = Store::open(path, (start.clock())().millis())
        .await
        .map_err(refused)?;
    let core = DecisionCore::open(store).await.map_err(refused)?;
    Ok(Guarded::new(core, ports))
}

/// The maker of the module `decision`.
#[derive(Clone, Copy, Debug, Default)]
pub struct DecisionMaker;

/// The entry point every linked module has at its lib root: what a generated program lists.
#[must_use]
pub fn maker() -> Box<dyn Maker> {
    Box::new(DecisionMaker)
}

impl Keyed for DecisionMaker {
    fn key(&self) -> &str {
        PROVIDER
    }
}

impl Maker for DecisionMaker {
    fn needs(&self) -> &[&str] {
        &["person"]
    }

    fn catalog(&self) -> &'static [CatalogFile] {
        CATALOG
    }

    fn make(&self, start: Start) -> Pin<Box<dyn Future<Output = io::Result<Box<dyn Made>>> + '_>> {
        Box::pin(async move {
            let made: Box<dyn Made> = Box::new(build(&start).await?);
            Ok(made)
        })
    }
}
