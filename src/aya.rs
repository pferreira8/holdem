use std::cmp::Ordering;

use aya_poker::base::{Hand, CARDS};
use aya_poker::deck::Deck;
use aya_poker::poker_rank;

/// Number of random board run-outs sampled per equity calculation.
const SAMPLE_SIZE: usize = 100_000;

/// Monte Carlo estimate of `player`'s share of the pot against `opponent`,
/// given the cards already on `board` (0 to 5 cards).
///
/// Returns a value in 0.0..=1.0; ties count as half a pot.
/// Adapted from the aya_poker README example.
pub fn equity_calculator(player: &Hand, opponent: &Hand, board: &Hand) -> f64 {
    // Deck of every card not already held by a player or on the board.
    let available_cards = CARDS
        .iter()
        .filter(|c| !player.contains(c))
        .filter(|c| !opponent.contains(c))
        .filter(|c| !board.contains(c));
    let mut deck = Deck::with_seed(available_cards, rand::random());

    let missing = 5 - board.len();
    let mut pots_won = 0.0;
    for _ in 0..SAMPLE_SIZE {
        deck.reset();
        let complete_board = board
            .iter()
            .chain(deck.deal(missing).unwrap().iter())
            .collect::<Hand>();

        let mut player_hand = *player;
        player_hand.extend(complete_board.iter());

        let mut opponent_hand = *opponent;
        opponent_hand.extend(complete_board.iter());

        match poker_rank(&player_hand).cmp(&poker_rank(&opponent_hand)) {
            Ordering::Greater => pots_won += 1.0,
            Ordering::Less => {}
            Ordering::Equal => pots_won += 0.5,
        }
    }

    pots_won / SAMPLE_SIZE as f64
}
