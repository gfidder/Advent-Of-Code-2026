use std::{
    collections::HashSet,
    fs::File,
    io::{self, BufRead},
    path::Path,
};

fn main() {
    let mut a = App::new("day1-2/input_file.txt".into());
    a.parse_file();
    let (x, y, z) = a.get_largest_ids();

    let mult = x * y * z;

    println!("Answer is: {mult}");

    println!("Done!");
}

#[derive(Default, Debug)]
pub struct App {
    path_to_file: String,
    ids: Vec<i32>,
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
            let x: i32 = line.trim().parse().unwrap();
            self.ids.push(x);
        }

        self.ids.sort();
    }

    pub fn get_largest_ids(&self) -> (i32, i32, i32) {
        let mut hashset = HashSet::new();
        for id in self.ids.iter() {
            hashset.insert(id);
        }

        let mut hits: Vec<(i32, i32)> = vec![];

        for count_id in hashset.into_iter() {
            let mut count = 0;

            for id in self.ids.iter() {
                if id == count_id {
                    count += 1;
                }
            }

            println!("{count}");

            hits.push((count_id.clone(), count));
        }

        hits.sort_by(|a, b| b.1.cmp(&a.1));

        let x = hits.iter().rev().nth(0).unwrap().0;
        let y = hits.iter().rev().nth(1).unwrap().0;
        let z = hits.iter().rev().nth(2).unwrap().0;

        (x, y, z)
    }

    fn read_lines<P>(&self, filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
    where
        P: AsRef<Path>,
    {
        let file = File::open(filename)?;
        Ok(io::BufReader::new(file).lines())
    }
}
