use std::collections::{BTreeSet, HashMap, HashSet};

use aoc26::read_input;
use regex::Regex;

#[derive(Debug, Eq, PartialEq, Hash)]
enum Desc {
    Loc(i32, i32),
    Relative(i32, i32, String),
    Between(String, String),
}

fn parse(input: &str) -> Vec<(String, Desc)> {
    let re_isat = Regex::new(r"(\w+) is at (\d+),(\d+)").unwrap();
    let re_relative = Regex::new(r"(\w+) is ([+-]\d+),([+-]\d+) from (\w+)").unwrap();
    let re_between = Regex::new(r"(\w+) is between (\w+) and (\w+)").unwrap();

    let mut res = Vec::new();
    for cap in re_isat.captures_iter(input) {
        res.push((
            cap[1].to_string(),
            Desc::Loc(cap[2].parse().unwrap(), cap[3].parse().unwrap()),
        ));
    }
    for cap in re_relative.captures_iter(input) {
        res.push((
            cap[1].to_string(),
            Desc::Relative(
                cap[2].parse().unwrap(),
                cap[3].parse().unwrap(),
                cap[4].to_string(),
            ),
        ));
    }
    for cap in re_between.captures_iter(input) {
        res.push((
            cap[1].to_string(),
            Desc::Between(cap[2].to_string(), cap[3].to_string()),
        ));
    }

    res
}

fn ops_to_adjacency<'a>(ops: &'a HashMap<String, Desc>) -> HashMap<&'a str, HashSet<&'a str>> {
    let mut res = HashMap::new();

    for (key, desc) in ops.iter() {
        match desc {
            Desc::Loc(_, _) => res.insert(key.as_str(), HashSet::new()),
            Desc::Relative(_, _, other) => {
                res.insert(key.as_str(), HashSet::from([other.as_str()]))
            }
            Desc::Between(a, b) => {
                res.insert(key.as_str(), HashSet::from([a.as_str(), b.as_str()]))
            }
        };
    }

    res
}

fn topological_sort<'a>(adj: &HashMap<&'a str, HashSet<&str>>) -> Vec<&'a str> {
    let mut scratch = adj.clone();
    let mut sorted: Vec<&str> = Vec::new();
    let mut no_inc: BTreeSet<&str> = scratch
        .iter()
        .filter_map(|(k, v)| if v.is_empty() { Some(*k) } else { None })
        .collect();

    while let Some(vertex) = no_inc.pop_first() {
        sorted.push(vertex);
        scratch.remove(vertex);

        for (k, v) in scratch.iter_mut() {
            if v.remove(vertex) && v.is_empty() {
                no_inc.insert(*k);
            }
        }
    }

    if !scratch.is_empty() {
        println!("Unsorted vertices will be dropped: {:?}", scratch);
        // There are unknowns and cycles in the input on purpose.
        // panic!("Cycle detected! {:?}", scratch);
    }

    sorted
}

fn part1(input: &str) -> (i32, i32) {
    let ops: HashMap<String, Desc> = parse(input).drain(..).collect();
    let adjacency = ops_to_adjacency(&ops);
    let sorted = topological_sort(&adjacency);

    let mut locations: HashMap<&str, (i32, i32)> = HashMap::new();

    for id in sorted {
        let loc = match ops.get(id).unwrap() {
            Desc::Loc(a, b) => (*a, *b),
            Desc::Relative(a, b, rel) => {
                let src = locations.get(rel.as_str()).unwrap();
                (src.0 + a, src.1 + b)
            }
            Desc::Between(a, b) => {
                let pt1 = locations.get(a.as_str()).unwrap();
                let pt2 = locations.get(b.as_str()).unwrap();
                let xdist = pt2.0 - pt1.0;
                let ydist = pt2.1 - pt1.1;
                (pt1.0 + xdist / 2, pt1.1 + ydist / 2)
            }
        };

        if id == "SHOVEL" {
            return loc;
        } else {
            locations.insert(id, loc);
        }
    }

    (0, 0)
}

fn find_unknowns(cons: &Vec<(String, Desc)>) -> HashMap<&str, usize> {
    // Find all unknown variables from constraints,
    // put them in a consistent (sorted) order,
    // and map them to indices.
    let mut vars: BTreeSet<&str> = BTreeSet::new();

    for (id, con) in cons {
        vars.insert(id.as_str());
        match con {
            Desc::Relative(_, _, rel) => {
                vars.insert(rel.as_str());
            }
            Desc::Between(a, b) => {
                vars.insert(a.as_str());
                vars.insert(b.as_str());
            }
            _ => continue,
        }
    }

    vars.iter()
        .enumerate()
        .map(|(i, label)| (*label, i))
        .collect()
}

fn to_matrix_form(
    cons: &[(String, Desc)],
    labels: &HashMap<&str, usize>,
    coord_x: bool,
) -> Vec<Vec<f32>> {
    // Turn a list of constraints into a system of linear equations
    // in matrix form for a single coordinate (x or y).
    // We know the dimensions we need, so fill it up from the start:
    let n_cols = labels.len() + 1;
    let mut res = vec![vec![0f32; n_cols]; cons.len()];

    for (i, (id, con)) in cons.iter().enumerate() {
        let j = labels.get(id.as_str()).unwrap();
        match con {
            // An exact location: 1a + 0b + 0c... = coord
            Desc::Loc(x, y) => {
                res[i][*j] = 1.0;
                res[i][n_cols - 1] = if coord_x { *x as f32 } else { *y as f32 };
            }
            // For a relative desc, we know the difference: 1a - 1b = diff
            Desc::Relative(dx, dy, to) => {
                res[i][*j] = 1.0;
                let rel_idx = labels.get(to.as_str()).unwrap();
                res[i][*rel_idx] = -1.0;
                res[i][n_cols - 1] = if coord_x { *dx as f32 } else { *dy as f32 };
            }
            // For between, we shuffle around and end up with: 2a - b - c = 0
            Desc::Between(a, b) => {
                res[i][*j] = 2.0;
                let a_idx = labels.get(a.as_str()).unwrap();
                let b_idx = labels.get(b.as_str()).unwrap();
                res[i][*a_idx] = -1.0;
                res[i][*b_idx] = -1.0;
            }
            _ => continue,
        }
    }

    res
}

fn is_approx(a: f32, b: f32) -> bool {
    let eps = 0.000001;
    (a > b - eps) && (a < b + eps)
}

fn gauss_jordan_elimination(matrix: &mut [Vec<f32>]) {
    // Since we're working on a non-square matrix, we do some
    // extra bookkeeping
    let n_rows = matrix.len();
    let n_vars = matrix[0].len() - 1;
    let mut pivot_row: usize = 0;

    for col in 0..n_vars {
        // Find a "pivot" in this column by looking for the largest absolute value.
        // That's supposed to give greater numerical stability.
        let (biggest_abs_idx, biggest_val) = (pivot_row..n_rows)
            .map(|i| (i, matrix[i][col]))
            .max_by(|a, b| a.1.abs().partial_cmp(&b.1.abs()).unwrap())
            .unwrap();

        // Free column, nothing to do.
        if is_approx(biggest_val, 0f32) {
            continue;
        }

        // Swap the pivot row in position
        matrix.swap(biggest_abs_idx, pivot_row);

        // Normalise our pivot row so the pivot column is 1
        matrix[pivot_row].iter_mut().for_each(|v| {
            *v /= biggest_val;
        });

        // Eliminate our pivot row from every other row:
        // Take a quick copy of the pivot row so the borrow checker stays happy while
        // editing every other row:
        let pivot_clone = matrix[pivot_row].clone();
        for row in 0..n_rows {
            if row == pivot_row {
                continue;
            }

            let factor = matrix[row][col];
            if !is_approx(factor, 0f32) {
                for (curr, piv) in matrix[row].iter_mut().zip(pivot_clone.iter()) {
                    *curr -= factor * piv;
                }
            }
        }

        // Update our pivot pointer:
        pivot_row += 1;
        if pivot_row == n_rows {
            break;
        }
    }
}

fn read_var_from_rref(rref: &[Vec<f32>], col: usize) -> f32 {
    // Given a matrix in reduced row echelon form,
    // read the value for variable <col>.

    // In RREF, look for the row where the col is "1":
    let row = rref.iter().find(|r| r[col] == 1f32).unwrap();
    *row.last().unwrap()
}

fn print_matrix(matrix: &[Vec<f32>]) {
    for row in matrix {
        println!("{row:?}");
    }
}

fn part2(input: &str) -> (i32, i32) {
    let constraints = parse(input);

    // After 2 failed graph-based attempts, we're going algebra!
    // First, sort the constraints so columns are in a consistent order
    let labels = find_unknowns(&constraints);
    let mut x_matrix = to_matrix_form(&constraints, &labels, true);
    let mut y_matrix = to_matrix_form(&constraints, &labels, false);

    let needle = labels.get("X").unwrap();
    gauss_jordan_elimination(&mut x_matrix);
    let x = read_var_from_rref(&x_matrix, *needle);
    gauss_jordan_elimination(&mut y_matrix);
    let y = read_var_from_rref(&y_matrix, *needle);

    (x as i32, y as i32)
}

fn main() {
    let input = read_input(7);
    println!("part 1: {:?}", part1(&input));
    println!("part 2: {:?}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../examples/day07.txt");

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), (10185, 13797));
    }
}
