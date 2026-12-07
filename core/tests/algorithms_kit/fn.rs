use super::*;

fn verify_grid_path_valid(
    grid: &GridPathfinder,
    path: &[GridCoord],
    start: GridCoord,
    goal: GridCoord,
    connectivity: GridConnectivity,
) -> f32 {
    assert!(!path.is_empty());
    assert_eq!(path[0], start);
    assert_eq!(path[path.len() - 1], goal);
    let mut total: f32 = 0.0;
    for pair in path.windows(2) {
        let a: GridCoord = pair[0];
        let b: GridCoord = pair[1];
        assert!(grid.is_walkable(b));
        let dx: isize = (b.get_x() as isize) - (a.get_x() as isize);
        let dy: isize = (b.get_y() as isize) - (a.get_y() as isize);
        assert!(dx.abs() <= 1 && dy.abs() <= 1 && (dx != 0 || dy != 0));
        match connectivity {
            GridConnectivity::FourWay => {
                assert_eq!(dx.abs() + dy.abs(), 1);
                total += 1.0;
            }
            GridConnectivity::EightWay => {
                if dx != 0 && dy != 0 {
                    let adj_x: GridCoord =
                        GridCoord::new((a.get_x() as isize + dx) as usize, a.get_y());
                    let adj_y: GridCoord =
                        GridCoord::new(a.get_x(), (a.get_y() as isize + dy) as usize);
                    assert!(grid.is_walkable(adj_x));
                    assert!(grid.is_walkable(adj_y));
                    total += SQRT_2;
                } else {
                    total += 1.0;
                }
            }
        }
    }
    total
}

#[test]
fn pathfinding_astar_dijkstra_jps_optimality_parity_on_mazes() {
    let mut rng: DeterministicRng = DeterministicRng::new(0x5EED_A57A_1234);
    for trial in 0..8 {
        let width: usize = 20;
        let height: usize = 20;
        let mut grid: GridPathfinder = GridPathfinder::new(width, height);
        for y in 0..height {
            for x in 0..width {
                if (x == 0 && y == 0) || (x == width - 1 && y == height - 1) {
                    continue;
                }
                if rng.next_f32() < 0.24 {
                    grid.set_blocked(GridCoord::new(x, y), true);
                }
            }
        }
        grid.set_blocked(GridCoord::new(4, 3), true);
        grid.set_blocked(GridCoord::new(3, 4), true);
        let start: GridCoord = GridCoord::new(0, 0);
        let goal: GridCoord = GridCoord::new(width - 1, height - 1);
        for connectivity in [GridConnectivity::FourWay, GridConnectivity::EightWay] {
            let astar_res: Option<GridPathResult> =
                grid.find_path(start, goal, connectivity, GridSearchAlgorithm::AStar);
            let dijkstra_res: Option<GridPathResult> =
                grid.find_path(start, goal, connectivity, GridSearchAlgorithm::Dijkstra);
            let jps_res: Option<GridPathResult> = grid.find_path(
                start,
                goal,
                connectivity,
                GridSearchAlgorithm::JumpPointSearch,
            );
            assert_eq!(astar_res.is_some(), dijkstra_res.is_some());
            assert_eq!(astar_res.is_some(), jps_res.is_some());
            if let (Some(a), Some(d), Some(j)) = (astar_res, dijkstra_res, jps_res) {
                let a_check: f32 =
                    verify_grid_path_valid(&grid, a.get_path(), start, goal, connectivity);
                let d_check: f32 =
                    verify_grid_path_valid(&grid, d.get_path(), start, goal, connectivity);
                let j_check: f32 =
                    verify_grid_path_valid(&grid, j.get_path(), start, goal, connectivity);
                assert!((a.get_total_cost() - d.get_total_cost()).abs() < 1e-3);
                assert!((j.get_total_cost() - d.get_total_cost()).abs() < 1e-3);
                assert!((a_check - a.get_total_cost()).abs() < 1e-3);
                assert!((d_check - d.get_total_cost()).abs() < 1e-3);
                assert!((j_check - j.get_total_cost()).abs() < 1e-3);
                let _: usize = trial;
            }
        }
    }
    let mut open_grid: GridPathfinder = GridPathfinder::new(32, 32);
    let dijkstra_open: GridPathResult = open_grid
        .find_path_dijkstra(
            GridCoord::new(1, 1),
            GridCoord::new(30, 30),
            GridConnectivity::EightWay,
        )
        .expect("open grid dijkstra");
    let jps_open: GridPathResult = open_grid
        .find_path_jps(
            GridCoord::new(1, 1),
            GridCoord::new(30, 30),
            GridConnectivity::EightWay,
        )
        .expect("open grid jps");
    assert!((dijkstra_open.get_total_cost() - jps_open.get_total_cost()).abs() < 1e-3);
    assert!(jps_open.get_nodes_expanded() < dijkstra_open.get_nodes_expanded());
}

#[test]
fn pathfinding_weighted_grid_and_dijkstra_multi_goal() {
    let mut grid: GridPathfinder = GridPathfinder::new(10, 5);
    for y in 0..5 {
        if y != 4 {
            grid.set_cell_cost(GridCoord::new(5, y), 25.0);
        }
    }
    let start: GridCoord = GridCoord::new(0, 2);
    let goal_far: GridCoord = GridCoord::new(9, 2);
    let goal_near: GridCoord = GridCoord::new(2, 0);
    let weighted_path: GridPathResult = grid
        .find_path_astar(start, goal_far, GridConnectivity::FourWay)
        .expect("weighted detour");
    let dijkstra_weighted: GridPathResult = grid
        .find_path_dijkstra(start, goal_far, GridConnectivity::FourWay)
        .expect("weighted dijkstra");
    assert!((weighted_path.get_total_cost() - dijkstra_weighted.get_total_cost()).abs() < 1e-3);
    assert!(weighted_path.get_total_cost() < 20.0);
    let multi: GridPathResult = grid
        .find_path_dijkstra_multi_goal(start, &[goal_far, goal_near], GridConnectivity::FourWay)
        .expect("multi goal");
    assert_eq!(multi.get_path()[multi.get_path().len() - 1], goal_near);
    assert!((multi.get_total_cost() - 4.0).abs() < 1e-4);
}

#[test]
fn pathfinding_navmesh_funnel_produces_shortest_taut_path() {
    let poly0: NavPolygon2D = NavPolygon2D::new(
        vec![
            Vec2::new(0.0, 0.0),
            Vec2::new(4.0, 0.0),
            Vec2::new(4.0, 4.0),
            Vec2::new(0.0, 4.0),
        ],
        1.0,
    );
    let poly1: NavPolygon2D = NavPolygon2D::new(
        vec![
            Vec2::new(4.0, 0.0),
            Vec2::new(4.0, 4.0),
            Vec2::new(8.0, 4.0),
            Vec2::new(8.0, 0.0),
        ],
        1.0,
    );
    let poly2: NavPolygon2D = NavPolygon2D::new(
        vec![
            Vec2::new(4.0, 4.0),
            Vec2::new(8.0, 4.0),
            Vec2::new(8.0, 8.0),
            Vec2::new(4.0, 8.0),
        ],
        1.0,
    );
    let mut navmesh: NavMesh2D = NavMesh2D::from_polygons(vec![poly0, poly1, poly2]);
    let start: Vec2 = Vec2::new(1.0, 1.0);
    let goal: Vec2 = Vec2::new(5.0, 7.0);
    let path: Vec<Vec2> = navmesh.find_path(start, goal).expect("navmesh path");
    assert_eq!(path[0], start);
    assert_eq!(path[path.len() - 1], goal);
    assert_eq!(path.len(), 3);
    assert!((path[1].get_x() - 4.0).abs() < 1e-4);
    assert!((path[1].get_y() - 4.0).abs() < 1e-4);
    let mut total_len: f32 = 0.0;
    for seg in path.windows(2) {
        let dx: f32 = seg[1].get_x() - seg[0].get_x();
        let dy: f32 = seg[1].get_y() - seg[0].get_y();
        total_len += (dx * dx + dy * dy).sqrt();
    }
    let expected: f32 = (3.0_f32.hypot(3.0)) + (1.0_f32.hypot(3.0));
    assert!((total_len - expected).abs() < 1e-3);
}

#[test]
fn pathfinding_flow_field_1000_agents_zero_stall_reachability() {
    let mut field: FlowFieldGrid = FlowFieldGrid::new(24, 24, 1.0, Vec2::zero());
    for y in 0..20 {
        field.set_blocked(GridCoord::new(8, y), true);
    }
    for y in 4..24 {
        field.set_blocked(GridCoord::new(16, y), true);
    }
    let goal: GridCoord = GridCoord::new(22, 22);
    field.build_for_goals(&[goal]);
    let goal_center: Vec2 = field.cell_center(goal);
    let mut rng: DeterministicRng = DeterministicRng::new(0xF100_9999);
    let mut agents: Vec<Vec2> = Vec::with_capacity(1024);
    while agents.len() < 1024 {
        let gx: usize = rng.next_range_usize(0, 24);
        let gy: usize = rng.next_range_usize(0, 24);
        let coord: GridCoord = GridCoord::new(gx, gy);
        if field.integration_at(coord) < u32::MAX {
            agents.push(field.cell_center(coord));
        }
    }
    let mut reached: usize = 0;
    for start_pos in agents {
        let mut pos: Vec2 = start_pos;
        let mut arrived: bool = false;
        for _ in 0..450 {
            let dx: f32 = pos.get_x() - goal_center.get_x();
            let dy: f32 = pos.get_y() - goal_center.get_y();
            if dx * dx + dy * dy <= 1.25 {
                arrived = true;
                break;
            }
            let dir: Vec2 = field.sample_direction(pos);
            let mag_sq: f32 = dir.get_x() * dir.get_x() + dir.get_y() * dir.get_y();
            assert!(mag_sq > 0.5);
            pos = Vec2::new(
                pos.get_x() + dir.get_x() * 0.25,
                pos.get_y() + dir.get_y() * 0.25,
            );
        }
        assert!(arrived);
        reached += 1;
    }
    assert_eq!(reached, 1024);
}

#[test]
fn pathfinding_orca_head_on_swap_and_ring_collision_free() {
    let mut solver: OrcaCrowdSolver = OrcaCrowdSolver::new(OrcaCrowdConfig::default());
    let radius: f32 = 0.6;
    let speed: f32 = 2.0;
    let goal_a: Vec2 = Vec2::new(6.0, 0.0);
    let goal_b: Vec2 = Vec2::new(-6.0, 0.0);
    let idx_a: usize = solver.add_agent(OrcaAgent2D::new(Vec2::new(-6.0, 0.0), radius, speed));
    let idx_b: usize = solver.add_agent(OrcaAgent2D::new(Vec2::new(6.0, 0.0), radius, speed));
    let mut min_dist: f32 = f32::INFINITY;
    for _ in 0..320 {
        let pa: Vec2 = solver.get_agents()[idx_a].get_position();
        let pb: Vec2 = solver.get_agents()[idx_b].get_position();
        let dist: f32 = (pa.get_x() - pb.get_x()).hypot(pa.get_y() - pb.get_y());
        min_dist = min_dist.min(dist);
        let to_a: Vec2 = Vec2::new(goal_a.get_x() - pa.get_x(), goal_a.get_y() - pa.get_y());
        let to_b: Vec2 = Vec2::new(goal_b.get_x() - pb.get_x(), goal_b.get_y() - pb.get_y());
        let da: f32 = to_a.get_x().hypot(to_a.get_y());
        let db: f32 = to_b.get_x().hypot(to_b.get_y());
        let pref_a: Vec2 = if da > 0.05 {
            Vec2::new(
                to_a.get_x() / da * speed.min(da * 4.0),
                to_a.get_y() / da * speed.min(da * 4.0),
            )
        } else {
            Vec2::zero()
        };
        let pref_b: Vec2 = if db > 0.05 {
            Vec2::new(
                to_b.get_x() / db * speed.min(db * 4.0),
                to_b.get_y() / db * speed.min(db * 4.0),
            )
        } else {
            Vec2::zero()
        };
        solver.set_preferred_velocity(idx_a, pref_a);
        solver.set_preferred_velocity(idx_b, pref_b);
        solver.step(0.05);
    }
    assert!(min_dist >= radius * 2.0 - 0.08);
    let final_a: Vec2 = solver.get_agents()[idx_a].get_position();
    let final_b: Vec2 = solver.get_agents()[idx_b].get_position();
    assert!((final_a.get_x() - goal_a.get_x()).hypot(final_a.get_y() - goal_a.get_y()) < 0.3);
    assert!((final_b.get_x() - goal_b.get_x()).hypot(final_b.get_y() - goal_b.get_y()) < 0.3);
}

#[test]
fn spatial_quadtree_2d_exact_parity_with_brute_force() {
    let bounds: Bounds2D = Bounds2D::new(Vec2::new(-100.0, -100.0), Vec2::new(100.0, 100.0));
    let mut tree: Quadtree2D = Quadtree2D::new(bounds, QuadtreeConfig::new(4, 8));
    let mut rng: DeterministicRng = DeterministicRng::new(0x00A1_78EE);
    let mut truth: HashMap<u64, Vec2> = HashMap::new();
    for id in 0..240_u64 {
        let p: Vec2 = Vec2::new(
            rng.next_range_f32(-95.0, 95.0),
            rng.next_range_f32(-95.0, 95.0),
        );
        assert!(tree.insert(id, p));
        let _: Option<Vec2> = truth.insert(id, p);
    }
    for id in 0..40_u64 {
        assert!(tree.remove(id));
        let _: Option<Vec2> = truth.remove(&id);
    }
    for id in 40..90_u64 {
        let p: Vec2 = Vec2::new(
            rng.next_range_f32(-95.0, 95.0),
            rng.next_range_f32(-95.0, 95.0),
        );
        assert!(tree.update(id, p));
        let _: Option<Vec2> = truth.insert(id, p);
    }
    assert_eq!(tree.len(), truth.len());
    let mut qt_out: Vec<u64> = Vec::new();
    for _ in 0..15 {
        let x0: f32 = rng.next_range_f32(-90.0, 40.0);
        let y0: f32 = rng.next_range_f32(-90.0, 40.0);
        let qrect: Bounds2D = Bounds2D::new(Vec2::new(x0, y0), Vec2::new(x0 + 45.0, y0 + 45.0));
        tree.query_rect(qrect, &mut qt_out);
        qt_out.sort_unstable();
        let mut expected: Vec<u64> = truth
            .iter()
            .filter(|(_, p): &(&u64, &Vec2)| qrect.contains_point(**p))
            .map(|(id, _): (&u64, &Vec2)| *id)
            .collect();
        expected.sort_unstable();
        assert_eq!(qt_out, expected);
    }
    for _ in 0..15 {
        let center: Vec2 = Vec2::new(
            rng.next_range_f32(-80.0, 80.0),
            rng.next_range_f32(-80.0, 80.0),
        );
        let rad: f32 = rng.next_range_f32(5.0, 35.0);
        tree.query_radius(center, rad, &mut qt_out);
        qt_out.sort_unstable();
        let mut expected: Vec<u64> = truth
            .iter()
            .filter(|(_, p): &(&u64, &Vec2)| {
                let dx: f32 = p.get_x() - center.get_x();
                let dy: f32 = p.get_y() - center.get_y();
                dx * dx + dy * dy <= rad * rad
            })
            .map(|(id, _): (&u64, &Vec2)| *id)
            .collect();
        expected.sort_unstable();
        assert_eq!(qt_out, expected);
    }
    let mut knn_out: Vec<(u64, f32)> = Vec::new();
    for k in [1_usize, 5, 12] {
        let center: Vec2 = Vec2::new(
            rng.next_range_f32(-80.0, 80.0),
            rng.next_range_f32(-80.0, 80.0),
        );
        tree.query_k_nearest(center, k, &mut knn_out);
        let mut expected: Vec<(u64, f32)> = truth
            .iter()
            .map(|(id, p): (&u64, &Vec2)| {
                let dx: f32 = p.get_x() - center.get_x();
                let dy: f32 = p.get_y() - center.get_y();
                (*id, (dx * dx + dy * dy).sqrt())
            })
            .collect();
        expected.sort_by(|a: &(u64, f32), b: &(u64, f32)| {
            a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0))
        });
        expected.truncate(k);
        assert_eq!(knn_out.len(), expected.len());
        for (got, exp) in knn_out.iter().zip(expected.iter()) {
            assert_eq!(got.0, exp.0);
            assert!((got.1 - exp.1).abs() < 1e-4);
        }
    }
}

#[test]
fn spatial_octree_3d_exact_parity_with_brute_force() {
    let root: AxisAlignedBox3D = AxisAlignedBox3D::new(Vec3::splat(-50.0), Vec3::splat(50.0));
    let mut octree: Octree3D = Octree3D::new(root, OctreeConfig::new(4, 6));
    let mut rng: DeterministicRng = DeterministicRng::new(0x0C78_3300);
    let mut truth: HashMap<u64, AxisAlignedBox3D> = HashMap::new();
    for id in 0..180_u64 {
        let cx: f32 = rng.next_range_f32(-42.0, 42.0);
        let cy: f32 = rng.next_range_f32(-42.0, 42.0);
        let cz: f32 = rng.next_range_f32(-42.0, 42.0);
        let half: f32 = rng.next_range_f32(0.5, 4.0);
        let b: AxisAlignedBox3D = AxisAlignedBox3D::new(
            Vec3::new(cx - half, cy - half, cz - half),
            Vec3::new(cx + half, cy + half, cz + half),
        );
        assert!(octree.insert(id, b));
        let _: Option<AxisAlignedBox3D> = truth.insert(id, b);
    }
    for id in 0..25_u64 {
        assert!(octree.remove(id));
        let _: Option<AxisAlignedBox3D> = truth.remove(&id);
    }
    for id in 25..50_u64 {
        let p: Vec3 = Vec3::new(
            rng.next_range_f32(-40.0, 40.0),
            rng.next_range_f32(-40.0, 40.0),
            rng.next_range_f32(-40.0, 40.0),
        );
        let b: AxisAlignedBox3D =
            AxisAlignedBox3D::new(p.sub(Vec3::splat(1.5)), p.add(Vec3::splat(1.5)));
        assert!(octree.update(id, b));
        let _: Option<AxisAlignedBox3D> = truth.insert(id, b);
    }
    let mut out: Vec<u64> = Vec::new();
    for _ in 0..12 {
        let qmin: Vec3 = Vec3::new(
            rng.next_range_f32(-45.0, 15.0),
            rng.next_range_f32(-45.0, 15.0),
            rng.next_range_f32(-45.0, 15.0),
        );
        let qbox: AxisAlignedBox3D = AxisAlignedBox3D::new(qmin, qmin.add(Vec3::splat(25.0)));
        octree.query_aabb(qbox, &mut out);
        out.sort_unstable();
        let mut expected: Vec<u64> = truth
            .iter()
            .filter(|(_, b): &(&u64, &AxisAlignedBox3D)| {
                let a0: Vec3 = b.get_min();
                let a1: Vec3 = b.get_max();
                let b0: Vec3 = qbox.get_min();
                let b1: Vec3 = qbox.get_max();
                a0.get_x() <= b1.get_x()
                    && a1.get_x() >= b0.get_x()
                    && a0.get_y() <= b1.get_y()
                    && a1.get_y() >= b0.get_y()
                    && a0.get_z() <= b1.get_z()
                    && a1.get_z() >= b0.get_z()
            })
            .map(|(id, _): (&u64, &AxisAlignedBox3D)| *id)
            .collect();
        expected.sort_unstable();
        assert_eq!(out, expected);
    }
    for _ in 0..12 {
        let center: Vec3 = Vec3::new(
            rng.next_range_f32(-30.0, 30.0),
            rng.next_range_f32(-30.0, 30.0),
            rng.next_range_f32(-30.0, 30.0),
        );
        let rad: f32 = rng.next_range_f32(4.0, 18.0);
        octree.query_sphere(center, rad, &mut out);
        out.sort_unstable();
        let mut expected: Vec<u64> = truth
            .iter()
            .filter(|(_, b): &(&u64, &AxisAlignedBox3D)| {
                let mn: Vec3 = b.get_min();
                let mx: Vec3 = b.get_max();
                let clamped: Vec3 = Vec3::new(
                    center.get_x().clamp(mn.get_x(), mx.get_x()),
                    center.get_y().clamp(mn.get_y(), mx.get_y()),
                    center.get_z().clamp(mn.get_z(), mx.get_z()),
                );
                center.sub(clamped).length_sq() <= rad * rad
            })
            .map(|(id, _): (&u64, &AxisAlignedBox3D)| *id)
            .collect();
        expected.sort_unstable();
        assert_eq!(out, expected);
    }
    for _ in 0..12 {
        let origin: Vec3 = Vec3::new(
            rng.next_range_f32(-45.0, 45.0),
            rng.next_range_f32(-45.0, 45.0),
            rng.next_range_f32(-45.0, 45.0),
        );
        let dir: Vec3 = Vec3::new(
            rng.next_range_f32(-1.0, 1.0),
            rng.next_range_f32(-1.0, 1.0),
            rng.next_range_f32(-1.0, 1.0),
        );
        let ray: Ray3D = Ray3D::new(origin, dir);
        octree.query_ray(ray, 80.0, &mut out);
        out.sort_unstable();
        let mut expected: Vec<u64> = truth
            .iter()
            .filter(|(_, b): &(&u64, &AxisAlignedBox3D)| b.intersects_ray(&ray, 0.0, 80.0))
            .map(|(id, _): (&u64, &AxisAlignedBox3D)| *id)
            .collect();
        expected.sort_unstable();
        assert_eq!(out, expected);
    }
}

#[test]
fn spatial_hash_grid_2d_and_3d_exact_parity_and_reuse() {
    let mut grid2: SpatialHashGrid2D = SpatialHashGrid2D::new(4.0);
    let mut grid3: SpatialHashGrid3D = SpatialHashGrid3D::new(4.0);
    let mut rng: DeterministicRng = DeterministicRng::new(0x8A58_2D3D);
    let mut pts2: Vec<(u64, Vec2)> = Vec::new();
    let mut pts3: Vec<(u64, Vec3)> = Vec::new();
    for id in 0..200_u64 {
        let p2: Vec2 = Vec2::new(
            rng.next_range_f32(-40.0, 40.0),
            rng.next_range_f32(-40.0, 40.0),
        );
        let p3: Vec3 = Vec3::new(
            rng.next_range_f32(-40.0, 40.0),
            rng.next_range_f32(-40.0, 40.0),
            rng.next_range_f32(-40.0, 40.0),
        );
        pts2.push((id, p2));
        pts3.push((id, p3));
        grid2.insert_point(id, p2);
        grid3.insert_point(id, p3);
    }
    for _ in 0..10 {
        let c2: Vec2 = Vec2::new(
            rng.next_range_f32(-30.0, 30.0),
            rng.next_range_f32(-30.0, 30.0),
        );
        let rad: f32 = 9.5;
        let got2: Vec<u64> = grid2.query_radius(c2, rad).to_vec();
        let mut exp2: Vec<u64> = pts2
            .iter()
            .filter(|(_, p): &&(u64, Vec2)| {
                let dx: f32 = p.get_x() - c2.get_x();
                let dy: f32 = p.get_y() - c2.get_y();
                dx * dx + dy * dy <= rad * rad
            })
            .map(|(id, _): &(u64, Vec2)| *id)
            .collect();
        exp2.sort_unstable();
        assert_eq!(got2, exp2);
        let c3: Vec3 = Vec3::new(
            rng.next_range_f32(-30.0, 30.0),
            rng.next_range_f32(-30.0, 30.0),
            rng.next_range_f32(-30.0, 30.0),
        );
        let got3: Vec<u64> = grid3.query_sphere(c3, rad).to_vec();
        let mut exp3: Vec<u64> = pts3
            .iter()
            .filter(|(_, p): &&(u64, Vec3)| p.sub(c3).length_sq() <= rad * rad)
            .map(|(id, _): &(u64, Vec3)| *id)
            .collect();
        exp3.sort_unstable();
        assert_eq!(got3, exp3);
    }
    grid2.clear();
    grid3.clear();
    assert!(grid2.query_radius(Vec2::zero(), 100.0).is_empty());
    assert!(grid3.query_sphere(Vec3::zero(), 100.0).is_empty());
}

#[test]
fn procgen_noise_field_determinism_bounds_and_curl_divergence() {
    let field_a: NoiseField = NoiseField::new(42);
    let field_b: NoiseField = NoiseField::new(42);
    let field_c: NoiseField = NoiseField::new(999);
    let mut diff_count: usize = 0;
    for i in 0..32 {
        let x: f32 = (i as f32) * 0.37 - 4.5;
        let y: f32 = (i as f32) * 0.53 + 1.2;
        let z: f32 = (i as f32) * 0.29 - 2.1;
        let p2: f32 = field_a.perlin_2d(x, y);
        let p3: f32 = field_a.perlin_3d(x, y, z);
        let s2: f32 = field_a.simplex_2d(x, y);
        let s3: f32 = field_a.simplex_3d(x, y, z);
        let fbm2: f32 = field_a.fbm_2d(x, y, 4, 2.0, 0.5);
        let fbm3: f32 = field_a.fbm_3d(x, y, z, 4, 2.0, 0.5);
        let rid2: f32 = field_a.ridged_2d(x, y, 4, 2.0, 0.5);
        let rid3: f32 = field_a.ridged_3d(x, y, z, 4, 2.0, 0.5);
        assert_eq!(p2, field_b.perlin_2d(x, y));
        assert_eq!(p3, field_b.perlin_3d(x, y, z));
        assert_eq!(s2, field_b.simplex_2d(x, y));
        assert_eq!(s3, field_b.simplex_3d(x, y, z));
        assert_eq!(fbm2, field_b.fbm_2d(x, y, 4, 2.0, 0.5));
        assert_eq!(fbm3, field_b.fbm_3d(x, y, z, 4, 2.0, 0.5));
        assert_eq!(rid2, field_b.ridged_2d(x, y, 4, 2.0, 0.5));
        assert_eq!(rid3, field_b.ridged_3d(x, y, z, 4, 2.0, 0.5));
        if (p2 - field_c.perlin_2d(x, y)).abs() > 1e-4 {
            diff_count += 1;
        }
        assert!((-1.0..=1.0).contains(&p2));
        assert!((-1.0..=1.0).contains(&p3));
        assert!((-1.0..=1.0).contains(&s2));
        assert!((-1.0..=1.0).contains(&s3));
        assert!((-1.0..=1.0).contains(&fbm2));
        assert!((-1.0..=1.0).contains(&fbm3));
        assert!((0.0..=1.0).contains(&rid2));
        assert!((0.0..=1.0).contains(&rid3));
        let w_f1: f32 = field_a.worley_2d(x, y, WorleyMetric::Euclidean, WorleyOutput::F1);
        let w_f2: f32 = field_a.worley_2d(x, y, WorleyMetric::Euclidean, WorleyOutput::F2);
        let w_diff: f32 = field_a.worley_2d(x, y, WorleyMetric::Euclidean, WorleyOutput::F2MinusF1);
        assert!(w_f1 >= 0.0 && w_f2 >= w_f1 && (w_diff - (w_f2 - w_f1)).abs() < 1e-5);
        let w3_f1: f32 = field_a.worley_3d(x, y, z, WorleyMetric::Manhattan, WorleyOutput::F1);
        let w3_f2: f32 = field_a.worley_3d(x, y, z, WorleyMetric::Manhattan, WorleyOutput::F2);
        assert!(w3_f1 >= 0.0 && w3_f2 >= w3_f1);
    }
    assert!(diff_count > 10);
    let h: f32 = 1e-2;
    let cx: f32 = 1.35;
    let cy: f32 = -2.41;
    let cz: f32 = 0.77;
    let dvx_dx: f32 = (field_a.curl_2d(cx + h, cy, 1e-3).get_x()
        - field_a.curl_2d(cx - h, cy, 1e-3).get_x())
        / (2.0 * h);
    let dvy_dy: f32 = (field_a.curl_2d(cx, cy + h, 1e-3).get_y()
        - field_a.curl_2d(cx, cy - h, 1e-3).get_y())
        / (2.0 * h);
    assert!((dvx_dx + dvy_dy).abs() < 5e-2);
    let c3_x: f32 = (field_a.curl_3d(cx + h, cy, cz, 1e-3).get_x()
        - field_a.curl_3d(cx - h, cy, cz, 1e-3).get_x())
        / (2.0 * h);
    let c3_y: f32 = (field_a.curl_3d(cx, cy + h, cz, 1e-3).get_y()
        - field_a.curl_3d(cx, cy - h, cz, 1e-3).get_y())
        / (2.0 * h);
    let c3_z: f32 = (field_a.curl_3d(cx, cy, cz + h, 1e-3).get_z()
        - field_a.curl_3d(cx, cy, cz - h, 1e-3).get_z())
        / (2.0 * h);
    assert!((c3_x + c3_y + c3_z).abs() < 8e-2);
}

#[test]
fn procgen_wfc_solver_2d_satisfies_100_percent_adjacency_across_seeds() {
    let mut rules: WfcRuleSet = WfcRuleSet::new(5);
    rules.set_weight(0, 1.5);
    rules.set_weight(1, 2.0);
    rules.set_weight(2, 2.5);
    rules.set_weight(3, 3.0);
    rules.set_weight(4, 1.2);
    for t in 0..5 {
        rules.allow_all_directions(t, t);
    }
    rules.allow_all_directions(0, 1);
    rules.allow_all_directions(1, 2);
    rules.allow_all_directions(2, 3);
    rules.allow_all_directions(3, 4);
    let solver: WfcSolver2D = WfcSolver2D::new(rules.clone());
    for seed in 1..=10_u64 {
        let solved: WfcResult2D = solver.solve(12, 10, seed * 7919).expect("wfc solved");
        assert!(solved.is_valid(&rules));
        let replay: WfcResult2D = solver.solve(12, 10, seed * 7919).expect("wfc replay");
        assert_eq!(solved.get_tiles(), replay.get_tiles());
    }
}

#[test]
fn procgen_poisson_disk_sampler_exact_separation_2d_and_3d() {
    let sampler: PoissonDiskSampler = PoissonDiskSampler::new(30);
    let bounds2: Bounds2D = Bounds2D::new(Vec2::zero(), Vec2::new(40.0, 40.0));
    let min_r2: f32 = 3.0;
    let pts2: Vec<Vec2> = sampler.sample_2d(bounds2, min_r2, 12345);
    assert!(pts2.len() >= 80);
    for i in 0..pts2.len() {
        assert!(bounds2.contains_point(pts2[i]));
        for j in (i + 1)..pts2.len() {
            let d: f32 =
                (pts2[i].get_x() - pts2[j].get_x()).hypot(pts2[i].get_y() - pts2[j].get_y());
            assert!(d >= min_r2 - 1e-4);
        }
    }
    let bounds3: AxisAlignedBox3D =
        AxisAlignedBox3D::new(Vec3::zero(), Vec3::new(16.0, 16.0, 16.0));
    let min_r3: f32 = 3.2;
    let pts3: Vec<Vec3> = sampler.sample_3d(bounds3, min_r3, 54321);
    assert!(pts3.len() >= 40);
    for i in 0..pts3.len() {
        for j in (i + 1)..pts3.len() {
            let d: f32 = pts3[i].sub(pts3[j]).length();
            assert!(d >= min_r3 - 1e-4);
        }
    }
}

#[test]
fn procgen_bsp_dungeon_guarantees_100_percent_room_connectivity() {
    let generator: BspDungeonGenerator = BspDungeonGenerator::new(BspDungeonConfig::default());
    for seed in [7_u64, 42, 1337, 2026, 99999] {
        let map: BspDungeonMap = generator.generate(seed);
        assert!(map.get_rooms().len() >= 4);
        assert!(!map.get_corridors().is_empty());
        assert!(!map.get_doors().is_empty());
        let width: usize = map.get_width();
        let height: usize = map.get_height();
        let mut visited: Vec<bool> = vec![false; width * height];
        let mut queue: VecDeque<GridCoord> = VecDeque::new();
        let start_center: GridCoord = map.get_rooms()[0].center();
        assert!(map.is_walkable(start_center.get_x(), start_center.get_y()));
        visited[start_center.get_y() * width + start_center.get_x()] = true;
        queue.push_back(start_center);
        let dirs: [(isize, isize); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        while let Some(cur) = queue.pop_front() {
            for &(dx, dy) in &dirs {
                let nx: isize = (cur.get_x() as isize) + dx;
                let ny: isize = (cur.get_y() as isize) + dy;
                let in_x: bool = nx >= 0 && nx < width as isize;
                let in_y: bool = ny >= 0 && ny < height as isize;
                if !in_x || !in_y {
                    continue;
                }
                let ux: usize = nx as usize;
                let uy: usize = ny as usize;
                let flat: usize = uy * width + ux;
                if !visited[flat] && map.is_walkable(ux, uy) {
                    visited[flat] = true;
                    queue.push_back(GridCoord::new(ux, uy));
                }
            }
        }
        for room in map.get_rooms() {
            let center: GridCoord = room.center();
            assert!(visited[center.get_y() * width + center.get_x()]);
        }
    }
}

#[test]
fn ai_behavior_tree_blackboard_decorators_and_composites() {
    let mut bb: Blackboard = Blackboard::default();
    bb.set_bool("armed", true);
    bb.set_int("ammo", 3);
    bb.set_float("hp", 82.5);
    bb.set_vec2("waypoint", Vec2::new(3.0, 4.0));
    bb.set_vec3("target", Vec3::new(1.0, 2.0, 3.0));
    bb.set_text("role", "scout");
    assert_eq!(bb.get_bool("armed"), Some(true));
    assert_eq!(bb.get_int("ammo"), Some(3));
    assert_eq!(bb.get_float("hp"), Some(82.5));
    assert_eq!(bb.get_vec2("waypoint"), Some(Vec2::new(3.0, 4.0)));
    assert_eq!(bb.get_vec3("target"), Some(Vec3::new(1.0, 2.0, 3.0)));
    assert_eq!(bb.get_text("role"), Some("scout"));
    let mut tree: BehaviorTree = BehaviorTree::default();
    let act_fire: usize = tree.add_node(BtNodeKind::Action(1));
    let cool_fire: usize = tree.add_node(BtNodeKind::Decorator {
        kind: BtDecoratorKind::Cooldown(0.5),
        child: act_fire,
    });
    let guard_fire: usize = tree.add_node(BtNodeKind::Decorator {
        kind: BtDecoratorKind::Guard {
            key: String::from("armed"),
            expected: true,
        },
        child: cool_fire,
    });
    let cond_fail: usize = tree.add_node(BtNodeKind::Condition(99));
    let inv_ok: usize = tree.add_node(BtNodeKind::Decorator {
        kind: BtDecoratorKind::Inverter,
        child: cond_fail,
    });
    let act_rep: usize = tree.add_node(BtNodeKind::Action(2));
    let rep_step: usize = tree.add_node(BtNodeKind::Decorator {
        kind: BtDecoratorKind::Repeater(2),
        child: act_rep,
    });
    let seq: usize = tree.add_node(BtNodeKind::Sequence(vec![inv_ok, guard_fire, rep_step]));
    tree.set_root(seq);
    let mut fired_count: usize = 0;
    let mut rep_ticks: usize = 0;
    let s1: BtStatus = tree.tick(
        0.1,
        &mut bb,
        |cid: u32, _: &mut Blackboard| cid != 99,
        |aid: u32, _: f32, _: &mut Blackboard| {
            if aid == 1 {
                fired_count += 1;
                BtStatus::Success
            } else {
                rep_ticks += 1;
                BtStatus::Success
            }
        },
    );
    assert_eq!(s1, BtStatus::Running);
    assert_eq!(fired_count, 1);
    assert_eq!(rep_ticks, 1);
    let s2: BtStatus = tree.tick(
        0.1,
        &mut bb,
        |cid: u32, _: &mut Blackboard| cid != 99,
        |aid: u32, _: f32, _: &mut Blackboard| {
            if aid == 1 {
                fired_count += 1;
            } else {
                rep_ticks += 1;
            }
            BtStatus::Success
        },
    );
    assert_eq!(s2, BtStatus::Success);
    assert_eq!(fired_count, 1);
    assert_eq!(rep_ticks, 2);
    let s3: BtStatus = tree.tick(
        0.1,
        &mut bb,
        |cid: u32, _: &mut Blackboard| cid != 99,
        |aid: u32, _: f32, _: &mut Blackboard| {
            if aid == 1 {
                fired_count += 1;
            }
            BtStatus::Success
        },
    );
    assert_eq!(s3, BtStatus::Failure);
    assert_eq!(fired_count, 1);
    let s4: BtStatus = tree.tick(
        0.6,
        &mut bb,
        |cid: u32, _: &mut Blackboard| cid != 99,
        |aid: u32, _: f32, _: &mut Blackboard| {
            if aid == 1 {
                fired_count += 1;
            }
            BtStatus::Success
        },
    );
    assert_eq!(s4, BtStatus::Running);
    assert_eq!(fired_count, 2);
    bb.set_bool("armed", false);
    tree.reset();
    let s5: BtStatus = tree.tick(
        0.1,
        &mut bb,
        |cid: u32, _: &mut Blackboard| cid != 99,
        |_: u32, _: f32, _: &mut Blackboard| BtStatus::Success,
    );
    assert_eq!(s5, BtStatus::Failure);
}

#[test]
fn ai_hierarchical_fsm_lca_lifecycle_guards_and_parent_fallback() {
    let mut fsm: HierarchicalFsm = HierarchicalFsm::default();
    fsm.add_state(1, None, Some(2));
    fsm.add_state(2, Some(1), None);
    fsm.add_state(3, Some(1), Some(4));
    fsm.add_state(4, Some(3), None);
    fsm.add_state(5, Some(3), None);
    fsm.add_transition(HfsmTransition::new(2, 3, Some(10), None, 0));
    fsm.add_transition(HfsmTransition::new(4, 5, Some(11), Some(1), 0));
    fsm.add_transition(HfsmTransition::new(3, 2, Some(12), None, 0));
    let mut log: Vec<HfsmLifecycleEvent> = Vec::new();
    fsm.start(1, |ev: HfsmLifecycleEvent| log.push(ev));
    assert_eq!(fsm.current_state(), Some(2));
    assert_eq!(
        log,
        vec![HfsmLifecycleEvent::Enter(1), HfsmLifecycleEvent::Enter(2)]
    );
    log.clear();
    assert!(fsm.trigger_event(10, |_: u32| true, |ev: HfsmLifecycleEvent| log.push(ev),));
    assert_eq!(fsm.current_state(), Some(4));
    assert!(fsm.is_in_state(1) && fsm.is_in_state(3) && fsm.is_in_state(4));
    assert_eq!(
        log,
        vec![
            HfsmLifecycleEvent::Exit(2),
            HfsmLifecycleEvent::Enter(3),
            HfsmLifecycleEvent::Enter(4),
        ]
    );
    assert!(!fsm.trigger_event(11, |_: u32| false, |_: HfsmLifecycleEvent| {}));
    assert_eq!(fsm.current_state(), Some(4));
    assert!(fsm.trigger_event(11, |_: u32| true, |_: HfsmLifecycleEvent| {}));
    assert_eq!(fsm.current_state(), Some(5));
    log.clear();
    assert!(fsm.trigger_event(12, |_: u32| true, |ev: HfsmLifecycleEvent| log.push(ev),));
    assert_eq!(fsm.current_state(), Some(2));
    assert_eq!(
        log,
        vec![
            HfsmLifecycleEvent::Exit(5),
            HfsmLifecycleEvent::Exit(3),
            HfsmLifecycleEvent::Enter(2),
        ]
    );
}

#[test]
fn ai_utility_brain_curves_and_hysteresis_anti_oscillation() {
    let mut brain: UtilityAiBrain = UtilityAiBrain::new(0.15, 0.4);
    brain.add_action(UtilityActionDef::new(
        1,
        1.0,
        vec![UtilityConsideration::new(
            1,
            0.0,
            100.0,
            UtilityCurveKind::Logistic {
                steepness: 8.0,
                midpoint: 0.5,
            },
            1.0,
        )],
    ));
    brain.add_action(UtilityActionDef::new(
        2,
        1.0,
        vec![UtilityConsideration::new(
            2,
            0.0,
            100.0,
            UtilityCurveKind::Quadratic {
                exponent: 2.0,
                invert: false,
            },
            1.0,
        )],
    ));
    brain.add_action(UtilityActionDef::new(
        3,
        1.0,
        vec![
            UtilityConsideration::new(
                1,
                0.0,
                100.0,
                UtilityCurveKind::Linear {
                    slope: 1.0,
                    intercept: 0.0,
                },
                1.0,
            ),
            UtilityConsideration::new(
                2,
                0.0,
                100.0,
                UtilityCurveKind::Exponential { base_power: 2.0 },
                1.0,
            ),
        ],
    ));
    let first: Option<u32> = brain.evaluate(0.1, |id: u32| if id == 1 { 85.0 } else { 15.0 });
    assert_eq!(first, Some(1));
    let jitter_hold: Option<u32> = brain.evaluate(0.1, |id: u32| if id == 1 { 65.0 } else { 95.0 });
    assert_eq!(jitter_hold, Some(1));
    let switch_after_dwell: Option<u32> =
        brain.evaluate(0.5, |id: u32| if id == 1 { 5.0 } else { 98.0 });
    assert_eq!(switch_after_dwell, Some(2));
}

#[test]
fn ai_boids_flock_solver_steering_separation_and_obstacle_avoidance() {
    let seek_f: Vec3 = BoidsFlockSolver::steer_seek(
        Vec3::zero(),
        Vec3::zero(),
        Vec3::new(10.0, 0.0, 0.0),
        5.0,
        10.0,
    );
    assert!(seek_f.get_x() > 0.0);
    let flee_f: Vec3 = BoidsFlockSolver::steer_flee(
        Vec3::zero(),
        Vec3::zero(),
        Vec3::new(10.0, 0.0, 0.0),
        5.0,
        10.0,
    );
    assert!(flee_f.get_x() < 0.0);
    let arrive_slow: Vec3 = BoidsFlockSolver::steer_arrive(
        Vec3::new(9.5, 0.0, 0.0),
        Vec3::new(5.0, 0.0, 0.0),
        Vec3::new(10.0, 0.0, 0.0),
        4.0,
        5.0,
        10.0,
    );
    assert!(arrive_slow.get_x() < 0.0);
    let pursue_f: Vec3 = BoidsFlockSolver::steer_pursue(
        Vec3::zero(),
        Vec3::zero(),
        Vec3::new(5.0, 0.0, 0.0),
        Vec3::new(0.0, 5.0, 0.0),
        5.0,
        10.0,
    );
    assert!(pursue_f.get_y() > 0.0);
    let evade_f: Vec3 = BoidsFlockSolver::steer_evade(
        Vec3::zero(),
        Vec3::zero(),
        Vec3::new(5.0, 0.0, 0.0),
        Vec3::new(0.0, 5.0, 0.0),
        5.0,
        10.0,
    );
    assert!(evade_f.get_x() < 0.0);
    let mut cfg: BoidsConfig = BoidsConfig::default();
    cfg.set_separation_weight(4.5);
    cfg.set_cohesion_weight(0.2);
    cfg.set_wander_weight(0.1);
    let mut flock_a: BoidsFlockSolver = BoidsFlockSolver::new(cfg, 777);
    let mut flock_b: BoidsFlockSolver = BoidsFlockSolver::new(cfg, 777);
    let obs: BoidsObstacle3D = BoidsObstacle3D::new(Vec3::new(8.0, 0.0, 0.0), 2.5);
    flock_a.add_obstacle(obs);
    flock_b.add_obstacle(obs);
    for i in 0..24 {
        let angle: f32 = (i as f32) * (TAU / 24.0);
        let agent: BoidsAgent3D = BoidsAgent3D::new(
            Vec3::new(angle.cos() * 0.4, angle.sin() * 0.4, 0.0),
            Vec3::new(2.0, 0.0, 0.0),
            6.0,
            14.0,
        );
        let _: usize = flock_a.add_agent(agent);
        let _: usize = flock_b.add_agent(agent);
    }
    let init_avg_dist: f32 = {
        let mut sum: f32 = 0.0;
        let mut pairs: usize = 0;
        let list: &[BoidsAgent3D] = flock_a.get_agents();
        for i in 0..list.len() {
            for j in (i + 1)..list.len() {
                sum += list[i].get_position().sub(list[j].get_position()).length();
                pairs += 1;
            }
        }
        sum / (pairs as f32)
    };
    for _ in 0..60 {
        flock_a.step(0.05);
        flock_b.step(0.05);
    }
    assert_eq!(flock_a.get_agents(), flock_b.get_agents());
    let final_avg_dist: f32 = {
        let mut sum: f32 = 0.0;
        let mut pairs: usize = 0;
        let list: &[BoidsAgent3D] = flock_a.get_agents();
        for i in 0..list.len() {
            for j in (i + 1)..list.len() {
                sum += list[i].get_position().sub(list[j].get_position()).length();
                pairs += 1;
            }
        }
        sum / (pairs as f32)
    };
    assert!(final_avg_dist > init_avg_dist * 2.5);
}

#[test]
fn kinematics_ik_two_bone_fabrik_and_ccd_reach_and_cone_constraints() {
    let root: Vec3 = Vec3::new(0.0, 1.0, 0.0);
    let upper_len: f32 = 2.0;
    let lower_len: f32 = 1.8;
    let target: Vec3 = Vec3::new(2.1, 1.4, 1.1);
    let pole: Vec3 = Vec3::new(0.0, 4.0, 2.0);
    let two_bone: IkTwoBoneResult =
        IkSolver3D::solve_two_bone(root, upper_len, lower_len, target, pole);
    assert!(two_bone.get_reached());
    assert!(two_bone.get_error() < 1e-3);
    assert!((two_bone.get_joint_mid().sub(root).length() - upper_len).abs() < 1e-4);
    assert!(
        (two_bone
            .get_effector()
            .sub(two_bone.get_joint_mid())
            .length()
            - lower_len)
            .abs()
            < 1e-4
    );
    assert!(two_bone.get_joint_mid().get_y() > root.get_y());
    let mut fabrik_pts: Vec<Vec3> = vec![
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 2.2, 0.0),
        Vec3::new(0.0, 3.2, 0.0),
        Vec3::new(0.0, 4.0, 0.0),
    ];
    let lengths: [f32; 4] = [1.0, 1.2, 1.0, 0.8];
    let fabrik_target: Vec3 = Vec3::new(1.8, 1.6, 1.4);
    let fab_res: IkChainResult =
        IkSolver3D::solve_fabrik(&mut fabrik_pts, &lengths, fabrik_target, 1e-4, 64);
    assert!(fab_res.get_reached());
    assert!(fab_res.get_error() < 1e-3);
    assert!(fabrik_pts[0].length() < 1e-5);
    for i in 0..4 {
        let seg_len: f32 = fabrik_pts[i + 1].sub(fabrik_pts[i]).length();
        assert!((seg_len - lengths[i]).abs() < 1e-3);
    }
    let mut ccd_free: Vec<Vec3> = vec![
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 2.0, 0.0),
        Vec3::new(0.0, 3.0, 0.0),
    ];
    let ccd_target: Vec3 = Vec3::new(1.5, 1.4, 0.9);
    let ccd_res: IkChainResult = IkSolver3D::solve_ccd(&mut ccd_free, &[], ccd_target, 1e-4, 128);
    assert!(ccd_res.get_reached());
    assert!(ccd_res.get_error() < 1e-3);
    let mut ccd_limited: Vec<Vec3> = vec![
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 2.0, 0.0),
        Vec3::new(0.0, 3.0, 0.0),
    ];
    let max_cone: f32 = 0.45;
    let constraints: [IkBoneConstraint; 3] = [
        IkBoneConstraint::new(max_cone, Vec3::new(0.0, 1.0, 0.0)),
        IkBoneConstraint::new(max_cone, Vec3::new(0.0, 1.0, 0.0)),
        IkBoneConstraint::new(max_cone, Vec3::new(0.0, 1.0, 0.0)),
    ];
    let _: IkChainResult = IkSolver3D::solve_ccd(
        &mut ccd_limited,
        &constraints,
        Vec3::new(3.0, -2.0, 0.0),
        1e-4,
        64,
    );
    let b0: Vec3 = ccd_limited[1].sub(ccd_limited[0]).normalize();
    let b1: Vec3 = ccd_limited[2].sub(ccd_limited[1]).normalize();
    let b2: Vec3 = ccd_limited[3].sub(ccd_limited[2]).normalize();
    assert!(b0.dot(Vec3::new(0.0, 1.0, 0.0)).clamp(-1.0, 1.0).acos() <= max_cone + 1e-3);
    assert!(b1.dot(b0).clamp(-1.0, 1.0).acos() <= max_cone + 1e-3);
    assert!(b2.dot(b1).clamp(-1.0, 1.0).acos() <= max_cone + 1e-3);
}

#[test]
fn kinematics_gjk_epa_exact_penetration_and_separation_parity() {
    let mut solver: GjkEpaSolver3D = GjkEpaSolver3D::new();
    let sphere_a: ConvexShape3D = ConvexShape3D::Sphere {
        center: Vec3::new(0.0, 0.0, 0.0),
        radius: 1.0,
    };
    let sphere_b: ConvexShape3D = ConvexShape3D::Sphere {
        center: Vec3::new(1.4, 0.0, 0.0),
        radius: 1.0,
    };
    let sphere_far: ConvexShape3D = ConvexShape3D::Sphere {
        center: Vec3::new(2.5, 0.0, 0.0),
        radius: 1.0,
    };
    assert!(!solver.intersects(&sphere_a, &sphere_far));
    assert!(solver.solve_penetration(&sphere_a, &sphere_far).is_none());
    let sp_contact: GjkEpaContact3D = solver
        .solve_penetration(&sphere_a, &sphere_b)
        .expect("sphere overlap");
    assert!((sp_contact.get_depth() - 0.6).abs() < 2e-2);
    assert!((sp_contact.get_normal().length() - 1.0).abs() < 1e-4);
    let sp_sep: ConvexShape3D =
        sphere_a.translated(sp_contact.get_normal().scale(sp_contact.get_depth() + 1e-2));
    assert!(!solver.intersects(&sp_sep, &sphere_b));
    let box_a: ConvexShape3D = ConvexShape3D::Box {
        center: Vec3::new(0.0, 0.0, 0.0),
        half_extents: Vec3::new(1.0, 1.0, 1.0),
        rotation: Quat::from_axis_angle(Vec3::new(0.0, 1.0, 0.0), 0.35),
    };
    let box_b: ConvexShape3D = ConvexShape3D::Box {
        center: Vec3::new(1.5, 0.2, 0.1),
        half_extents: Vec3::new(1.0, 1.0, 1.0),
        rotation: Quat::from_axis_angle(Vec3::new(1.0, 0.0, 0.0), 0.25),
    };
    let capsule_a: ConvexShape3D = ConvexShape3D::Capsule {
        center: Vec3::new(0.0, 0.0, 0.0),
        half_height: 1.0,
        radius: 0.5,
        rotation: Quat::from_axis_angle(Vec3::new(0.0, 0.0, 1.0), 0.4),
    };
    let cylinder_b: ConvexShape3D = ConvexShape3D::Cylinder {
        center: Vec3::new(0.7, 0.1, 0.0),
        half_height: 0.8,
        radius: 0.6,
        rotation: Quat::identity(),
    };
    let hull_verts: Vec<Vec3> = vec![
        Vec3::new(-1.0, -1.0, -1.0),
        Vec3::new(1.0, -1.0, -1.0),
        Vec3::new(0.0, -1.0, 1.2),
        Vec3::new(0.0, 1.3, 0.0),
    ];
    let hull_a: ConvexShape3D = ConvexShape3D::ConvexHull {
        vertices: hull_verts.clone(),
        position: Vec3::zero(),
        rotation: Quat::identity(),
    };
    let hull_b: ConvexShape3D = ConvexShape3D::ConvexHull {
        vertices: hull_verts,
        position: Vec3::new(0.7, 0.2, 0.1),
        rotation: Quat::from_axis_angle(Vec3::new(0.0, 1.0, 0.0), 0.7),
    };
    let pairs: [(ConvexShape3D, ConvexShape3D); 3] =
        [(box_a, box_b), (capsule_a, cylinder_b), (hull_a, hull_b)];
    for (shape_a, shape_b) in pairs {
        let contact: GjkEpaContact3D = solver
            .solve_penetration(&shape_a, &shape_b)
            .expect("convex overlap");
        assert!(contact.get_depth() > 0.0);
        assert!((contact.get_normal().length() - 1.0).abs() < 1e-4);
        let separated_a: ConvexShape3D =
            shape_a.translated(contact.get_normal().scale(contact.get_depth() + 2e-2));
        assert!(!solver.intersects(&separated_a, &shape_b));
    }
}

#[test]
fn kinematics_verlet_cloth_and_rope_stability_pin_invariance_and_colliders() {
    let mut cloth: VerletClothSolver = VerletClothSolver::new(6, 6, 0.4, Vec3::new(0.0, 3.0, 0.0));
    let pin_left_init: Vec3 = cloth.get_particles()[0].get_position();
    let pin_right_init: Vec3 = cloth.get_particles()[5].get_position();
    cloth.pin_particle(0, 0);
    cloth.pin_particle(5, 0);
    cloth.set_wind(Vec3::new(1.5, 0.0, 0.4));
    let sphere: VerletSphereCollider = VerletSphereCollider::new(Vec3::new(1.0, 1.8, 0.6), 0.75);
    let floor: VerletPlaneCollider = VerletPlaneCollider::new(Vec3::new(0.0, 1.0, 0.0), 0.0);
    cloth.add_sphere_collider(sphere);
    cloth.add_plane_collider(floor);
    for _ in 0..120 {
        cloth.step(1.0 / 60.0);
    }
    assert_eq!(cloth.get_particles()[0].get_position(), pin_left_init);
    assert_eq!(cloth.get_particles()[5].get_position(), pin_right_init);
    for p in cloth.get_particles() {
        let pos: Vec3 = p.get_position();
        assert!(pos.get_x().is_finite() && pos.get_y().is_finite() && pos.get_z().is_finite());
        assert!(pos.length() < 50.0);
        if p.get_inv_mass() > 0.0 {
            assert!(pos.get_y() >= -1e-4);
            assert!(pos.sub(sphere.get_center()).length() >= sphere.get_radius() - 1e-3);
        }
    }
    let mut rope: VerletRopeSolver =
        VerletRopeSolver::new(10, 0.35, Vec3::new(0.0, 4.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
    let rope_anchor: Vec3 = rope.get_particles()[0].get_position();
    rope.pin_particle(0);
    rope.add_plane_collider(floor);
    for _ in 0..120 {
        rope.step(1.0 / 60.0);
    }
    assert_eq!(rope.get_particles()[0].get_position(), rope_anchor);
    let tail: Vec3 = rope.get_particles()[9].get_position();
    assert!(tail.get_y() < rope_anchor.get_y());
    assert!(tail.get_y() >= -1e-4);
    assert!(tail.sub(rope_anchor).length() <= 3.6);
}

#[test]
fn kinematics_camera_rig_3d_spring_arm_orbit_fps_spline_and_trauma_shake() {
    let mut rig: CameraRig3D = CameraRig3D::new(CameraRigConfig::default(), 2026);
    let subject: Vec3 = Vec3::new(10.0, 0.0, -5.0);
    for _ in 0..180 {
        let _: CameraRigState = rig.update(1.0 / 60.0, subject, &[]);
    }
    let open_state: CameraRigState = rig.get_state();
    let pivot: Vec3 = subject.add(rig.get_config().get_pivot_offset());
    assert!(open_state.get_target().sub(pivot).length() < 0.05);
    let expected_open_dist: f32 = rig.get_config().get_arm_length();
    assert!((open_state.get_position().sub(pivot).length() - expected_open_dist).abs() < 0.15);
    let wall: AxisAlignedBox3D =
        AxisAlignedBox3D::new(Vec3::new(8.0, 0.0, -3.2), Vec3::new(12.0, 4.0, -2.5));
    for _ in 0..60 {
        let _: CameraRigState = rig.update(1.0 / 60.0, subject, &[wall]);
    }
    assert!(rig.get_current_arm_length() < expected_open_dist - 2.0);
    rig.add_trauma(0.9);
    let shaken: CameraRigState = rig.update(1.0 / 60.0, subject, &[]);
    assert!(
        shaken.get_roll().abs() > 1e-4
            || shaken
                .get_position()
                .sub(rig.get_smooth_position())
                .length()
                > 1e-4
    );
    for _ in 0..90 {
        let _: CameraRigState = rig.update(1.0 / 60.0, subject, &[]);
    }
    assert!(rig.get_trauma() <= 1e-5);
    assert!(rig.get_state().get_roll().abs() <= 1e-5);
    let mut cfg: CameraRigConfig = rig.get_config();
    cfg.set_mode(CameraRigMode::SplineRail);
    rig.set_config(cfg);
    rig.set_spline_points(vec![
        CameraSplinePoint::new(Vec3::new(0.0, 2.0, 10.0), Vec3::zero(), 55.0),
        CameraSplinePoint::new(Vec3::new(5.0, 4.0, 5.0), Vec3::zero(), 60.0),
        CameraSplinePoint::new(Vec3::new(10.0, 3.0, 0.0), Vec3::zero(), 65.0),
        CameraSplinePoint::new(Vec3::new(15.0, 2.0, -5.0), Vec3::zero(), 70.0),
    ]);
    let s0: CameraSplinePoint = rig.sample_spline(0.0).expect("spline start");
    let s1: CameraSplinePoint = rig.sample_spline(1.0).expect("spline end");
    let smid: CameraSplinePoint = rig.sample_spline(0.5).expect("spline mid");
    assert!(s0.get_position().sub(Vec3::new(0.0, 2.0, 10.0)).length() < 1e-4);
    assert!(s1.get_position().sub(Vec3::new(15.0, 2.0, -5.0)).length() < 1e-4);
    assert!(smid.get_fov_deg() > 55.0 && smid.get_fov_deg() < 70.0);
    let cam3d: Camera3D = rig.get_state().to_camera3d(0.1, 200.0);
    assert_eq!(cam3d.get_position(), rig.get_state().get_position());
    let mut fps_cfg: CameraRigConfig = rig.get_config();
    fps_cfg.set_mode(CameraRigMode::FirstPerson);
    rig.set_config(fps_cfg);
    rig.apply_look_delta(0.5, 10.0);
    assert!(rig.get_desired_pitch() <= fps_cfg.get_max_pitch());
    let _: CameraRigState = rig.update(1.0 / 60.0, subject, &[]);
}

#[test]
fn acm_radix_sort_counting_flush_orca_grid_navmesh_hash_fluid_mesh_physics_and_primitives() {
    fn id_u64(v: &u64) -> u64 {
        *v
    }
    let mut empty_v: Vec<u64> = Vec::new();
    let mut scratch_v: Vec<u64> = Vec::new();
    radix_sort_by_u64_key(&mut empty_v, &mut scratch_v, id_u64);
    let mut small_v: Vec<u64> = vec![9, 3, 7, 1, 5];
    radix_sort_by_u64_key(&mut small_v, &mut scratch_v, id_u64);
    assert_eq!(small_v, vec![1, 3, 5, 7, 9]);
    let mut sorted_v: Vec<u64> = (0_u64..80_u64).collect();
    radix_sort_by_u64_key(&mut sorted_v, &mut scratch_v, id_u64);
    assert_eq!(sorted_v[79], 79);
    let mut odd_pass_v: Vec<u64> = (0_u64..128_u64)
        .map(|i: u64| ((127 - i) << 8) | 0x2A)
        .collect();
    radix_sort_by_u64_key(&mut odd_pass_v, &mut scratch_v, id_u64);
    for w in odd_pass_v.windows(2) {
        assert!(w[0] <= w[1]);
    }
    let mut multi_byte_v: Vec<u64> = (0_u64..200_u64)
        .map(|i: u64| {
            (i.wrapping_mul(2_654_435_761) << 16) ^ (i.wrapping_mul(11_400_714_819_323_198_485))
        })
        .collect();
    let mut expected_v: Vec<u64> = multi_byte_v.clone();
    expected_v.sort_unstable();
    radix_sort_by_u64_key(&mut multi_byte_v, &mut scratch_v, id_u64);
    assert_eq!(multi_byte_v, expected_v);

    reset_reactive_runtime();
    let root_sig: Signal<i32> = Signal::new(1);
    let m1: Memo<i32> = Memo::new(move || root_sig.get() + 1);
    let m2: Memo<i32> = Memo::new(move || m1.get() + 1);
    let m3: Memo<i32> = Memo::new(move || m2.get() + 1);
    let depths_fired: Rc<RefCell<Vec<u32>>> = Rc::new(RefCell::new(Vec::new()));
    let mut effects_keep: Vec<Effect> = Vec::new();
    for idx in 0..32_u32 {
        let log_ref: Rc<RefCell<Vec<u32>>> = Rc::clone(&depths_fired);
        let tier: u32 = 3 - (idx % 4);
        let eff: Effect = Effect::new(move || {
            let _: i32 = match tier {
                0 => root_sig.get(),
                1 => m1.get(),
                2 => m2.get(),
                _ => m3.get(),
            };
            log_ref.borrow_mut().push(tier);
        });
        effects_keep.push(eff);
    }
    depths_fired.borrow_mut().clear();
    root_sig.set(2);
    let fired_tiers: Vec<u32> = depths_fired.borrow().clone();
    assert_eq!(fired_tiers.len(), 32);
    for w in fired_tiers.windows(2) {
        assert!(w[0] <= w[1]);
    }
    drop(effects_keep);

    let mut orca: OrcaCrowdSolver = OrcaCrowdSolver::new(OrcaCrowdConfig::new(8.0, 2.0, 4));
    for i in 0..36_usize {
        let angle: f32 = (i as f32) * (TAU / 36.0);
        let px: f32 = angle.cos() * 6.0;
        let py: f32 = angle.sin() * 6.0;
        let mut ag: OrcaAgent2D = OrcaAgent2D::new(Vec2::new(px, py), 0.35, 2.0);
        ag.set_preferred_velocity(Vec2::new(-px * 0.25, -py * 0.25));
        let _: usize = orca.add_agent(ag);
    }
    for _ in 0..6 {
        orca.step(0.05);
    }
    for ag in orca.get_agents().iter() {
        assert!(ag.get_position().get_x().is_finite() && ag.get_position().get_y().is_finite());
    }

    let mut grid_polys: Vec<NavPolygon2D> = Vec::new();
    for gy in 0..5_usize {
        for gx in 0..5_usize {
            let x0: f32 = (gx as f32) * 2.0;
            let y0: f32 = (gy as f32) * 2.0;
            grid_polys.push(NavPolygon2D::new(
                vec![
                    Vec2::new(x0, y0),
                    Vec2::new(x0 + 2.0, y0),
                    Vec2::new(x0 + 2.0, y0 + 2.0),
                    Vec2::new(x0, y0 + 2.0),
                ],
                1.0,
            ));
        }
    }
    let mut nav: NavMesh2D = NavMesh2D::from_polygons(grid_polys);
    let nav_path: Vec<Vec2> = nav
        .find_path(Vec2::new(0.5, 0.5), Vec2::new(9.5, 9.5))
        .expect("connected 5x5 navmesh path");
    assert!(nav_path.len() >= 2);

    let mut phys: PhysicsWorld3D = PhysicsWorld3D::default();
    let _: usize = phys.add_body(RigidBody3D::static_box(
        Vec3::new(0.0, -1.0, 0.0),
        Vec3::new(100.0, 1.0, 100.0),
    ));
    for i in 0..24_usize {
        let fx: f32 = ((i % 6) as f32) * 0.9;
        let fz: f32 = ((i / 6) as f32) * 0.9;
        let _: usize = phys.add_body(RigidBody3D::dynamic_box(
            Vec3::new(fx, 0.45, fz),
            Vec3::new(0.5, 0.5, 0.5),
            1.0,
        ));
    }
    let hits: usize = phys.step(1.0 / 60.0);
    assert!(hits > 0);

    let mut particles: Vec<Vec3> = Vec::with_capacity(600);
    for i in 0..600_usize {
        let fx: f32 = (i as f32) * 0.04;
        let fy: f32 = ((i % 4) as f32) * 0.005;
        particles.push(Vec3::new(fx, fy, 0.0));
    }
    let mut mesher_cfg: LiquidMesherConfig = LiquidMesherConfig::default();
    mesher_cfg.set_anisotropic(true);
    mesher_cfg.set_anisotropy_strength(0.6);
    let mut mesher: LiquidSurfaceMesher = LiquidSurfaceMesher::from_config(mesher_cfg);
    let mesh_out: Mesh3D =
        mesher.extract_mesh_from_positions(&particles, "aniso", PbrMaterial::default());
    assert!(!mesh_out.get_vertices().is_empty());

    let white_c: Color = Color::rgb(255, 255, 255);
    let black_c: Color = Color::rgb(0, 0, 0);
    let dark_c: Color = Color::rgb(8, 8, 8);
    assert!((white_c.wcag_contrast_ratio(black_c) - 21.0).abs() < 0.05);
    assert!(dark_c.relative_luminance() < 0.01);
    let r_box: Rect = Rect::new(10.0, 10.0, 20.0, 20.0);
    assert!(r_box.intersects_segment(Point::new(0.0, 20.0), Point::new(40.0, 20.0), 0.0));
    assert!(r_box.intersects_segment(Point::new(20.0, 0.0), Point::new(20.0, 40.0), 0.0));
    assert!(r_box.intersects_segment(Point::new(0.0, 0.0), Point::new(35.0, 35.0), 0.0));
    assert!(!r_box.intersects_segment(Point::new(0.0, 0.0), Point::new(5.0, 30.0), 0.0));
    assert!(!r_box.intersects_segment(Point::new(0.0, 5.0), Point::new(40.0, 5.0), 0.0));
    assert!(r_box.intersects_segment(Point::new(15.0, 15.0), Point::new(15.0, 15.0), 0.0));

    let src_rgba: Vec<u8> = vec![
        200, 100, 50, 255, 10, 20, 30, 0, 0, 128, 255, 200, 255, 255, 255, 255,
    ];
    let same_px: Vec<u8> = resize_rgba_lanczos3(&src_rgba, 2, 2, 2, 2);
    assert_eq!(same_px, src_rgba);
    let up_px: Vec<u8> = resize_rgba_lanczos3(&src_rgba, 2, 2, 4, 3);
    assert_eq!(up_px.len(), 4 * 3 * 4);
    let down_px: Vec<u8> = resize_rgba_lanczos3(&up_px, 4, 3, 2, 2);
    assert_eq!(down_px.len(), 2 * 2 * 4);
    let empty_px: Vec<u8> = resize_rgba_lanczos3(&[], 2, 2, 2, 2);
    assert_eq!(empty_px.len(), 16);
}
