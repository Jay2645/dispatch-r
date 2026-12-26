//! Lists the types of cars and locomotives that Dispatch-R can name in each of
//! its languages. The code that reads another program's files looks up each of
//! that program's types in this list.

use serde::{Deserialize, Serialize};

/// A type of car or locomotive that many layouts have. The name of each type is
/// in this crate's text files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CommonType {
    /// A car for baggage.
    BaggageCar,
    /// An enclosed car with doors in its sides.
    Boxcar,
    /// The crew's car at the end of a freight train.
    Caboose,
    /// A car for coal. It may be a hopper or a gondola.
    CoalCar,
    /// A car for coils of steel.
    CoilCar,
    /// A flatcar with a wall at each end.
    BulkheadFlatcar,
    /// A bulkhead flatcar for paper.
    PaperBulkheadFlatcar,
    /// A bulkhead flatcar for lumber.
    LumberBulkheadFlatcar,
    /// A flatcar for logs.
    LogFlatcar,
    /// A flatcar for truck trailers.
    TrailerFlatcar,
    /// A flatcar for lumber.
    LumberFlatcar,
    /// An open car with a flat floor and no sides.
    Flatcar,
    /// A gondola for scrap metal.
    ScrapGondola,
    /// An open car with low sides.
    Gondola,
    /// A hopper for chemicals.
    ChemicalHopper,
    /// A hopper for cement.
    CementHopper,
    /// A hopper for coal.
    CoalHopper,
    /// A coal hopper that always runs empty.
    EmptyCoalHopper,
    /// A hopper for grain.
    GrainHopper,
    /// A hopper for sand.
    SandHopper,
    /// A car that empties through doors in its floor.
    Hopper,
    /// A car for track work.
    MaintenanceOfWayCar,
    /// A boxcar for track work.
    MaintenanceOfWayBoxcar,
    /// Any car that carries people.
    PassengerCar,
    /// A reefer with a cooling machine.
    MechanicalReefer,
    /// A refrigerator car.
    Reefer,
    /// A reefer cooled by ice.
    IceReefer,
    /// A car for livestock.
    StockCar,
    /// A tank car for food.
    FoodTankCar,
    /// A tank car for gas.
    GasTankCar,
    /// A tank car for kerosene.
    KeroseneTankCar,
    /// A tank car for oil.
    OilTankCar,
    /// A tank car for vegetable oil.
    VegetableOilTankCar,
    /// A diesel locomotive.
    Diesel,
    /// An electric locomotive.
    Electric,
    /// Any locomotive.
    Locomotive,
    /// A gas turbine locomotive.
    GasTurbine,
    /// A steam locomotive.
    Steam,
    /// A heavy steam locomotive.
    HeavySteam,
    /// A light steam locomotive.
    LightSteam,
    /// A steam locomotive for both freight and passenger trains.
    DualServiceSteam,
    /// A steam locomotive for passenger trains.
    PassengerSteam,
    /// A locomotive for switching cars.
    Switcher,
}
