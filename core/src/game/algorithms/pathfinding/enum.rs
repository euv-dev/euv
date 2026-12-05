/// Neighbor connectivity policy for 2D grid pathfinding.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum GridConnectivity {
    /// Four cardinal neighbors (up, down, left, right).
    FourWay,
    /// Eight cardinal and diagonal neighbors with strict no-corner-cutting.
    #[default]
    EightWay,
}

/// Shortest-path search algorithm selectable on `GridPathfinder`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum GridSearchAlgorithm {
    /// Heuristic A* search with admissible Manhattan or Octile heuristic.
    #[default]
    AStar,
    /// Uninformed Dijkstra shortest-path search.
    Dijkstra,
    /// Jump Point Search pruning symmetric paths on uniform-cost grids.
    JumpPointSearch,
}
