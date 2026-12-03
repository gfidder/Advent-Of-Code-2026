use std::{
    fs::File,
    io::{self, BufRead},
    path::Path,
};

fn main() {
    let mut a = App::new("day3-1/input_file.txt".into());
    a.parse_file();
    let x = a.find_number_of_squares();

    println!("Answer is: {x}");

    println!("Done!");
}

#[derive(Default, Debug)]
pub struct App {
    path_to_file: String,
    grid: Vec<Vec<char>>,
}

impl App {
    pub fn new(path_to_file: String) -> Self {
        Self {
            path_to_file,
            ..Default::default()
        }
    }

    pub fn parse_file(&mut self) {
        let lines = self.read_lines(&self.path_to_file).unwrap();

        for line in lines.flatten() {
            let mut grid_line = Vec::new();
            for ch in line.chars() {
                grid_line.push(ch);
            }

            self.grid.push(grid_line);
        }
    }

    pub fn find_number_of_squares(&self) -> u32 {
        let grid_length = self.grid.len();
        let line_length = self.grid[0].len(); // assuming all lines have the same length

        let mut num_squares = 0;

        for i in 0..grid_length {
            for j in 0..line_length {
                if self.grid[i][j] == '#' {
                    let hits = self.find_hit(i, j, line_length);
                    num_squares += hits;
                }
            }
        }

        num_squares
    }

    fn find_hit(&self, initial_y: usize, initial_x: usize, line_length: usize) -> u32 {
        let mut hits = 0;
        for j in initial_x + 1..line_length {
            if self.grid[initial_y][j] == '#' {
                let size = j - initial_x;
                // println!("Found size is: {size}");

                if self.find_square(initial_y, initial_x, size) {
                    hits += 1;
                }
            }
        }

        hits
    }

    fn find_square(&self, initial_y: usize, initial_x: usize, size: usize) -> bool {
        let grid_length = self.grid.len();
        let line_length = self.grid[0].len(); // assuming all lines have the same length

        if initial_y + size >= grid_length || initial_x + size >= line_length {
            return false;
        }

        if self.grid[initial_y][initial_x + size] != '#' {
            return false;
        }
        if self.grid[initial_y + size][initial_x + size] != '#' {
            return false;
        }
        if self.grid[initial_y + size][initial_x] != '#' {
            return false;
        }

        true
    }

    fn read_lines<P>(&self, filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
    where
        P: AsRef<Path>,
    {
        let file = File::open(filename)?;
        Ok(io::BufReader::new(file).lines())
    }
}
