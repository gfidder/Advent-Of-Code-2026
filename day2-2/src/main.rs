use std::{
    fs::File,
    io::{self, BufRead},
    path::Path,
};

fn main() {
    let mut a = App::new("day2-2/input_file.txt".into());
    a.parse_file();
    let x = a.calculate_total_distance();

    println!("Answer is: {x}");

    println!("Done!");
}

#[derive(Default, Debug)]
pub struct App {
    path_to_file: String,
    waypoints: Vec<char>,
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
            for ch in line.chars() {
                self.waypoints.push(ch);
            }
        }

        self.waypoints.sort_by_key(|&c| rank(c));

        // println!("Sorted waypoints: {:?}", self.waypoints)
    }

    pub fn calculate_total_distance(&self) -> i32 {
        let initial_position = 'r';
        let mut current_position = initial_position;
        let mut positions_moved = 0;

        for next_waypoint in self.waypoints.iter() {
            let x = match current_position {
                'r' => {
                    if *next_waypoint == 'r' {
                        positions_moved += 6;
                    } else if *next_waypoint == 'o' {
                        positions_moved += 1;
                    } else if *next_waypoint == 'y' {
                        positions_moved += 2;
                    } else if *next_waypoint == 'g' {
                        positions_moved += 3;
                    } else if *next_waypoint == 'b' {
                        positions_moved += 4;
                    } else if *next_waypoint == 'v' {
                        positions_moved += 5;
                    }
                    *next_waypoint
                }
                'o' => {
                    if *next_waypoint == 'r' {
                        positions_moved += 5;
                    } else if *next_waypoint == 'o' {
                        positions_moved += 6;
                    } else if *next_waypoint == 'y' {
                        positions_moved += 1;
                    } else if *next_waypoint == 'g' {
                        positions_moved += 2;
                    } else if *next_waypoint == 'b' {
                        positions_moved += 3;
                    } else if *next_waypoint == 'v' {
                        positions_moved += 4;
                    }
                    *next_waypoint
                }
                'y' => {
                    if *next_waypoint == 'r' {
                        positions_moved += 4;
                    } else if *next_waypoint == 'o' {
                        positions_moved += 5;
                    } else if *next_waypoint == 'y' {
                        positions_moved += 6;
                    } else if *next_waypoint == 'g' {
                        positions_moved += 1;
                    } else if *next_waypoint == 'b' {
                        positions_moved += 2;
                    } else if *next_waypoint == 'v' {
                        positions_moved += 3;
                    }
                    *next_waypoint
                }
                'g' => {
                    if *next_waypoint == 'r' {
                        positions_moved += 3;
                    } else if *next_waypoint == 'o' {
                        positions_moved += 4;
                    } else if *next_waypoint == 'y' {
                        positions_moved += 5;
                    } else if *next_waypoint == 'g' {
                        positions_moved += 6;
                    } else if *next_waypoint == 'b' {
                        positions_moved += 1;
                    } else if *next_waypoint == 'v' {
                        positions_moved += 2;
                    }
                    *next_waypoint
                }
                'b' => {
                    if *next_waypoint == 'r' {
                        positions_moved += 2;
                    } else if *next_waypoint == 'o' {
                        positions_moved += 3;
                    } else if *next_waypoint == 'y' {
                        positions_moved += 4;
                    } else if *next_waypoint == 'g' {
                        positions_moved += 5;
                    } else if *next_waypoint == 'b' {
                        positions_moved += 6;
                    } else if *next_waypoint == 'v' {
                        positions_moved += 1;
                    }
                    *next_waypoint
                }
                'v' => {
                    if *next_waypoint == 'r' {
                        positions_moved += 1;
                    } else if *next_waypoint == 'o' {
                        positions_moved += 2;
                    } else if *next_waypoint == 'y' {
                        positions_moved += 3;
                    } else if *next_waypoint == 'g' {
                        positions_moved += 4;
                    } else if *next_waypoint == 'b' {
                        positions_moved += 5;
                    } else if *next_waypoint == 'v' {
                        positions_moved += 6;
                    }
                    *next_waypoint
                }
                _ => {
                    println!("Unknown current position!");
                    *next_waypoint
                }
            };

            current_position = x;
        }

        positions_moved
    }

    fn read_lines<P>(&self, filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
    where
        P: AsRef<Path>,
    {
        let file = File::open(filename)?;
        Ok(io::BufReader::new(file).lines())
    }
}

fn rank(c: char) -> usize {
    match c {
        'r' => 0,
        'v' => 1,
        'b' => 2,
        'g' => 3,
        'y' => 4,
        'o' => 5,
        _ => c as usize,
    }
}
