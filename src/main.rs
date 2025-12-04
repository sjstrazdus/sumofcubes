use std::time::Instant;

const SIZE :usize = 8;

fn main() {
    let start = Instant::now();

    let grid_size = SIZE*(SIZE+1)/2;
    let mut grid = vec![vec![0; grid_size]; grid_size];
    let mut squares = vec![0; SIZE+1];
    let mut solutions = Vec::<Vec::<Vec::<usize>>>::new();

    for i in 1..SIZE+1 {
        squares[i] = i;
    }

    //print_grid(&grid);
    find_solutions(&mut grid, &mut squares, &mut solutions, 0, start);
    //println!("queue = {:?}",monkey_queues);
    //println!("inspected = {:?}",inspected);
    
    let end = Instant::now();
    println!("Elapsed time: {:?}", end.duration_since(start));

}

fn find_solutions(grid: &mut Vec<Vec<usize>>,
                 squares: &mut Vec<usize>,
                 solutions: &mut Vec<Vec<Vec<usize>>>,
                 start_row: usize,
                 start: Instant) {
    let mut done = true;
    for i in 1..squares.len() {
        if squares[i] > 0 {
            done = false;
        } 
    }
    if done == true {
        solutions.push(grid.clone());
        println!("Solution {}", solutions.len());
        let end = Instant::now();
        println!("Elapsed time: {:?}", end.duration_since(start));
        print_grid(grid);
        return;
    }
    'outer: for j in start_row..grid.len() {
        let mut skip = 0;
        for i in 0..grid.len() {
            if skip > 0 {
                skip -= 1;
                continue;
            }
            if grid[j][i] == 0 {
                'square: for n in (1..squares.len()).rev() {
                    if squares[n] == 0 { continue } ;
                    if i+n > grid.len() { continue };
                    //TODO: check if this truncation is correct
                    if j+n > grid.len() { break 'outer };
                    //if j+n > grid.len() { continue };
                    for x in i..i+n {
                        if grid[j][x] > 0 { continue 'square };
                    }
                    /*
                    for y in j..j+n {
                        for x in i..i+n {
                            if grid[y][x] > 0 { continue 'square };
                            assert_eq!(grid[y][x],0, "(i,j,n) = {i},{j},{n} grid = {:?}", grid);
                        }
                    }
                    */
                    //check the gutter to see if it is impossible to fill with what is remaining
                    /*
                    let gutter = grid.len()-i-n;
                    if gutter <= n/2 && gutter > 0 {
                        let mut remaining_area = 0;
                        for a in 1..=gutter {
                            remaining_area += a*a*squares[a];
                        }
                        if remaining_area < (gutter)*n { continue 'square };
                    }
                    */
                    for y in j..j+n {
                        grid[y][i] = n;
                    /*
                        for x in i..i+n {
                            //assert_eq!(grid[y][x],0, "(i,j,n) = {i},{j},{n} grid = {:?}", grid);
                            grid[y][x] = n;
                        }
                    */
                    }
                    squares[n] -= 1;
                    find_solutions(grid, squares, solutions, start_row, start);
                    squares[n] += 1;
                    for y in j..j+n {
                        grid[y][i] = 0;
                        /*
                        for x in i..i+n {
                            grid[y][x] = 0;
                        }
                        */
                    }
                }
                /*
                if !fit_one {
                    println!("{i}, {j}, {:?}",squares);
                    print_grid(grid);
                }
                */
                break 'outer;
            } else {
                skip = grid[j][i]-1;
            }
        }
    }
}

fn print_grid(grid: &Vec<Vec<usize>>) {
    for line in grid {
        for c in line {
            print!("{c}");
        }
        println!("");
    }
    println!("");
}
    
