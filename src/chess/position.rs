use bevy::prelude::*;

use super::*;

#[derive(Component, Clone)]
pub struct ChessBoardPosition {
    pub pieces: [Option<ChessPiece>; 64],
    pub turn: PieceColor,
    pub castling_rights: u8,
}

impl Default for ChessBoardPosition {
    fn default() -> Self {
        ChessBoardPosition::DEFAULT_WHITE_FEN.into()
    }
}

impl Into<ChessBoardPosition> for &'static str {
    fn into(self) -> ChessBoardPosition {
        let mut pieces = [None; 64];

        let mut iterator = self.split_whitespace();
        let mut square_index: usize = 0;

        let fen_ranks = iterator.next().expect("Invalid FEN: Missing fen position.");

        for rank in fen_ranks.split("/") {
            for c in rank.chars() {
                if let Some(num) = c.to_digit(10) {
                    square_index += num as usize;
                } else {
                    let piece = c.into();
                    pieces[square_index] = Some(piece);
                    square_index += 1;
                }
            }
        }

        let turn = iterator.next().expect("Invalid FEN: Missing current turn.");
        let turn = turn.chars().next().unwrap().into();

        let castling_rights = iterator
            .next()
            .expect("Invalid FEN: Missing castling rights.");
        let castling_rights = ((castling_rights.contains("K") as u8) << 3) |
            ((castling_rights.contains("Q") as u8) << 2) |
            ((castling_rights.contains("k") as u8) << 1) |
            (castling_rights.contains("q") as u8);

        ChessBoardPosition {
            pieces,
            turn,
            castling_rights,
        }
    }
}

impl ChessBoardPosition {
    pub const DEFAULT_BLACK_FEN: &'static str =
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR b KQkq - 0 1";
    pub const DEFAULT_WHITE_FEN: &'static str =
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

    fn is_valid_position(col: isize, row: isize) -> bool {
        let is_valid_col = col >= 0 && col < 8;
        let is_valid_row = row >= 0 && row < 8;

        is_valid_col && is_valid_row
    }

    fn to_position(index: usize) -> (isize, isize) {
        (index as isize % 8, index as isize / 8)
    }

    fn to_index(col: isize, row: isize) -> usize {
        (8 * row + col) as usize
    }

    pub fn change_turn(&mut self) {
        self.turn = if self.turn == PieceColor::White {
            PieceColor::Black
        } else {
            PieceColor::White
        };
    }

    pub fn king_moves(&self, index: usize, color: PieceColor) -> Vec<usize> {
        let mut moves = vec![];
        let offsets = vec![
            (-1isize, 1isize),
            (0, 1),
            (1, 1),
            (-1, 0),
            (1, 0),
            (-1, -1),
            (0, -1),
            (1, -1),
        ];

        moves.extend(self.offset_moves(index, color, offsets));

        let (col, row) = Self::to_position(index);
        let castling_bit_offset = match color {
            PieceColor::White => 2,
            PieceColor::Black => 0,
        };

        for (i, offset) in [-1isize, 1].into_iter().enumerate() {
            let map_fn = |n| Self::to_index(col + offset * n, row);
            let has_castling_right = ((1 << (castling_bit_offset + i)) & self.castling_rights) != 0;
            let has_no_obstacles = (1..=2).map(map_fn).all(|i| self.pieces[i].is_none());

            if has_castling_right && has_no_obstacles {
                moves.push(Self::to_index(col + offset * 2, row))
            }
        }

        moves
    }

    pub fn knight_moves(&self, index: usize, color: PieceColor) -> Vec<usize> {
        let offsets = vec![
            (-2, -1),
            (-1, -2),
            (2, -1),
            (1, -2),
            (-2, 1),
            (-1, 2),
            (2, 1),
            (1, 2),
        ];

        self.offset_moves(index, color, offsets)
    }

    pub fn pawn_moves(&self, index: usize, color: PieceColor) -> Vec<usize> {
        let (col, row) = Self::to_position(index);
        let mut moves = vec![];

        let direction: isize = match color {
            PieceColor::White => -1,
            PieceColor::Black => 1,
        };

        let starting_row = match color {
            PieceColor::White => 6,
            PieceColor::Black => 1,
        };

        let new_row = row + direction;
        let new_index = Self::to_index(col, new_row);
        if Self::is_valid_position(col, new_row) && self.pieces[new_index].is_none() {
            moves.push(new_index);
            let double_index = Self::to_index(col, new_row + direction);
            if row == starting_row && self.pieces[double_index].is_none() {
                moves.push(double_index);
            }
        }

        let diagonal_offsets = [-1, 1];
        for &offset in &diagonal_offsets {
            let new_col = col as isize + offset;
            if !Self::is_valid_position(new_col, new_row) {
                continue;
            }

            let capture_index = Self::to_index(new_col, new_row);
            let new_piece = self.pieces[capture_index];
            if new_piece.filter(|p| p.color != color).is_none() {
                continue;
            }

            moves.push(capture_index);
        }

        moves
    }

    pub fn rook_moves(&self, index: usize, color: PieceColor) -> Vec<usize> {
        let mut moves = vec![];
        let directions = [(0isize, 1isize), (0, -1), (1, 0), (-1, 0)];

        for &direction in directions.iter() {
            moves.extend(self.sliding_moves(index, color, direction));
        }

        moves
    }

    pub fn bishop_moves(&self, index: usize, color: PieceColor) -> Vec<usize> {
        let mut moves = vec![];
        let directions = [(1isize, -1isize), (1, 1), (-1, 1), (-1, -1)];

        for &direction in directions.iter() {
            moves.extend(self.sliding_moves(index, color, direction));
        }

        moves
    }

    pub fn queen_moves(&self, index: usize, color: PieceColor) -> Vec<usize> {
        let mut moves = vec![];
        moves.extend(self.rook_moves(index, color));
        moves.extend(self.bishop_moves(index, color));
        moves
    }

    fn offset_moves(
        &self,
        index: usize,
        color: PieceColor,
        offsets: Vec<(isize, isize)>,
    ) -> Vec<usize> {
        let mut moves = vec![];
        let (col, row) = Self::to_position(index);

        for offset in offsets.iter() {
            let new_col: isize = offset.0 + col;
            let new_row: isize = offset.1 + row;

            if !Self::is_valid_position(new_col, new_row) {
                continue;
            }

            let new_index = Self::to_index(new_col, new_row);
            let new_piece = self.pieces[new_index];

            if new_piece.filter(|p| p.color == color).is_some() {
                continue;
            }

            moves.push(new_index);
        }

        moves
    }

    fn sliding_moves(
        &self,
        index: usize,
        color: PieceColor,
        direction: (isize, isize),
    ) -> Vec<usize> {
        let (col, row) = Self::to_position(index);
        let (dx, dy) = direction;
        let mut moves = vec![];
        let mut new_col = col;
        let mut new_row = row;

        loop {
            new_col += dx;
            new_row += dy;

            if !Self::is_valid_position(new_col, new_row) {
                break;
            }

            let new_index = Self::to_index(new_col, new_row);
            let new_piece = self.pieces[new_index];

            if new_piece.filter(|p| p.color == color).is_some() {
                break;
            }

            moves.push(new_index);

            if new_piece.is_some() {
                break;
            }
        }

        moves
    }
}

impl std::fmt::Debug for ChessBoardPosition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "+-+-+-+-+-+-+-+-+")?;
        for i in (0..8).rev() {
            for j in (0..8).rev() {
                let ch = match self.pieces[(i * 8) + j] {
                    Some(piece) => piece.into(),
                    None => ' ',
                };

                write!(f, "|{}", ch)?;
            }

            writeln!(f, "|")?;
            writeln!(f, "+-+-+-+-+-+-+-+-+")?;
        }

        Ok(())
    }
}
