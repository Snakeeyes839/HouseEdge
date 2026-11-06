use crate::player::PlayerEvent;

#[derive(Debug, PartialEq)]
pub enum DealerEvent {
    BJ,
    NoBJ,
    Insurance,
    End,
    None,
}

// Dealer State that holds the State Structs
#[derive(Debug, PartialEq)]
pub enum DealerState {
    Deal(Deal),
    Wait(Wait),
    Play(Play),
    End(End),
}

// Dealer State Implementation that returns the new DealerState and the 
// Dealer event that will drive the state change for the PlayerState
impl DealerState {
    pub fn new(up_card: i32, hole_card: i32) -> DealerState {
        let state = Deal::new(up_card, hole_card);
        DealerState::Deal(state)
    }

    pub fn transition(self, event: PlayerEvent) -> Self {
        match self {
            DealerState::Deal(s) => s.transition(event),
            DealerState::Wait(s) => s.transition(event),
            DealerState::Play(s) => s.transition(event),
            DealerState::End(s) => s.transition(event),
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

    fn print(&self) {
        println!("{}, {}", self.up_card, self.hole_card);
    }

    fn transition(self, event: PlayerEvent) -> DealerState {
        match event {
            PlayerEvent::Insurance => DealerState::Deal(self),
            PlayerEvent::Play => DealerState::Wait(self.wait()),
            PlayerEvent::End => DealerState::Deal(self),
            PlayerEvent::None => DealerState::Deal(self),
        }
    }

    pub fn wait(self) -> Wait {
        println!("Deal transitioning to WaitForDealer");

        Wait {
            up_card: self.up_card,
            hole_card: self.hole_card,
            total: self.total,
        }
    }
}

impl Wait {
    fn print(&self) {
        println!("Wait {}", self.total);
    }

    fn transition(self, event: PlayerEvent) -> DealerState {
        match event {
            PlayerEvent::Insurance => DealerState::Wait(self.wait()),
            PlayerEvent::Play => DealerState::Wait(self.wait()),
            PlayerEvent::End => DealerState::Wait(self.wait()),
            PlayerEvent::None => DealerState::Wait(self.wait()),
        }
    }

    pub fn wait(self) -> Self {
        self
    }
}

impl Play {
    fn print(&self) {
        println!("Play ${}", self.total);
    }

    fn transition(self, event: PlayerEvent) -> DealerState {
        match event {
            PlayerEvent::Insurance => DealerState::Play(self.play()),
            PlayerEvent::Play => DealerState::Play(self.play()),
            PlayerEvent::End => DealerState::Play(self.play()),
            PlayerEvent::None => DealerState::Play(self.play()),
        }
    }

    fn play(self) -> Self {
        self
    }
}

impl End {
    fn print(&self) {
        println!("End {}", self.total);
    }

    fn transition(self, event: PlayerEvent) -> DealerState {
        DealerState::End(self)
    }
}


#[cfg(test)] 
mod tests {
    use super::*;
    
    // Deal State
    #[test]
    fn deal_state_insurance_event() {
        let state = DealerState::new(11, 10);
        let event = PlayerEvent::Insurance;

        assert_eq!(
            state.transition(event), 
            DealerState::Deal(Deal{
                up_card: 11,
                hole_card: 10,
                total: 21,
            })
        );
    }

    #[test]
    fn deal_state_play_event() {
        let state = DealerState::new(11, 10);
        let event = PlayerEvent::Play;

        assert_eq!(
            state.transition(event), 
            DealerState::Wait(Wait{
                up_card: 11,
                hole_card: 10,
                total: 21,
            })
        );
    }

    #[test]
    fn deal_state_end_event() {
        let state = DealerState::new(11, 10);
        let event = PlayerEvent::End;

        assert_eq!(
            state.transition(event), 
            DealerState::Wait(Wait{
                up_card: 11,
                hole_card: 10,
                total: 21,
            })
        );
    }

    #[test]
    fn deal_state_no_event() {
        let state = DealerState::new(11, 10);
        let event = PlayerEvent::None;

        assert_eq!(
            state.transition(event), 
            DealerState::Wait(Wait{
                up_card: 11,
                hole_card: 10,
                total: 21,
            })
        );
    }
    
    // Wait State
    #[test]
    fn wait_state_insurance_event() {
        let state = DealerState::Wait(Wait{
                up_card: 11,
                hole_card: 10,
                total: 21,
        });
        let event = PlayerEvent::Insurance;

        assert_eq!(
            state.transition(event), 
            DealerState::Wait(Wait{
                up_card: 11,
                hole_card: 10,
                total: 21,
            })
        );
    }

    #[test]
    fn wait_state_play_event() {
        let state = DealerState::Wait(Wait{
                up_card: 11,
                hole_card: 10,
                total: 21,
        });
        let event = PlayerEvent::Play;

        assert_eq!(
            state.transition(event), 
            DealerState::Wait(Wait{
                up_card: 11,
                hole_card: 10,
                total: 21,
            })
        );
    }

    #[test]
    fn wait_state_end_event() {
        let state = DealerState::Wait(Wait{
                up_card: 11,
                hole_card: 10,
                total: 21,
        });
        let event = PlayerEvent::End;

        assert_eq!(
            state.transition(event), 
            DealerState::Wait(Wait{
                up_card: 11,
                hole_card: 10,
                total: 21,
            })
        );
    }

    #[test]
    fn wait_state_no_event() {
        let state = DealerState::Wait(Wait{
                up_card: 11,
                hole_card: 10,
                total: 21,
        });
        let event = PlayerEvent::None;

        assert_eq!(
            state.transition(event), 
            DealerState::Wait(Wait{
                up_card: 11,
                hole_card: 10,
                total: 21,
            })
        );
    }

    // Play State
    #[test]
    fn play_state_insurance_event() {
        let state = DealerState::Play(Play {
                cards: vec![5, 6],
                total: 11,
                soft_total: 11,
                ace_count: 0,
        });
        let event = PlayerEvent::Insurance;

        assert_eq!(
            state.transition(event), 
            DealerState::Play(Play {
                cards: vec![5, 6],
                total: 11,
                soft_total: 11,
                ace_count: 0,
            })
        );
    }

    #[test]
    fn play_state_play_event() {
        let state = DealerState::Play(Play {
                cards: vec![5, 6],
                total: 11,
                soft_total: 11,
                ace_count: 0,
        });
        let event = PlayerEvent::Play;

        assert_eq!(
            state.transition(event), 
            DealerState::Play(Play {
                cards: vec![5, 6],
                total: 11,
                soft_total: 11,
                ace_count: 0,
            })
        );
    }

    #[test]
    fn play_state_end_event() {
        let state = DealerState::Play(Play {
                cards: vec![5, 6],
                total: 11,
                soft_total: 11,
                ace_count: 0,
        });
        let event = PlayerEvent::End;

        assert_eq!(
            state.transition(event), 
            DealerState::Play(Play {
                cards: vec![5, 6],
                total: 11,
                soft_total: 11,
                ace_count: 0,
            })
        );
    }

    #[test]
    fn play_state_no_event() {
        let state = DealerState::Play(Play {
                cards: vec![5, 6],
                total: 11,
                soft_total: 11,
                ace_count: 0,
        });
        let event = PlayerEvent::None;

        assert_eq!(
            state.transition(event), 
            DealerState::Play(Play {
                cards: vec![5, 6],
                total: 11,
                soft_total: 11,
                ace_count: 0,
            })
        );
    }

    // End State should only lead to End State
    #[test]
    fn end_state_insurance_event() {
        let state = DealerState::End(End{
                total: 17,
        });
        let event = PlayerEvent::Insurance;

        assert_eq!(
            state.transition(event),
            DealerState::End(End{
                total: 17,
            })
        );
    }

    #[test]
    fn end_state_play_event() {
        let state = DealerState::End(End{
                total: 17,
        });
        let event = PlayerEvent::Play;

        assert_eq!(
            state.transition(event), 
            DealerState::End(End{
                total: 17,
            })
        );
    }

    #[test]
    fn end_state_end_event() {
        let state = DealerState::End(End{
                total: 17,
        });
        let event = PlayerEvent::End;

        assert_eq!(
            state.transition(event), 
            DealerState::End(End{
                total: 17,
            })
        );
    }

    #[test]
    fn end_state_no_event() {
        let state = DealerState::End(End{
                total: 17,
        });
        let event = PlayerEvent::None;

        assert_eq!(
            state.transition(event), 
            DealerState::End(End{
                total: 17,
            })
        );
    }
}