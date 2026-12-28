# Exploration (attos-explorer)

Bounded depth-first search over a finite state space, for model checks
of actor topologies and schedulers.

## State space

`StateSpace` holds `states` nodes and directed edges `(from -> to)`.
Edges are validated at insertion (`BadId` out of range, `Duplicate`
same pair) and `successors` returns them in insertion order, so
exploration is deterministic given the same insertion history.

## Budget

`Budget { max_depth, max_visited }`:

- `max_depth` — a state at this depth is not descended into;
- `max_visited` — a hard cap on recorded visits, checked before
  recording.

`truncated` is true only when a limit actually stopped exploration:
the visit budget fired with a non-empty frontier, or a depth-limited
state still had successors. A search that emptied its frontier exactly
at the budget boundary is **not** truncated.

## Coverage

`CoverageReport` carries:

- `visited` — states in discovery order;
- `truncated` — whether a budget bound the search;
- `unvisited_reachable` — states reachable from the start (budgets
  ignored) but not visited. This is the gap a wider budget would fill.

Revisits never double-count: the visited set is checked before a
state is recorded, so cycles terminate.

## Conventions

- No floats, no randomness: the same graph and budget always produce
  the same report.
- Model checks are not implementation proofs: this bounds *model*
  exploration, not the implementation's own state space.