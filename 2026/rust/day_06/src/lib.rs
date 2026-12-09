use std::collections::{HashMap, HashSet};

use anyhow::Result;
use itertools::Itertools;
use rxgraph::{Graph, Node, NodeId, native::GraphStore};

pub struct LightGraph {
    graph: Graph<u32>,
}

impl LightGraph {
    pub fn root(&self) -> Result<u32> {
        // Find the node that has the min total dist to other nodes
        let (root_node_id, _) = self
            .graph
            .nodes()
            .filter_map(|node| {
                let mut total = 0;
                let Node { id: node_id, .. } = node.ok()?;

                let visited = self
                    .graph
                    .bfs_with(node_id, None, |cx| {
                        total += cx.depth();
                        false
                    })
                    .ok()?;

                // Require this node to reach every other node
                (visited.len() == self.graph.node_count()).then_some((node_id, total))
            })
            .min_by_key(|(_, total)| *total)
            .expect("no node can reach every other node");

        let root_node = self.graph.node(root_node_id)?;

        Ok(*root_node)
    }

    pub fn coords(&self, existing_coords: &[(u32, (usize, usize))], target_node_payload: u32) -> Result<(usize, usize)> {
        // Find two adjacent corners
        let corners: HashSet<_> = self
            .graph
            .out_degrees()
            .filter_map(|(nid, deg)| (deg == 2).then_some(nid))
            .collect();
        let corner = *corners.iter().next().ok_or_else(|| anyhow::anyhow!("no corner found"))?;
        let adjacent = self
            .graph
            .bfs(corner, None)?
            .into_iter()
            .find(|nid| *nid != corner && corners.contains(nid))
            .ok_or_else(|| anyhow::anyhow!("no adjacent corner found"))?;

        let dist = |from, to| -> Result<i64> {
            if from == to {
                return Ok(0);
            }

            Ok(self
                .graph
                .shortest_path(from, to)?
                .ok_or_else(|| anyhow::anyhow!("no path found"))?
                .len() as i64
                - 1)
        };

        let edge_len = dist(corner, adjacent)?;

        // Calculate coordinates relative to the first corner
        let relative_coords = |nid| -> Result<(i64, i64)> {
            let d1 = dist(corner, nid)?;
            let d2 = dist(adjacent, nid)?;

            let x = (edge_len + d1 - d2) / 2;
            let y = d1 - x;

            Ok((x, y))
        };

        let find_node = |payload: &u32| -> Result<NodeId> {
            Ok(self
                .graph
                .nodes()
                .find(|n| n.as_ref().is_ok_and(|n| n.payload == payload))
                .ok_or_else(|| anyhow::anyhow!("node not found"))??
                .id)
        };

        // Map relative coordinates to known absolute coordinates
        let anchors = existing_coords
            .iter()
            .map(|&(payload, (x, y))| Ok((relative_coords(find_node(&payload)?)?, (x as i64, y as i64))))
            .collect::<Result<Vec<_>>>()?;

        let &(anchor_rel, anchor_abs) = anchors.first().ok_or_else(|| anyhow::anyhow!("no anchors found"))?;

        let target_rel = relative_coords(find_node(&target_node_payload)?)?;

        // Try all orientations
        for swap in [false, true] {
            for sx in [-1, 1] {
                for sy in [-1, 1] {
                    let transform = |(x, y): (i64, i64)| {
                        if swap { (sx * y, sy * x) } else { (sx * x, sy * y) }
                    };

                    let (ax, ay) = transform(anchor_rel);

                    let dx = anchor_abs.0 - ax;
                    let dy = anchor_abs.1 - ay;

                    // Transform relative coordinates into absolute ones
                    let absolute = |relative| {
                        let (x, y) = transform(relative);
                        (x + dx, y + dy)
                    };

                    // All known anchors must match
                    if anchors.iter().all(|&(rel, abs)| absolute(rel) == abs) {
                        let (x, y) = absolute(target_rel);

                        if x >= 0 && y >= 0 {
                            return Ok((x as usize, y as usize));
                        }
                    }
                }
            }
        }

        anyhow::bail!("no valid orientation found")
    }
}

impl From<&str> for LightGraph {
    fn from(input: &str) -> Self {
        let mut nodes = HashSet::new();
        let mut edges = HashSet::new();

        for line in input.lines() {
            let (src, dests) = line.split_once("-").unwrap();
            for dest in dests.split(",") {
                let (src, dest) = (src.parse::<usize>().unwrap(), dest.parse::<usize>().unwrap());
                nodes.insert(src);
                nodes.insert(dest);
                edges.insert((src, dest, ()));
                edges.insert((dest, src, ()));
            }
        }

        let nodes: Vec<usize> = nodes.into_iter().sorted().collect();

        let ids: HashMap<usize, usize> = nodes.iter().enumerate().map(|(id, &label)| (label, id)).collect();

        let graph: Graph<u32> = Graph::from_parts(
            nodes.into_iter().map(|node| u32::try_from(node).unwrap()),
            edges.into_iter().map(|(src, dest, _)| (ids[&src], ids[&dest], ())),
        )
        .unwrap();

        Self { graph }
    }
}
