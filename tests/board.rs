use chess::chess::{Board, BoardIter, Game, Piece, Promotion};

#[test]
fn to_fen() {
    let board = Board::default();
    assert_eq!(
        board.into_fen_board(),
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR"
    );

    let game = Game::default();
    assert_eq!(
        game.as_fen(),
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
    )
}

#[test]
fn basic_moves() {
    let mut game = Game::default();

    assert!(game.move_checked((4, 1), (4, 3), None).is_ok());
    assert!(game.move_checked((2, 6), (2, 4), None).is_ok());

    assert_eq!(
        game.as_fen(),
        "rnbqkbnr/pp1ppppp/8/2p5/4P3/8/PPPP1PPP/RNBQKBNR w KQkq c6 0 2"
    )
}

#[test]
fn illegal_moves() {
    // cannot move into check
    let mut game = Game::from_fen("8/8/8/5k2/2Q5/8/1K6/8 b - - 0 1").expect("FEN is valid");
    assert!(!game.move_checked((4, 4), (4, 3), None).is_ok());

    // cannot stay in check with move (must move out of check)
    let mut game = Game::from_fen("8/8/8/8/2Q2k2/5p2/1K6/8 b - - 0 1").expect("FEN is valid");
    assert!(!game.move_checked((5, 2), (5, 1), None).is_ok());

    // cannot move two from wrong position (pawn)
    let mut game = Game::from_fen("8/8/2R5/8/5P2/5kr1/1K6/8 w - - 0 1").expect("FEN is valid");
    assert!(!game.move_checked((5, 3), (5, 5), None).is_ok());
}

// This is by far the most important test. If you pass this, the representation is
// extremely likely to be correct
#[test]
fn perft_test() {
    type Pos = (isize, isize);
    type Move = (Pos, Pos, Option<Promotion>);
    fn every_legal_move(game: Game) -> Vec<Move> {
        let mut legal_moves = Vec::default();

        for pos in BoardIter::default() {
            if let Some(piece) = game.board[pos]
                && piece.color() == game.turn
            {
                let moves = game.all_legal_moves(pos);

                for dest in moves {
                    match (piece, dest) {
                        (Piece::WPawn, (_, 7)) | (Piece::BPawn, (_, 0)) => {
                            legal_moves.extend(
                                [
                                    (pos, dest, Some(Promotion::Queen)),
                                    (pos, dest, Some(Promotion::Knight)),
                                    (pos, dest, Some(Promotion::Rook)),
                                    (pos, dest, Some(Promotion::Bishop)),
                                ]
                                .iter(),
                            );
                        }
                        _ => legal_moves.push((pos, dest, None)),
                    }
                }
            }
        }

        legal_moves
    }

    // slow, try to stay under 1 mil possible moves
    fn perft(game: Game, depth: i32) -> usize {
        if depth == 0 {
            return 0;
        }

        if depth == 1 {
            return every_legal_move(game).len();
        }

        let mut num = 0;

        for (s, e, p) in every_legal_move(game) {
            let mut ngame = game;
            ngame.move_checked(s, e, p);

            num += perft(ngame, depth - 1);
        }

        num
    }

    let start = Game::default();
    assert_eq!(perft(start, 1), 20);
    assert_eq!(perft(start, 2), 400);
    assert_eq!(perft(start, 3), 8902);
    assert_eq!(perft(start, 4), 197281);

    let kiwipete =
        Game::from_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1")
            .expect("FEN is valid");
    assert_eq!(perft(kiwipete, 1), 48);
    assert_eq!(perft(kiwipete, 2), 2039);
    assert_eq!(perft(kiwipete, 3), 97862);
    // assert_eq!(perft(kiwipete, 4), 4085603);

    let pos5 = Game::from_fen("rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8")
        .expect("FEN is valid");

    assert_eq!(perft(pos5, 1), 44);
    assert_eq!(perft(pos5, 2), 1486);
    assert_eq!(perft(pos5, 3), 62379);
    // assert_eq!(perft(pos4, 4), 2103487);
}
