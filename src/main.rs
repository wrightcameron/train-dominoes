use std::ops::Index;

use rand::rng;
use rand::seq::SliceRandom;

type Domino = (u8, u8);
type Dominoes = Vec<Domino>;

#[derive(Debug)]
struct Player<'a> {
    hand: &'a [(u8, u8)],
    rail: Dominoes,
    leaf_numbers: Vec<u8>,
    is_train_up: bool,
}

//fn calc_player_score(hand: Dominoes) -> u32 {
//    hand.iter().map(|x| x.0 + x.1).sum()
//}

fn main() {
    // Set players
    let num_players = 8_u8; // TODO Make this changable in the future.
    let starting_hand_size = if num_players >= 2 && num_players <= 4 {
        15
    } else if num_players >= 5 && num_players <= 6 {
        11
    } else if num_players >= 7 && num_players <= 8 {
        8
    } else {
        0
    };
    let mut score_board = vec![0; num_players.into()];
    // Create Domino Pile
    let mut domino_pile = Vec::new();
    for i in 0..13 {
        for j in 0..13 {
            domino_pile.push((i, j))
        }
    }
    println!("{:?}", domino_pile); //TODO Change this to debug message
    round(0, num_players, starting_hand_size, &mut domino_pile);
    //for i in 0..13 {
    //    round(i, num_players, starting_hand_size, &mut domino_pile);
    //}
    println!("Final Score: {:?}", score_board);
    // Create players
    // Create pile of dominoes
    // Give random dominoes to each player
}

fn round(number: u8, num_players: u8, hand_size: u8, domino_pile: &mut Dominoes) {
    // Check if number is less than 0 or greater than 12, error if and return.
    if number > 12 {
        return; // Should error out instead, but need to return an error
    }
    // Shuffle domino pile
    domino_pile.shuffle(&mut rng());
    // Remove round specific domino
    let index = domino_pile
        .iter()
        .position(|x| *x == (number, number))
        .unwrap();
    let round_domino = domino_pile.remove(index);
    // Create players
    let mut players: Vec<Player> = Vec::new();
    for i in 0..num_players {
        let start: usize = (hand_size * i).into();
        let end: usize = (hand_size * (i + 1)).into();
        let new_player = Player {
            hand: &domino_pile[start..end],
            rail: Vec::new(),
            leaf_numbers: vec![number], //First valid move on own rail is the round domino
            is_train_up: false,
        };
        players.push(new_player);
    }
    // Add remaining dominoes into grab pile
    let start: usize = (hand_size * num_players).into();
    let end: usize = domino_pile.len();
    let grab_pile = &domino_pile[start..end];
    for i in 0..num_players {
        player_action(i.into(), &mut players);
    }
}

fn player_action(player_index: usize, players: &mut Vec<Player>) {
    let player = &players[player_index];
    // Check if any pieces can be played on own rail
    // Check if any pieces can be played on other players rails
}
