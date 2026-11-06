use crate::player::PlayerEvent;

#[derive(Debug, PartialEq)]
pub enum DealerEvent {
    BJ,
    NoBJ,
    Insurance,
    End,
    None,
}

#[derive(Debug, PartialEq)]
pub enum DealerState {
    Deal(Deal),
    Wait(Wait),
    Play(Play),
    End(End),
}

impl DealerState {
    pub fn new(up_card: i32, hole_card: i32) -> DealerState {
        let state = Deal::new(up_card, hole_card);
        DealerState::Deal(state)
    }

    pub fn transition(self, event: PlayerEvent) -> Self {
        match self {
            DealerState::Deal(s) => s.transition(),
            DealerState::Wait(s) => s.transition(),
            DealerState::Play(s) => s.transition(),
            DealerState::End(s) => s.transition(),
        }
    }

    pub fn print(&self) {
        match self {
            DealerState::Deal(s) => s.print(),
            DealerState::Wait(s) => s.print(),
            DealerState::Play(s) => s.print(),
            DealerState::End(s) => s.print(),
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Deal {
    up_card: i32,
    hole_card: i32,
    total: i32,
}

#[derive(Debug, PartialEq)]
pub struct Wait {
    up_card: i32, // While waiting for Player the game may end before drawing more cards
    hole_card: i32, // So, no need utilizing the Heap with Vec unless necessary
    total: i32,
}

#[derive(Debug, PartialEq)]
pub struct Play {
    cards: Vec<i32>,
    total: i32,
    soft_total: i32,
    ace_count: i32,
}

#[derive(Debug, PartialEq)]
pub struct End {
    total: i32,
}

impl Deal {
    pub fn new(up_card: i32, hole_card: i32) -> Self {
        println!("Up Card {}\nHole Card {}", up_card, hole_card);

        Deal {
            up_card: up_card,
            hole_card: hole_card,
            total: up_card + hole_card,
        }
    }

    fn transition(self) -> DealerState {
        DealerState::Deal(self)
    }

    fn print(&self) {
        println!("{}, {}", self.up_card, self.hole_card);
    }
}

impl Wait {
    fn print(&self) {
        println!("Wait {}", self.total);
    }
    
    fn transition(self) -> DealerState {
        DealerState::Wait(self)
    }
}

impl Play {
    fn print(&self) {
        println!("Play ${}", self.total);
    }

    fn transition(self) -> DealerState {
        DealerState::Play(self)
    }
}

impl End {
    fn print(&self) {
        println!("End {}", self.total);
    }

    fn transition(self) -> DealerState {
        DealerState::End(self)
    }
}


#[cfg(test)] 
mod tests {
    use super::*;

    #[test]
    fn deal_insurance_event() {
        let state = DealerState::new(11, 10);

        assert_eq!(
            state.transition(PlayerEvent::None), 
            DealerState::Deal(Deal{
                up_card: 11,
                hole_card: 10,
                total: 21,
            })
        );
    }

    #[test]
    fn deal_play_event() {
        let state = DealerState::new(11, 10);

        assert_eq!(
            state, 
            DealerState::Deal(Deal{
                up_card: 11,
                hole_card: 10,
                total: 21,
            })
        );
    }

    #[test]
    fn deal_end_event() {
        let state = DealerState::new(11, 10);

        assert_eq!(
            state, 
            DealerState::Deal(Deal{
                up_card: 11,
                hole_card: 10,
                total: 21,
            })
        );
    }

    #[test]
    fn deal_no_event() {
        let state = DealerState::new(11, 10);

        assert_eq!(
            state, 
            DealerState::Deal(Deal{
                up_card: 11,
                hole_card: 10,
                total: 21,
            })
        );
    }

    #[test]
    fn deal_blackjack_event() {
        let state = DealerState::new(10, 11);

        assert_eq!(
            state, 
            DealerState::Deal(Deal{
                up_card: 10,
                hole_card: 11,
                total: 21,
            })
        );
    }

    #[test]
    fn deal_no_blackjack_event() {
        let state = DealerState::new(9, 11);

        assert_eq!(
            state, 
            DealerState::Deal(Deal{
                up_card: 9,
                hole_card: 11,
                total: 20,
            })
        );
    }
}