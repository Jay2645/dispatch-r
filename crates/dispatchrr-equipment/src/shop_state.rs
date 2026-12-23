//! These functions find the place that an item is in. For an item in the shop,
//! they also find the reason. The rules are in
//! `docs/architecture/0005-inventory.md`, section 3.

use crate::{ItemPlace, LayoutSettings, NamedPlace, Place, PlaceLookup, Role, ShopState};

impl ItemPlace {
    /// Finds a place and every place around it. Returns `None` if no place has
    /// the key.
    pub fn find(key: &str, places: &PlaceLookup<'_>) -> Option<Self> {
        let mut path = places.path(key).into_iter().map(NamedPlace::from);

        Some(Self {
            place: path.next()?,
            inside: path.collect(),
        })
    }
}

impl From<&Place> for NamedPlace {
    fn from(place: &Place) -> Self {
        Self {
            key: place.key.clone(),
            name: place.name.clone(),
        }
    }
}

impl LayoutSettings {
    /// Returns the reason that an item in this place is in the shop. The value
    /// is `None` if the place is not in the shop or does not exist.
    pub fn shop_state(&self, key: &str, places: &PlaceLookup<'_>) -> Option<ShopState> {
        let item_place = ItemPlace::find(key, places)?;
        let role_of = |place: &Place| self.places.get(&place.key)?.role;
        let role = places.path(key).into_iter().find_map(role_of)?;

        // People name a shop track after a fault, such as "Broken coupler". If
        // someone marks a whole town as `Fault`, the name of the town does not
        // explain what is wrong with an item there.
        let is_marked = places.get(key).and_then(role_of).is_some();
        let names_reason = is_marked && places.contents(key).is_empty();

        match role {
            Role::Layout | Role::Storage => None,
            Role::Fault if names_reason => Some(ShopState::Fault(item_place.place)),
            Role::Stage if names_reason => Some(ShopState::Stage(item_place.place)),
            Role::Shop | Role::Fault | Role::Stage => Some(ShopState::Other(item_place)),
        }
    }
}
