//! Counts the locomotives on a layout. A locomotive can be in Operations, in
//! the roster, or in both. The full rules are in
//! `docs/architecture/0005-inventory.md`, section 5.

use std::collections::{HashMap, HashSet};

use petgraph::algo::dinics;
use petgraph::graph::DiGraph;

use crate::roster_link::has_code_or_copy_number;
use crate::{LocomotiveEntry, link_engines_to_roster};

// Entries with the same road name, full road number, and base number.
struct Group<'a> {
    entry: LocomotiveEntry<'a>,
    count: usize,
}

/// Counts a linked engine and roster entry as one locomotive. It then pairs as
/// many of the other entries as possible and counts each pair as one. An empty
/// road name matches any road name.
pub fn count_locomotives(engines: &[LocomotiveEntry<'_>], roster: &[LocomotiveEntry<'_>]) -> usize {
    let links = link_engines_to_roster(engines, roster);
    let linked_engines = links.iter().map(|link| link.engine).collect();
    let linked_roster = links.iter().map(|link| link.roster_entry).collect();
    let engine_groups = group_unlinked_entries(engines, &linked_engines);
    let roster_groups = group_unlinked_entries(roster, &linked_roster);

    let pairs = most_pairs(&engine_groups, &roster_groups);
    engines.len() + roster.len() - links.len() - pairs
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
// `start` through an engine group and a roster group to `end`. The number on an
// edge is the most pairs that can use it.
fn most_pairs(engines: &[Group<'_>], roster: &[Group<'_>]) -> usize {
    let mut graph = DiGraph::<(), usize>::new();
    let start = graph.add_node(());
    let end = graph.add_node(());
    let roster_nodes: Vec<_> = roster.iter().map(|_| graph.add_node(())).collect();

    for (group, node) in roster.iter().zip(&roster_nodes) {
        graph.add_edge(*node, end, group.count);
    }

    for engine_group in engines {
        let engine_node = graph.add_node(());
        graph.add_edge(start, engine_node, engine_group.count);

        for (roster_group, roster_node) in roster.iter().zip(&roster_nodes) {
            if may_be_same_locomotive(&engine_group.entry, &roster_group.entry) {
                graph.add_edge(engine_node, *roster_node, engine_group.count);
            }
        }
    }

    let (pairs, _) = dinics(&graph, start, end);
    pairs
}

fn may_be_same_locomotive(engine: &LocomotiveEntry<'_>, entry: &LocomotiveEntry<'_>) -> bool {
    let roads_fit = engine.road == entry.road || engine.road.is_empty() || entry.road.is_empty();
    let both_have_code_or_copy = has_code_or_copy_number(engine) && has_code_or_copy_number(entry);
    let bases_fit = engine.parts.base == entry.parts.base && !both_have_code_or_copy;
    roads_fit && (engine.number == entry.number || bases_fit)
}
