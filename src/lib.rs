//! attos-explorer: bounded DFS over a finite state space.
//!
//! Exploration visits neighbours depth-first with an explicit visited
//! set and hard depth/count limits. The result is a coverage report:
//! how many states were visited, whether the budget was exhausted, and
//! which states remain unvisited.

/// A finite state space: successors of each state, bounded.
pub struct StateSpace {
    states: u32,
    edges: Vec<(u32, u32)>,
}

impl StateSpace {
    pub fn new(states: u32) -> Self {
        Self { states, edges: Vec::new() }
    }

    /// Add a directed edge `from -> to`. Both ids must be < states.
    pub fn add_edge(&mut self, from: u32, to: u32) -> Result<(), EdgeError> {
        if from >= self.states || to >= self.states {
            return Err(EdgeError::BadId);
        }
        if self.edges.iter().any(|&(f, t)| f == from && t == to) {
            return Err(EdgeError::Duplicate);
        }
        self.edges.push((from, to));
        Ok(())
    }

    /// Successors of `state`, in insertion order (deterministic).
    pub fn successors(&self, state: u32) -> Vec<u32> {
        self.edges
            .iter()
            .filter(|(f, _)| *f == state)
            .map(|&(_, t)| t)
            .collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeError {
    BadId,
    Duplicate,
}

/// Budget for one exploration.
#[derive(Debug, Clone, Copy)]
pub struct Budget {
    /// Maximum recursion depth from the start state.
    pub max_depth: u32,
    /// Maximum states visited (including the start).
    pub max_visited: u32,
}

#[derive(Debug, Clone)]
pub struct CoverageReport {
    /// States visited, in discovery order.
    pub visited: Vec<u32>,
    /// True when a limit stopped exploration before the frontier emptied.
    pub truncated: bool,
    /// States reachable in the graph that were not visited.
    pub unvisited_reachable: Vec<u32>,
}

/// Explore from `start` under `budget`. Iterative DFS: a state is pushed
/// with its depth; a state already visited (or already on the stack) is
/// skipped, so revisits never double-count. The visit budget is checked
/// before recording a visit, and the depth budget before descending.
pub fn explore(space: &StateSpace, start: u32, budget: Budget) -> CoverageReport {
    let mut visited: Vec<u32> = Vec::new();
    let mut seen = vec![false; space.states as usize];
    if start >= space.states {
        return CoverageReport {
            visited,
            truncated: false,
            unvisited_reachable: Vec::new(),
        };
    }
    // Stack of (state, depth).
    let mut stack = vec![(start, 0u32)];
    let mut truncated = false;
    while let Some((state, depth)) = stack.pop() {
        if seen[state as usize] {
            continue;
        }
        if visited.len() as u32 >= budget.max_visited {
            truncated = true;
            break;
        }
        seen[state as usize] = true;
        visited.push(state);
        if depth >= budget.max_depth {
            // Cannot descend further; truncated only if successors exist.
            if !space.successors(state).is_empty() {
                truncated = true;
            }
            continue;
        }
        for next in space.successors(state).into_iter().rev() {
            if !seen[next as usize] {
                stack.push((next, depth + 1));
            }
        }
    }
    // Reachable set = every state with a path from start (ignoring budgets).
    let mut reach = vec![false; space.states as usize];
    let mut queue = vec![start];
    reach[start as usize] = true;
    while let Some(s) = queue.pop() {
        for next in space.successors(s) {
            if !reach[next as usize] {
                reach[next as usize] = true;
                queue.push(next);
            }
        }
    }
    let unvisited_reachable = (0..space.states)
        .filter(|&s| reach[s as usize] && !seen[s as usize])
        .collect();
    CoverageReport { visited, truncated, unvisited_reachable }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn chain(n: u32) -> StateSpace {
        let mut s = StateSpace::new(n);
        for i in 0..n.saturating_sub(1) {
            s.add_edge(i, i + 1).unwrap();
        }
        s
    }

    #[test]
    fn full_exploration_visits_all_reachable() {
        let s = chain(5);
        let r = explore(&s, 0, Budget { max_depth: 10, max_visited: 100 });
        assert_eq!(r.visited, vec![0, 1, 2, 3, 4]);
        assert!(!r.truncated);
        assert!(r.unvisited_reachable.is_empty());
    }

    #[test]
    fn depth_budget_truncates() {
        let s = chain(5);
        let r = explore(&s, 0, Budget { max_depth: 2, max_visited: 100 });
        assert_eq!(r.visited, vec![0, 1, 2]);
        assert!(r.truncated);
        assert_eq!(r.unvisited_reachable, vec![3, 4]);
    }

    #[test]
    fn visit_budget_truncates() {
        let s = chain(5);
        let r = explore(&s, 0, Budget { max_depth: 10, max_visited: 3 });
        assert_eq!(r.visited.len(), 3);
        assert!(r.truncated);
    }

    #[test]
    fn revisits_are_skipped() {
        let mut s = StateSpace::new(3);
        s.add_edge(0, 1).unwrap();
        s.add_edge(1, 0).unwrap();
        s.add_edge(0, 2).unwrap();
        let r = explore(&s, 0, Budget { max_depth: 10, max_visited: 100 });
        assert_eq!(r.visited, vec![0, 1, 2]);
    }

    #[test]
    fn edge_validation_and_bad_start() {
        let mut s = StateSpace::new(2);
        s.add_edge(0, 1).unwrap();
        assert_eq!(s.add_edge(0, 1), Err(EdgeError::Duplicate));
        assert_eq!(s.add_edge(2, 0), Err(EdgeError::BadId));
        let r = explore(&s, 9, Budget { max_depth: 1, max_visited: 1 });
        assert!(r.visited.is_empty());
    }
}
