use std::collections::{HashMap, HashSet};

use aoc_procmacros::aoc_profile;
use itertools::Itertools;

// answer is 1352
#[aoc_profile]
pub fn part1(text: &str) -> anyhow::Result<usize> {
    let network = text_to_network(text);
    let eccentricities = network_to_eccentricities(&network);
    // println!("eccentricities {eccentricities:?}");
    let id = eccentricities.iter()
        .reduce(|acc, other| if acc.1 < other.1 { acc } else { other })
        .unwrap().0;

    Ok(*id as usize)
}

fn network_to_eccentricities(network: &HashMap<u16, HashSet<u16>>) -> HashMap<u16, usize> {
    let nodes = network.keys().collect_vec();

    let mut eccentricities: HashMap<u16, usize> = HashMap::new();
    let mut memory: HashMap<(u16,u16), usize> = HashMap::new();

    for (idx, node) in nodes.iter().enumerate() {
        println!("ecc of {idx}/{}", nodes.len());
        let eccentricity = get_eccentricity(node, &nodes, network, &mut memory);
        eccentricities.insert(**node, eccentricity);
    }
    
    eccentricities
}

#[aoc_profile]
fn get_eccentricity(node: &u16, nodes: &Vec<&u16>, network: &HashMap<u16, HashSet<u16>>, memory: &mut HashMap<(u16, u16), usize>) -> usize {
    nodes.iter()
        .filter(|other_node| node != **other_node)
        .map(|other_node| find_shortest_path(node, other_node, network, memory))
        .max()
        .unwrap_or(0)
}


fn find_shortest_path(node: &u16, other_node: &u16, network: &HashMap<u16, HashSet<u16>>, memory: &mut HashMap<(u16, u16), usize>) -> usize {
    let sorted_pair = if node < other_node { (*node, *other_node) } else { (*other_node, *node) };
    *memory.entry(sorted_pair).or_insert(calculate_shortest_path(node, other_node, network))
}

fn calculate_shortest_path(node: &u16, other_node: &u16, network: &HashMap<u16, HashSet<u16>>) -> usize {
    let mut size = 0; 
    let mut current_set: HashSet<u16> = HashSet::new();
    current_set.insert(*node);

    while !current_set.is_empty() {
        size += 1;
        let targets: HashSet<u16> = current_set.iter()
            .map(|node| network.get(node).unwrap().clone())
            .reduce(|mut acc, other| {acc.extend(other); acc} )
            .unwrap();

        if targets.contains(other_node) {
            return size;
        }

        if size > 109 {
            panic!("Larget than 109");
        }

        current_set = targets
    }

    usize::MAX
}

fn text_to_network(text: &str) -> HashMap<u16, HashSet<u16>> {
    let mut network: HashMap<u16, HashSet<u16>> = HashMap::new();

    text.lines()
        .map(|line| line.trim())
        .for_each(|line| extend_network(line, &mut network));

    network
}

fn extend_network(line: &str, network: &mut HashMap<u16, HashSet<u16>>) {
    let nodes = line.split('-')
        .flat_map(|part| part.split(','))
        .map(|part| part.parse::<u16>())
        .flatten()
        .collect_vec();

    let node_1 = nodes[0];

    for node_2 in nodes {
        if node_1 != node_2 {
            network.entry(node_1)
                .and_modify(|hs| { hs.insert(node_2); })
                .or_insert({ 
                    let mut set: HashSet<u16> = HashSet::new();
                    set.insert(node_2);
                    set
                });
            network.entry(node_2)
                .and_modify(|hs| { hs.insert(node_1); })
                .or_insert({ 
                    let mut set: HashSet<u16> = HashSet::new();
                    set.insert(node_1);
                    set
                });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example() -> anyhow::Result<()> {
        const EXAMPLE: &str = "7-8
        6-9,8
        1-4,6
        5-7,6,2
        9-2,4
        3-1
        8-3";

        assert_eq!(part1(EXAMPLE)?, 6);
        Ok(())
    }
}
