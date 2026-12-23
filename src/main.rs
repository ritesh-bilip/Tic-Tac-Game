use std::io;
const PLAYER_X: char = 'X';
const PLAYER_O: char = 'O';
const BOARD_SIZE: usize = 3;

//2D arry -3x3
type BOARD = [[char; BOARD_SIZE]; BOARD_SIZE];

fn initialize_board() -> BOARD {
    return [[' '; BOARD_SIZE]; BOARD_SIZE];
}
fn print_board(board: &BOARD) {
    println!("-------------");
    for row in board.iter() {
        print!("|");
        for cell in row.iter() {
            print!(" {} |", cell);
        }
        println!("\n-------------");
    }
}
fn check_winner(board: &BOARD, player: char) -> bool {
    // Check rows and columns
    for i in 0..BOARD_SIZE {
        if (board[i][0] == player && board[i][1] == player && board[i][2] == player)
            || (board[0][i] == player && board[1][i] == player && board[2][i] == player)
        {
            return true;
        }
    }
    // Check diagonals
    if (board[0][0] == player && board[1][1] == player && board[2][2] == player)
        || (board[0][2] == player && board[1][1] == player && board[2][0] == player)
    {
        return true;
    }
    return false;
}
fn is_board_full(board: &BOARD) -> bool {
    for row in board.iter() {
        for cell in row.iter() {
            if *cell == ' ' {
                return false;
            }
        }
    }
    return true;
}

fn play_game() {
    let mut board = initialize_board();
    let mut current_player = PLAYER_X;
    loop {
        print_board(&board);
        println!(
            "Player {}, enter your move (row and column): ",
            current_player
        );
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");
        let input: Vec<usize> = input
            .trim()
            .split_whitespace()
            .map(|x| x.parse::<usize>().expect("Please enter a valid number"))
            .collect();
        if input.len() != 2 || input[0] >= BOARD_SIZE || input[1] >= BOARD_SIZE {
            println!(
                "Invalid input. Please enter row and column numbers between 0 and {}.",
                BOARD_SIZE - 1
            );
            continue;
        }
        let row = input[0];
        let col = input[1];
        if board[row][col] != ' ' {
            println!("Cell already occupied. Try again.");
            continue;
        }
        board[row][col] = current_player;
        if check_winner(&board, current_player) {
            print_board(&board);
            println!("Player {} wins!", current_player);
            break;
        }
        if is_board_full(&board) {
            print_board(&board);
            println!("It's a draw!");
            break;
        }
        current_player = if current_player == PLAYER_X {
            PLAYER_O
        } else {
            PLAYER_X
        };
    }
}
fn main() {
    println!("Welcome to Tic Tac Toe!");
    play_game();

}
