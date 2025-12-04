


fn main() {
    let input = include_str!("input.txt");
    let mut grid: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();


    let no_rows = grid.len();
    let no_cols = grid[0].len();

    let mut no_collected = 1;
    let mut total_collected = 0;
    while no_collected > 0 {
        no_collected = 0;
        for i in 0..no_rows {
            for j in 0..no_cols {
                if grid[i][j] == '@' {
                    let mut count_adjacent_ats = 0;
                    // check adjacent cells

                    // check up
                    if i > 0 {
                        if grid[i - 1][j] == '@' {
                            count_adjacent_ats += 1;
                        }
                    }
                    // check down
                    if i < no_rows - 1 {
                        if grid[i + 1][j] == '@' {
                            count_adjacent_ats += 1;
                        }
                    }
                    // check left
                    if j > 0 {
                        if grid[i][j - 1] == '@' {
                            count_adjacent_ats += 1;
                        }
                    }

                    // check right
                    if j < no_cols - 1 {
                        if grid[i][j + 1] == '@' {
                            count_adjacent_ats += 1;
                        }
                    }

                    // check top left
                    if i > 0 && j > 0 {
                        if grid[i - 1][j - 1] == '@' {
                            count_adjacent_ats += 1;
                        }
                    }

                    // check top right
                    if i > 0 && j < no_cols - 1 {
                        if grid[i - 1][j + 1] == '@' {
                            count_adjacent_ats += 1;
                        }
                    }

                    // check bottom left
                    if i < no_rows - 1 && j > 0 {
                        if grid[i + 1][j - 1] == '@' {
                            count_adjacent_ats += 1;
                        }
                    }

                    // check bottom right
                    if i < no_rows - 1 && j < no_cols - 1 {
                        if grid[i + 1][j + 1] == '@' {
                            count_adjacent_ats += 1;
                        }
                    }

                    if count_adjacent_ats < 4 {
                        grid[i][j] = '.';
                        no_collected += 1;
                    }
                }
            }
        }
        total_collected += no_collected;
    }

    println!("{}", total_collected);

}
