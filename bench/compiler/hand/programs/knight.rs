#[derive(Deserialize, Clone)]
pub struct Cell {
    r: i64,
    c: i64,
}

#[derive(Deserialize, Clone)]
pub struct In {
    rows: Vec<String>,
    start: Cell,
    goal: Cell,
}

const JUMPS: [(i64, i64); 8] = [(1, 2), (2, 1), (-1, 2), (-2, 1), (1, -2), (2, -1), (-1, -2), (-2, -1)];

pub fn solve(x: &In) -> i64 {
    let (start, goal) = (&x.start, &x.goal);
    if start.r == goal.r && start.c == goal.c {
        return 0;
    }
    let h = x.rows.len() as i64;
    let w = x.rows[0].len() as i64;
    let mut seen = vec![vec![false; w as usize]; h as usize];
    seen[start.r as usize][start.c as usize] = true;
    let mut queue = vec![(start.r, start.c, 0, false)];
    let mut head = 0;
    while head < queue.len() {
        let (r, c, moves, wait) = queue[head];
        head += 1;
        if wait {
            queue.push((r, c, moves + 1, false));
            continue;
        }
        for (dr, dc) in JUMPS {
            let (y, z) = (r + dr, c + dc);
            if y < 0 || y >= h || z < 0 || z >= w || seen[y as usize][z as usize] {
                continue;
            }
            let cell = x.rows[y as usize].as_bytes()[z as usize];
            if cell == b'#' {
                continue;
            }
            if y == goal.r && z == goal.c {
                return moves + 1;
            }
            seen[y as usize][z as usize] = true;
            queue.push((y, z, moves + 1, cell == b'~'));
        }
    }
    -1
}
