//! Finds the name of each type of car and locomotive in the person's language.

use std::collections::{HashMap, HashSet};

use dispatchrr_core::MessageError;
use dispatchrr_equipment::{CommonType, InventoryItem};
use dispatchrr_web_shell::words::message;

/// If the item has a model, such as `GP38-2`, this returns the model. If the
/// item has no model, this returns the name of the item's type. A type that a
/// person made up stays as the person typed it.
pub(crate) fn model_or_type(item: &InventoryItem) -> Result<String, MessageError> {
    let details = &item.details;

    if !details.common.model.is_empty() {
        return Ok(details.common.model.clone());
    }

    match details.common_type {
        Some(common_type) => type_text(common_type),
        None => Ok(details.type_name.clone()),
    }
}

/// Returns the names of all the types that the items have. The search needs
/// them.
pub(crate) fn type_names(
    items: &[InventoryItem],
) -> Result<HashMap<CommonType, String>, MessageError> {
    let types: HashSet<_> = items
        .iter()
        .filter_map(|item| item.details.common_type)
        .collect();
    let names = types.into_iter().map(|common_type| {
        let name = type_text(common_type)?;
        Ok((common_type, name))
    });
    names.collect()
}

/// Returns the name of a type, such as `Coal Hopper`.
fn type_text(common_type: CommonType) -> Result<String, MessageError> {
    match common_type {
        CommonType::BaggageCar => message("equipment-type-baggage-car"),
        CommonType::Boxcar => message("equipment-type-boxcar"),
        CommonType::Caboose => message("equipment-type-caboose"),
        CommonType::CoalCar => message("equipment-type-coal-car"),
        CommonType::CoilCar => message("equipment-type-coil-car"),
        CommonType::BulkheadFlatcar => message("equipment-type-bulkhead-flatcar"),
        CommonType::PaperBulkheadFlatcar => message("equipment-type-paper-bulkhead-flatcar"),
        CommonType::LumberBulkheadFlatcar => message("equipment-type-lumber-bulkhead-flatcar"),
        CommonType::LogFlatcar => message("equipment-type-log-flatcar"),
        CommonType::TrailerFlatcar => message("equipment-type-trailer-flatcar"),
        CommonType::LumberFlatcar => message("equipment-type-lumber-flatcar"),
        CommonType::Flatcar => message("equipment-type-flatcar"),
        CommonType::ScrapGondola => message("equipment-type-scrap-gondola"),
        CommonType::Gondola => message("equipment-type-gondola"),
        CommonType::ChemicalHopper => message("equipment-type-chemical-hopper"),
        CommonType::CementHopper => message("equipment-type-cement-hopper"),
        CommonType::CoalHopper => message("equipment-type-coal-hopper"),
        CommonType::EmptyCoalHopper => message("equipment-type-empty-coal-hopper"),
        CommonType::GrainHopper => message("equipment-type-grain-hopper"),
        CommonType::SandHopper => message("equipment-type-sand-hopper"),
        CommonType::Hopper => message("equipment-type-hopper"),
        CommonType::MaintenanceOfWayCar => message("equipment-type-maintenance-of-way-car"),
        CommonType::MaintenanceOfWayBoxcar => message("equipment-type-maintenance-of-way-boxcar"),
        CommonType::PassengerCar => message("equipment-type-passenger-car"),
        CommonType::MechanicalReefer => message("equipment-type-mechanical-reefer"),
        CommonType::Reefer => message("equipment-type-reefer"),
        CommonType::IceReefer => message("equipment-type-ice-reefer"),
        CommonType::StockCar => message("equipment-type-stock-car"),
        CommonType::FoodTankCar => message("equipment-type-food-tank-car"),
        CommonType::GasTankCar => message("equipment-type-gas-tank-car"),
        CommonType::KeroseneTankCar => message("equipment-type-kerosene-tank-car"),
        CommonType::OilTankCar => message("equipment-type-oil-tank-car"),
        CommonType::VegetableOilTankCar => message("equipment-type-vegetable-oil-tank-car"),
        CommonType::Diesel => message("equipment-type-diesel"),
        CommonType::Electric => message("equipment-type-electric"),
        CommonType::Locomotive => message("equipment-type-locomotive"),
        CommonType::GasTurbine => message("equipment-type-gas-turbine"),
        CommonType::Steam => message("equipment-type-steam"),
        CommonType::HeavySteam => message("equipment-type-heavy-steam"),
        CommonType::LightSteam => message("equipment-type-light-steam"),
        CommonType::DualServiceSteam => message("equipment-type-dual-service-steam"),
        CommonType::PassengerSteam => message("equipment-type-passenger-steam"),
        CommonType::Switcher => message("equipment-type-switcher"),
    }
}
