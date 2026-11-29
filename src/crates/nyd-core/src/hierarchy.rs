use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectHierarchyNode {
    pub id: Uuid,
    pub raw_parent_id: Option<Uuid>,
    /// Deterministic causal version string for the `parent_project_id` write
    /// (e.g., hex of the winning Automerge OpId/ChangeHash).
    pub parent_write_version: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedProjectHierarchy {
    pub id: Uuid,
    pub raw_parent_id: Option<Uuid>,
    pub effective_parent_id: Option<Uuid>,
    pub has_cycle_conflict: bool,
}

/// Deterministically resolves a potentially cyclic project graph into an acyclic forest.
///
/// Rules:
/// 1. Self-parenting (`id == raw_parent_id`) is immediately suppressed (`has_cycle_conflict = true`).
/// 2. References to missing/deleted projects are suppressed (`effective_parent_id = None`, `has_cycle_conflict = false`).
/// 3. For any cycle `P_1 -> P_2 -> ... -> P_k -> P_1`, the node in the cycle with the
///    highest `(parent_write_version, id)` tuple has its `effective_parent_id` set to `None`
///    and `has_cycle_conflict = true`.
pub fn resolve_project_hierarchy(
    nodes: &[ProjectHierarchyNode],
) -> BTreeMap<Uuid, ResolvedProjectHierarchy> {
    let mut resolved: BTreeMap<Uuid, ResolvedProjectHierarchy> = BTreeMap::new();
    let mut versions: BTreeMap<Uuid, String> = BTreeMap::new();

    for node in nodes {
        versions.insert(node.id, node.parent_write_version.clone());
        let is_self_cycle = node.raw_parent_id == Some(node.id);
        resolved.insert(
            node.id,
            ResolvedProjectHierarchy {
                id: node.id,
                raw_parent_id: node.raw_parent_id,
                effective_parent_id: if is_self_cycle {
                    None
                } else {
                    node.raw_parent_id
                },
                has_cycle_conflict: is_self_cycle,
            },
        );
    }

    // Clear parent pointers that reference non-existent/deleted projects
    let known_ids: BTreeSet<Uuid> = resolved.keys().copied().collect();
    for entry in resolved.values_mut() {
        if let Some(pid) = entry.effective_parent_id {
            if !known_ids.contains(&pid) {
                entry.effective_parent_id = None;
            }
        }
    }

    // Repeatedly find and break cycles in deterministic UUID order
    loop {
        let mut cycle_found: Option<Vec<Uuid>> = None;

        for &start_id in &known_ids {
            let mut visited_order: Vec<Uuid> = Vec::new();
            let mut visited_set: BTreeSet<Uuid> = BTreeSet::new();
            let mut cursor = Some(start_id);

            while let Some(curr) = cursor {
                if visited_set.contains(&curr) {
                    if let Some(pos) = visited_order.iter().position(|&x| x == curr) {
                        cycle_found = Some(visited_order[pos..].to_vec());
                    }
                    break;
                }
                visited_set.insert(curr);
                visited_order.push(curr);
                cursor = resolved.get(&curr).and_then(|r| r.effective_parent_id);
            }

            if cycle_found.is_some() {
                break;
            }
        }

        if let Some(cycle_nodes) = cycle_found {
            // Choose the node in the cycle with the highest (parent_write_version, id)
            let victim_id = cycle_nodes
                .into_iter()
                .max_by(|a, b| {
                    let va = versions.get(a).map(|s| s.as_str()).unwrap_or("");
                    let vb = versions.get(b).map(|s| s.as_str()).unwrap_or("");
                    (va, a).cmp(&(vb, b))
                })
                .expect("cycle_nodes is non-empty");

            if let Some(victim) = resolved.get_mut(&victim_id) {
                victim.effective_parent_id = None;
                victim.has_cycle_conflict = true;
            }
        } else {
            break;
        }
    }

    resolved
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_two_node_cycle_broken_deterministically() {
        let id_a = Uuid::from_u128(1);
        let id_b = Uuid::from_u128(2);

        let nodes_order_1 = vec![
            ProjectHierarchyNode {
                id: id_a,
                raw_parent_id: Some(id_b),
                parent_write_version: "10@actor1".into(),
            },
            ProjectHierarchyNode {
                id: id_b,
                raw_parent_id: Some(id_a),
                parent_write_version: "12@actor2".into(),
            },
        ];

        let mut nodes_order_2 = nodes_order_1.clone();
        nodes_order_2.reverse();

        let res1 = resolve_project_hierarchy(&nodes_order_1);
        let res2 = resolve_project_hierarchy(&nodes_order_2);
        assert_eq!(res1, res2);

        // id_b has the higher write version ("12@actor2" > "10@actor1"), so id_b's parent edge is suppressed
        assert_eq!(res1[&id_a].effective_parent_id, Some(id_b));
        assert!(!res1[&id_a].has_cycle_conflict);
        assert_eq!(res1[&id_b].effective_parent_id, None);
        assert!(res1[&id_b].has_cycle_conflict);
    }
}
