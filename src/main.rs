use std::io::{self, Write};

const BOARD_SIZE: usize = 3;

// Represents the game board
type Board = [[char; BOARD_SIZE]; BOARD_SIZE];

// Enum to represent the players
#[derive(Debug, Clone, Copy, PartialEq)]
enum Player {
    X,
    O,
}

impl Player {
    fn to_char(&self) -> char {
        match self {
            Player::X => 'X',
            Player::O => 'O',
        }
    }

    fn opponent(&self) -> Player {
        match self {
            Player::X => Player::O,
            Player::O => Player::X,
        }
    }
}

fn main() {
    let mut board: Board = [[' '; BOARD_SIZE]; BOARD_SIZE];
    let mut current_player = Player::X;
    let mut game_over = false;

    println!("Welcome to Tic-Tac-Toe!");

    while !game_over {
        print_board(&board);

        // Get player input
        let (row, col) = get_player_move(current_player, &board);

        // Update board
        board[row][col] = current_player.to_char();

        // Check for win
        if check_win(&board, current_player) {
            print_board(&board);
            println!("Player {:?} wins!", current_player);
            game_over = true;
        } else if check_draw(&board) {
            print_board(&board);
            println!("It's a draw!");
            game_over = true;
        } else {
            // Switch player
            current_player = current_player.opponent();
        }
    }
}

// Prints the current state of the board to the console
fn print_board(board: &Board) {
    println!("\n-------------");
    for row in board.iter() {
        print!("| ");
        for cell in row.iter() {
            print!("{} | ", cell);
        }
        println!("\n-------------");
    }
}

// Gets valid input from the player
fn get_player_move(player: Player, board: &Board) -> (usize, usize) {
    loop {
        print!("Player {:?}, enter your move (row col): ", player);
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        let parts: Vec<&str> = input.trim().split_whitespace().collect();

        if parts.len() == 2 {
            if let (Ok(row), Ok(col)) = (parts[0].parse::<usize>(), parts[1].parse::<usize>()) {
                if row < BOARD_SIZE && col < BOARD_SIZE {
                    if board[row][col] == ' ' {
                        return (row, col);
                    } else {
                        println!("That cell is already taken. Try again.");
                    }
                } else {
                    println!("Invalid row or column. Please enter values between 0 and {}.", BOARD_SIZE - 1);
                }
            } else {
                println!("Invalid input. Please enter two numbers separated by a space (e.g., '0 1').");
            }
        } else {
            println!("Invalid input format. Please enter row and column numbers (e.g., '0 1').");
        }
    }
}

// Checks if the current player has won the game
fn check_win(board: &Board, player: Player) -> bool {
    let player_char = player.to_char();

    // Check rows
    for row in 0..BOARD_SIZE {
        if board[row].iter().all(|&cell| cell == player_char) {
            return true;
        }
    }

    // Check columns
    for col in 0..BOARD_SIZE {
        if (0..BOARD_SIZE).all(|row| board[row][col] == player_char) {
            return true;
        }
    }

    // Check diagonals
    // Top-left to bottom-right
    if (0..BOARD_SIZE).all(|i| board[i][i] == player_char) {
        return true;
    }
    // Top-right to bottom-left
    if (0..BOARD_SIZE).all(|i| board[i][BOARD_SIZE - 1 - i] == player_char) {
        return true;
    }

    false
}

// Checks if the game is a draw (board is full)
fn check_draw(board: &Board) -> bool {
    board.iter().all(|row| row.iter().all(|&cell| cell != ' '))
}
