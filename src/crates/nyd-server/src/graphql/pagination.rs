use async_graphql::SimpleObject;

use super::types::{GqlProject, GqlTask};
use crate::GqlWorkspace;

#[derive(SimpleObject, Clone)]
pub struct GqlPageInfo {
    pub has_next_page: bool,
    pub has_previous_page: bool,
    pub start_cursor: Option<String>,
    pub end_cursor: Option<String>,
}

#[derive(SimpleObject, Clone)]
pub struct GqlWorkspaceEdge {
    pub cursor: String,
    pub node: GqlWorkspace,
}

#[derive(SimpleObject, Clone)]
pub struct GqlWorkspaceConnection {
    pub edges: Vec<GqlWorkspaceEdge>,
    pub nodes: Vec<GqlWorkspace>,
    pub page_info: GqlPageInfo,
    pub total_count: usize,
}

#[derive(SimpleObject, Clone)]
pub struct GqlProjectEdge {
    pub cursor: String,
    pub node: GqlProject,
}

#[derive(SimpleObject, Clone)]
pub struct GqlProjectConnection {
    pub edges: Vec<GqlProjectEdge>,
    pub nodes: Vec<GqlProject>,
    pub page_info: GqlPageInfo,
    pub total_count: usize,
}

#[derive(SimpleObject, Clone)]
pub struct GqlTaskEdge {
    pub cursor: String,
    pub node: GqlTask,
}

#[derive(SimpleObject, Clone)]
pub struct GqlTaskConnection {
    pub edges: Vec<GqlTaskEdge>,
    pub nodes: Vec<GqlTask>,
    pub page_info: GqlPageInfo,
    pub total_count: usize,
}

const DEFAULT_PAGE_SIZE: usize = 50;

pub fn compute_page_bounds<T, F: Fn(&T) -> &str>(
    all: &[T],
    first: Option<usize>,
    after: Option<String>,
    offset: Option<usize>,
    id_fn: F,
) -> (usize, usize) {
    let total = all.len();
    let start = if let Some(after_cursor) = after {
        all.iter()
            .position(|item| id_fn(item) == after_cursor)
            .map(|idx| idx + 1)
            .unwrap_or(total)
    } else {
        offset.unwrap_or(0).min(total)
    };
    let limit = first.unwrap_or(DEFAULT_PAGE_SIZE);
    let end = start.saturating_add(limit).min(total);
    (start, end)
}

pub fn paginate_workspaces(
    all: Vec<GqlWorkspace>,
    first: Option<usize>,
    after: Option<String>,
    offset: Option<usize>,
) -> GqlWorkspaceConnection {
    let total_count = all.len();
    let (start, end) = compute_page_bounds(&all, first, after, offset, |w| w.id.as_str());
    let nodes: Vec<GqlWorkspace> = all[start..end].to_vec();
    let edges: Vec<GqlWorkspaceEdge> = nodes
        .iter()
        .cloned()
        .map(|node| GqlWorkspaceEdge {
            cursor: node.id.clone(),
            node,
        })
        .collect();
    let page_info = GqlPageInfo {
        has_previous_page: start > 0,
        has_next_page: end < total_count,
        start_cursor: edges.first().map(|e| e.cursor.clone()),
        end_cursor: edges.last().map(|e| e.cursor.clone()),
    };
    GqlWorkspaceConnection {
        edges,
        nodes,
        page_info,
        total_count,
    }
}

pub fn paginate_projects(
    all: Vec<GqlProject>,
    first: Option<usize>,
    after: Option<String>,
    offset: Option<usize>,
) -> GqlProjectConnection {
    let total_count = all.len();
    let (start, end) = compute_page_bounds(&all, first, after, offset, |p| p.inner.id.as_str());
    let nodes: Vec<GqlProject> = all[start..end].to_vec();
    let edges: Vec<GqlProjectEdge> = nodes
        .iter()
        .cloned()
        .map(|node| GqlProjectEdge {
            cursor: node.inner.id.clone(),
            node,
        })
        .collect();
    let page_info = GqlPageInfo {
        has_previous_page: start > 0,
        has_next_page: end < total_count,
        start_cursor: edges.first().map(|e| e.cursor.clone()),
        end_cursor: edges.last().map(|e| e.cursor.clone()),
    };
    GqlProjectConnection {
        edges,
        nodes,
        page_info,
        total_count,
    }
}

pub fn paginate_tasks(
    all: Vec<GqlTask>,
    first: Option<usize>,
    after: Option<String>,
    offset: Option<usize>,
) -> GqlTaskConnection {
    let total_count = all.len();
    let (start, end) = compute_page_bounds(&all, first, after, offset, |t| t.inner.id.as_str());
    let nodes: Vec<GqlTask> = all[start..end].to_vec();
    let edges: Vec<GqlTaskEdge> = nodes
        .iter()
        .cloned()
        .map(|node| GqlTaskEdge {
            cursor: node.inner.id.clone(),
            node,
        })
        .collect();
    let page_info = GqlPageInfo {
        has_previous_page: start > 0,
        has_next_page: end < total_count,
        start_cursor: edges.first().map(|e| e.cursor.clone()),
        end_cursor: edges.last().map(|e| e.cursor.clone()),
    };
    GqlTaskConnection {
        edges,
        nodes,
        page_info,
        total_count,
    }
}

