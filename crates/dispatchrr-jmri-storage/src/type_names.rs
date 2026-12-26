//! Matches the types that come with [JMRI](https://www.jmri.org/) to the types
//! in `dispatchrr-equipment`. See "The types that come with JMRI" in
//! `docs/reference/jmri-inventory-files.md`.

use dispatchrr_equipment::CommonType;

const CAR_TYPES: &[(&str, CommonType)] = &[
    ("Baggage", CommonType::BaggageCar),
    ("Boxcar", CommonType::Boxcar),
    ("Caboose", CommonType::Caboose),
    ("Coal", CommonType::CoalCar),
    ("Coilcar", CommonType::CoilCar),
    ("FlatBulkHead", CommonType::BulkheadFlatcar),
    ("FlatBHPaper", CommonType::PaperBulkheadFlatcar),
    ("FlatBHWood", CommonType::LumberBulkheadFlatcar),
    ("FlatTimber", CommonType::LogFlatcar),
    ("FlatTrailer", CommonType::TrailerFlatcar),
    ("FlatWood", CommonType::LumberFlatcar),
    ("Flatcar", CommonType::Flatcar),
    ("Gon-scrap", CommonType::ScrapGondola),
    ("Gondola", CommonType::Gondola),
    ("HopChem", CommonType::ChemicalHopper),
    ("HopCmnt", CommonType::CementHopper),
    ("HopCoal", CommonType::CoalHopper),
    ("HopCoal-Ety", CommonType::EmptyCoalHopper),
    ("HopGrain", CommonType::GrainHopper),
    ("HopSand", CommonType::SandHopper),
    ("Hopper", CommonType::Hopper),
    ("MOW", CommonType::MaintenanceOfWayCar),
    ("MOWBox", CommonType::MaintenanceOfWayBoxcar),
    ("Passenger", CommonType::PassengerCar),
    ("ReefMech", CommonType::MechanicalReefer),
    ("Reefer", CommonType::Reefer),
    ("ReeferIce", CommonType::IceReefer),
    ("Stock", CommonType::StockCar),
    ("Tank Food", CommonType::FoodTankCar),
    ("Tank Gas", CommonType::GasTankCar),
    ("Tank Kero", CommonType::KeroseneTankCar),
    ("Tank Oil", CommonType::OilTankCar),
    ("Tank Veg", CommonType::VegetableOilTankCar),
];

const LOCOMOTIVE_TYPES: &[(&str, CommonType)] = &[
    ("Diesel", CommonType::Diesel),
    ("Electric", CommonType::Electric),
    ("Engine", CommonType::Locomotive),
    ("Gas Turbine", CommonType::GasTurbine),
    ("Steam", CommonType::Steam),
    ("Steam-heavy", CommonType::HeavySteam),
    ("Steam-light", CommonType::LightSteam),
    ("Steam-mixed", CommonType::DualServiceSteam),
    ("Steam-pass", CommonType::PassengerSteam),
    ("Switcher", CommonType::Switcher),
];

/// Finds the type of a car. If the name is not in [`CAR_TYPES`], this returns
/// `None`. AAR codes and made-up types are not in the table.
pub(crate) fn car_type(jmri_name: &str) -> Option<CommonType> {
    find(CAR_TYPES, jmri_name)
}

/// Finds the type of a locomotive. If the name is not in [`LOCOMOTIVE_TYPES`],
/// this returns `None`.
pub(crate) fn locomotive_type(jmri_name: &str) -> Option<CommonType> {
    find(LOCOMOTIVE_TYPES, jmri_name)
}

fn find(types: &[(&str, CommonType)], jmri_name: &str) -> Option<CommonType> {
    types
        .iter()
        .find(|(name, _)| *name == jmri_name)
        .map(|(_, common_type)| *common_type)
}
