//! Counts the locomotives on a layout. A locomotive can have an equipment
//! record, a DCC record, or both. We do not count cars. If the equipment record
//! of a car holds the key of a DCC record, we skip that DCC record too. The
//! full rules are in `docs/architecture/0005-inventory.md`, section 5.

use std::collections::{HashMap, HashSet};

use petgraph::algo::dinics;
use petgraph::graph::DiGraph;

use crate::locomotive_link::has_code_or_copy_number;
use crate::{LinkEntry, link_records};

// Entries with the same road name, full road number, and base number. If
// several equipment entries name the same DCC record, `disputed_key` is the key
// of that record.
struct Group<'a> {
    entry: LinkEntry<'a>,
    disputed_key: Option<&'a str>,
    count: usize,
}

/// Counts the locomotives and skips the cars. If an equipment record and a DCC
/// record can be for the same locomotive, we count them once. An empty road
/// name matches any road name. For `dcc_was_read`, see [`link_records`].
pub fn count_locomotives(
    equipment: &[LinkEntry<'_>],
    dcc: &[LinkEntry<'_>],
    dcc_was_read: bool,
) -> usize {
    let links = link_records(equipment, dcc, dcc_was_read);
    let mut settled_dcc = links.settled_dcc();
    settled_dcc.extend(dcc_named_by_cars(equipment, dcc));
    let equipment_groups = group_other_entries(
        equipment,
        &links.settled_equipment(),
        &links.disputed_equipment,
    );
    let dcc_groups = group_other_entries(dcc, &settled_dcc, &links.disputed_dcc);
    let pairs = most_pairs(&equipment_groups, &dcc_groups);

    let locomotives = equipment.iter().filter(|entry| !entry.is_car).count();
    let dcc_only = dcc.len() - settled_dcc.len() - pairs;
    locomotives + dcc_only
}

// Finds the DCC entries that belong to cars, and returns their indexes. If a
// car and a locomotive both name the same DCC record, we assume that the record
// belongs to the car. The locomotive still counts because it has an equipment
// record.
fn dcc_named_by_cars(equipment: &[LinkEntry<'_>], dcc: &[LinkEntry<'_>]) -> HashSet<usize> {
    let cars = equipment.iter().filter(|entry| entry.is_car);
    let keys: HashSet<_> = cars.filter_map(|entry| entry.dcc_key).collect();
    let named = |entry: &LinkEntry<'_>| entry.dcc_key.is_some_and(|key| keys.contains(key));

    let entries = dcc.iter().enumerate();
    entries
        .filter(|(_, entry)| named(entry))
        .map(|(index, _)| index)
        .collect()
}

fn group_other_entries<'a>(
    entries: &[LinkEntry<'a>],
    settled: &HashSet<usize>,
    disputed: &[usize],
) -> Vec<Group<'a>> {
    let mut groups = HashMap::new();

    let entries = entries.iter().copied().enumerate();
    let locomotives = entries.filter(|(_, entry)| !entry.is_car);

    for (index, entry) in locomotives {
        let disputed_key = disputed.contains(&index).then_some(entry.dcc_key).flatten();

        // An entry with no base number can be paired only by its DCC key.
        if settled.contains(&index) || (disputed_key.is_none() && entry.parts.base.is_empty()) {
            continue;
        }

        let group = groups
            .entry((entry.road, entry.number, &entry.parts.base, disputed_key))
            .or_insert(Group {
                entry,
                disputed_key,
                count: 0,
            });
        group.count += 1;
    }

    groups.into_values().collect()
}

// Finds the largest number of pairs. In the graph, each pair is a path from
// `start` through an equipment group and a DCC group to `end`. The number on an
// edge is the most pairs that can use it.
fn most_pairs(equipment: &[Group<'_>], dcc: &[Group<'_>]) -> usize {
    let mut graph = DiGraph::<(), usize>::new();
    let start = graph.add_node(());
    let end = graph.add_node(());
    let dcc_nodes: Vec<_> = dcc.iter().map(|_| graph.add_node(())).collect();

    for (group, node) in dcc.iter().zip(&dcc_nodes) {
        graph.add_edge(*node, end, group.count);
    }

    for equipment_group in equipment {
        let equipment_node = graph.add_node(());
        graph.add_edge(start, equipment_node, equipment_group.count);

        for (dcc_group, dcc_node) in dcc.iter().zip(&dcc_nodes) {
            if may_be_same_locomotive(equipment_group, dcc_group) {
                graph.add_edge(equipment_node, *dcc_node, equipment_group.count);
            }
        }
    }

    let (pairs, _) = dinics(&graph, start, end);
    pairs
}

fn may_be_same_locomotive(equipment: &Group<'_>, dcc: &Group<'_>) -> bool {
    if equipment.disputed_key.is_some() && equipment.disputed_key == dcc.disputed_key {
        return true;
    }

    let (equipment, dcc) = (&equipment.entry, &dcc.entry);

    if equipment.parts.base.is_empty() {
        return false;
    }

    let roads_fit = equipment.road == dcc.road || equipment.road.is_empty() || dcc.road.is_empty();
    let both_have_code_or_copy = has_code_or_copy_number(equipment) && has_code_or_copy_number(dcc);
    let bases_fit = equipment.parts.base == dcc.parts.base && !both_have_code_or_copy;
    roads_fit && (equipment.number == dcc.number || bases_fit)
}
