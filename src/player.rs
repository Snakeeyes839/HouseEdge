#[derive(Debug, PartialEq)]
pub enum PlayerEvent {
    Insurance,
    Play,
    End,
    None,
}

pub enum PlayerState {
    Wait(Wait),
    Play(Play),
    End(End),
}

impl PlayerState {
    pub fn new(bet: f64, card1: i32, card2: i32) -> PlayerState {
        PlayerState::Wait(Wait::new(bet, card1, card2))
    }
}

#[derive(Debug, PartialEq)]
pub struct Wait {
    bet: f64,
    insurance_bet: f64,
    card1: i32, // While waiting for Dealer the game may end before drawing more cards
    card2: i32, // So, no need utilizing the Heap with Vec unless necessary
    total: i32,
    soft_total: i32,
    ace_count: i32,
}

#[derive(Debug, PartialEq)]
pub struct Play {
    bet: f64,
    cards: Vec<i32>,
    total: i32,
    soft_total: i32,
    can_surrender: bool,
    ace_count: i32,
}

#[derive(Debug, PartialEq)]
pub struct End {
    bet: f64,
    total: i32,
}

impl Wait {
    pub fn new(bet: f64, card1: i32, card2: i32) -> Self {
        println!("Waiting bet ${}", bet);

        let hard_total: i32;
        let mut soft_total: i32;
        let mut ace_count = 0;

        if card1 == 11 {
            soft_total = 1;
            ace_count = 1;

        } else {
            soft_total = card1;
        }

        if card2 == 11 {
            soft_total += 1;
            ace_count += 1;
        } else {
            soft_total += card2;
        }

        // We need to restrict the hard total to be below 21 on the first hand
        if ace_count == 2 {
            hard_total = 12;
        } else {
            hard_total = card1 + card2;
        }

        Wait {
            bet: bet,
            insurance_bet: 0.0,
            card1: card1,
            card2: card2,
            total: hard_total,
            soft_total: soft_total,
            ace_count: ace_count,
        }
    }
}