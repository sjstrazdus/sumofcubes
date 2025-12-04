use std::time::Instant;
use std::sync::{Arc,Mutex};
use std::thread;
use fltk::{
    app,
    draw::{draw_line, draw_point, draw_rect_fill, set_draw_color, set_line_style, LineStyle},
    enums::{Color, Event, FrameType, self},
    frame::Frame,
    prelude::*,
    surface::ImageSurface,
    window::Window,
};

const SIZE :usize = 8;
const MAX_THREADS :usize = 16;

const WIDTH: i32 = 1000;
const HEIGHT: i32 = 1000;

fn main() {
    let start = Instant::now();

    let counter = Arc::new(Mutex::new(0));
    let grid_size = SIZE*(SIZE+1)/2;
    let mut grid = vec![vec![0; grid_size]; grid_size];
    let mut squares = vec![0; SIZE+1];
    let solutions = Arc::new(Mutex::new(Vec::<Vec::<Vec::<usize>>>::new()));

    for i in 1..SIZE+1 {
        squares[i] = i;
    }

    find_solutions(&mut grid, &mut squares, &solutions, 0, start, counter, true);
    
    let end = Instant::now();
    println!("Elapsed time: {:?}", end.duration_since(start));

}

fn find_solutions(grid: &mut Vec<Vec<usize>>,
                 squares: &mut Vec<usize>,
                 solutions: &Arc<Mutex<Vec<Vec<Vec<usize>>>>>,
                 start_row: usize,
                 start: Instant,
                 counter: Arc<Mutex<usize>>,
                 parallelize: bool) {
    let mut handles = vec![];
    let mut done = true;
    for i in 1..squares.len() {
        if squares[i] > 0 {
            done = false;
        } 
    }
    if done == true {
        let mut sols = solutions.lock().unwrap();
        sols.push(grid.clone());
        println!("Solution {}", sols.len());
        drop(sols);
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
                    if j+n > grid.len() { break 'outer };
                    for x in i..i+n {
                        if grid[j][x] > 0 { continue 'square };
                    }
                    for y in j..j+n {
                        grid[y][i] = n;
                    }
                    squares[n] -= 1;
                    let mut num = counter.lock().unwrap();
                    if *num <= MAX_THREADS && parallelize {
                        *num += 1;
                        drop(num);
                        let new_solutions = Arc::clone(&solutions);
                        let mut new_grid = grid.clone();
                        let mut new_squares = squares.clone();
                        let new_counter = Arc::clone(&counter);
                        let handle = thread::spawn(move || {
                            find_solutions(&mut new_grid,
                                           &mut new_squares,
                                           &new_solutions,
                                           start_row,
                                           start,
                                           new_counter,
                                           true);
                        });
                        handles.push(handle);
                    } else {
                        drop(num);
                        find_solutions(grid, squares, solutions, start_row, start,Arc::clone(&counter), false);
                    }
                    squares[n] += 1;
                    for y in j..j+n {
                        grid[y][i] = 0;
                    }
                }
                break 'outer;
            } else {
                skip = grid[j][i]-1;
            }
        }
    }
    for handle in handles {
        handle.join().unwrap();
        let mut num = counter.lock().unwrap();
            *num -= 1;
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
/*    
fn draw_grid(grid: &Vec<Vec<usize>>) {
    let line_colors = vec!(enums::Color::Red, enums::Color::Blue, enums::Color::Yellow, enums::Color::Green);

    let app = app::App::default();

    let mut wind = Window::default()
        .with_size(WIDTH, HEIGHT)
        .with_label("orbits");

    wind.set_color(Color::Black);

    wind.end();
    wind.show();

    app::add_idle3(move |_| {
        set_draw_color(enums::Color::White);
        draw_line(HEIGHT/2, 0, HEIGHT/2, WIDTH);
        draw_line(HEIGHT/2-180, WIDTH/2-5, HEIGHT/2-180, WIDTH/2+5);
        draw_line(HEIGHT/2+180, WIDTH/2-5, HEIGHT/2+180, WIDTH/2+5);
        draw_line(HEIGHT/2-20, WIDTH/2-5, HEIGHT/2-20, WIDTH/2+5);
        draw_line(HEIGHT/2+20, WIDTH/2-5, HEIGHT/2+20, WIDTH/2+5);
        draw_line(0, WIDTH/2, HEIGHT, WIDTH/2);
        draw_line(HEIGHT/2-5, WIDTH/2-180, HEIGHT/2+5, WIDTH/2-180);
        draw_line(HEIGHT/2-5, WIDTH/2+180, HEIGHT/2+5, WIDTH/2+180);
        draw_line(HEIGHT/2-5, WIDTH/2-20, HEIGHT/2+5, WIDTH/2-20);
        draw_line(HEIGHT/2-5, WIDTH/2+20, HEIGHT/2+5, WIDTH/2+20);

        let mut color = 0;
        for line in grid {
            set_draw_color(line_colors[color % line_colors.len()]);
            color += 1;
            //draw_line(prevpoints[i].0, prevpoints[i].1, points[i].0, points[i].1);
            //wind.redraw();
        }
        //app::sleep(0.008);
    });
    app.run().unwrap();
}
*/
