//! Counts the locomotives on a layout. A locomotive can have an equipment
//! record, a DCC record, or both. The full rules are in
//! `docs/architecture/0005-inventory.md`, section 5.

use std::collections::{HashMap, HashSet};

use petgraph::algo::dinics;
use petgraph::graph::DiGraph;

use crate::locomotive_link::has_code_or_copy_number;
use crate::{LocomotiveEntry, link_locomotives};

// Entries with the same road name, full road number, and base number.
struct Group<'a> {
    entry: LocomotiveEntry<'a>,
    count: usize,
}

/// Counts a linked equipment entry and DCC entry as one locomotive. We then
/// pair as many of the other entries as possible and count each pair as one. An
/// empty road name matches any road name.
pub fn count_locomotives(equipment: &[LocomotiveEntry<'_>], dcc: &[LocomotiveEntry<'_>]) -> usize {
    let links = link_locomotives(equipment, dcc);
    let linked_equipment = links.iter().map(|link| link.equipment).collect();
    let linked_dcc = links.iter().map(|link| link.dcc).collect();
    let equipment_groups = group_unlinked_entries(equipment, &linked_equipment);
    let dcc_groups = group_unlinked_entries(dcc, &linked_dcc);

    let pairs = most_pairs(&equipment_groups, &dcc_groups);
    equipment.len() + dcc.len() - links.len() - pairs
}

fn group_unlinked_entries<'a>(
    entries: &[LocomotiveEntry<'a>],
    linked: &HashSet<usize>,
) -> Vec<Group<'a>> {
    let mut groups = HashMap::new();

    for (index, entry) in entries.iter().copied().enumerate() {
        // An entry with no base number cannot be paired.
        if linked.contains(&index) || entry.parts.base.is_empty() {
            continue;
        }

        let group = groups
            .entry((entry.road, entry.number, &entry.parts.base))
            .or_insert(Group { entry, count: 0 });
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
            if may_be_same_locomotive(&equipment_group.entry, &dcc_group.entry) {
                graph.add_edge(equipment_node, *dcc_node, equipment_group.count);
            }
        }
    }

    let (pairs, _) = dinics(&graph, start, end);
    pairs
}

fn may_be_same_locomotive(equipment: &LocomotiveEntry<'_>, dcc: &LocomotiveEntry<'_>) -> bool {
    let roads_fit = equipment.road == dcc.road || equipment.road.is_empty() || dcc.road.is_empty();
    let both_have_code_or_copy = has_code_or_copy_number(equipment) && has_code_or_copy_number(dcc);
    let bases_fit = equipment.parts.base == dcc.parts.base && !both_have_code_or_copy;
    roads_fit && (equipment.number == dcc.number || bases_fit)
}
