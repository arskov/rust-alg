struct Solution;

impl Solution {
    pub fn is_valid_sudoku(board: Vec<Vec<char>>) -> bool {
        let mut row = [[false; 9]; 9];
        let mut col = [[false; 9]; 9];
        let mut bks = [[false; 9]; 9];
        for r in 0..9 {
            for c in 0..9 {
                let ch = board[r][c];
                if ch == '.' {
                    continue;
                }
                let d = (ch as u8 - b'1') as usize;
                let b = (r / 3) * 3 + c / 3;
                if row[r][d] || col[c][d] || bks[b][d] {
                    return false;
                }
                row[r][d] = true;
                col[c][d] = true;
                bks[b][d] = true;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn accepts_partial_board() {
        let board = [
            "53..7....",
            "6..195...",
            ".98....6.",
            "8...6...3",
            "4..8.3..1",
            "7...2...6",
            ".6....28.",
            "...419..5",
            "....8..79",
        ]
        .into_iter()
        .map(|row| row.chars().collect())
        .collect();
        assert!(Solution::is_valid_sudoku(board));
    }

    #[test]
    fn accepts_empty_board() {
        assert!(Solution::is_valid_sudoku(vec![vec!['.'; 9]; 9]));
    }

    #[test]
    fn rejects_duplicate_in_row_across_boxes() {
        let mut board = vec![vec!['.'; 9]; 9];
        board[0][0] = '1';
        board[0][8] = '1';
        assert!(!Solution::is_valid_sudoku(board));
    }

    #[test]
    fn rejects_duplicate_in_column_across_boxes() {
        let mut board = vec![vec!['.'; 9]; 9];
        board[0][8] = '9';
        board[8][8] = '9';
        assert!(!Solution::is_valid_sudoku(board));
    }

    #[test]
    fn rejects_duplicate_in_box_across_rows_and_columns() {
        let mut board = vec![vec!['.'; 9]; 9];
        board[6][6] = '5';
        board[8][8] = '5';
        assert!(!Solution::is_valid_sudoku(board));
    }
}
