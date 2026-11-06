mod player;
mod dealer;
mod playing_decisions;
use player::PlayerEvent;
use dealer::{DealerState, DealerEvent};

fn main() {
    let up_card = 10;
    let hole_card = 11;
    let card1 = 2;
    let card2 = 2;
    let dealt_card = 10;

    let dealer_state = DealerState::new(up_card, hole_card);
    
    dealer_state.print();
}