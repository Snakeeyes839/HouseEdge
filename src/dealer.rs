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
    Check(Check),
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
            DealerState::Deal(s)  => s.transition(event),
            DealerState::Check(s) => s.transition(event),
            DealerState::Wait(s)  => s.transition(event),
            DealerState::Play(s)  => s.transition(event),
            DealerState::End(s)   => s.transition(event),
        }
    }

    pub fn print(&self) {
        match self {
            DealerState::Deal(s)  => s.print(),
            DealerState::Check(s) => s.print(),
            DealerState::Wait(s)  => s.print(),
            DealerState::Play(s)  => s.print(),
            DealerState::End(s)   => s.print(),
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
pub struct Check {
    up_card: i32,   // While checking, the game may end before drawing more cards
    hole_card: i32, // So, no need utilizing the Heap with Vec unless necessary
    total: i32,
}

#[derive(Debug, PartialEq)]
pub struct Wait {
    up_card: i32, // While waiting for Player, the game may end before drawing more cards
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
            PlayerEvent::Insurance => DealerState::Check(self.check()),
            PlayerEvent::Play => DealerState::Wait(self.wait()),
            PlayerEvent::End => DealerState::End(self.end()),
            PlayerEvent::None => DealerState::Deal(self),
        }
    }

    fn check(self) -> Check {
        println!("Deal transitioning to Check");

        let event = match self.total {
            21 => DealerEvent::BJ,
            _ => DealerEvent::NoBJ,
        };

        Check {
            up_card: self.up_card,
            hole_card: self.hole_card,
            total: self.total,
        }
    }

    fn wait(self) -> Wait {
        println!("Deal transitioning to Wait");

        Wait {
            up_card: self.up_card,
            hole_card: self.hole_card,
            total: self.total,
        }
    }

    fn end(self) -> End {
        println!("Deal transitioning to End");

        End {
            total: self.total,
        }
    }
}

impl Check {
    fn print(&self) {
        println!("Check {}", self.total);
    }

    fn transition(self, event: PlayerEvent) -> DealerState {
        match event {
            PlayerEvent::Insurance => DealerState::Check(self.check()),
            PlayerEvent::Play => DealerState::Wait(self.wait()),
            PlayerEvent::End => DealerState::End(self.end()),
            PlayerEvent::None => DealerState::Check(self.check()),
        }
    }

    fn check(self) -> Self {
        println!("Check transitioning to Check");

        self
    }

    fn wait(self) -> Wait {
        println!("Check transitioning to Wait");

        Wait {
            up_card: self.up_card,
            hole_card: self.hole_card,
            total: self.total,
        }
    }

    fn end(self) -> End {
        println!("Check transitioning to End");

        End {
            total: self.total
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
            PlayerEvent::End => DealerState::End(self.end()),
            PlayerEvent::None => DealerState::Play(self.play()),
        }
    }

    fn wait(self) -> Self {
        println!("Wait transitioning to Wait");

        self
    }

    fn play(self) -> Play {
        println!("Wait transitioning to Play");
        
        let cards = vec![self.up_card, self.hole_card];
        let hard_total: i32;
        let mut soft_total: i32;
        let mut ace_count = 0;

        if self.up_card == 11 {
            soft_total = 1;
            ace_count = 1;

        } else {
            soft_total = self.up_card;
        }

        if self.hole_card == 11 {
            soft_total += 1;
            ace_count += 1;
        } else {
            soft_total += self.hole_card;
        }

        // We need to restrict the hard total to be below 21 on the first hand
        if ace_count == 2 {
            hard_total = 12;
        } else {
            hard_total = self.up_card + self.hole_card;
        }

        Play {
            cards: cards,
            total: hard_total,
            soft_total: soft_total,
            ace_count: ace_count,
        }  
    }

    fn end(self) -> End {
        println!("Wait transitioning to End");

        End {
            total: self.total
        }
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
            PlayerEvent::End => DealerState::End(self.end()),
            PlayerEvent::None => DealerState::Play(self.play()),
        }
    }

    fn play(self) -> Self {
        println!("Play transitioning to Play");

        self
    }
    
    fn end(self) -> End {
        println!("Play transitioning to End");
        End {
            total: self.total,
        }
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
            DealerState::Check(Check{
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
            DealerState::End(End{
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
            DealerState::Deal(Deal{
                up_card: 11,
                hole_card: 10,
                total: 21,
            })
        );
    }
    
    // Check State
    #[test]
    fn check_state_insurance_event() {
        let state = DealerState::Check(Check{
                up_card: 11,
                hole_card: 10,
                total: 21,
        });
        let event = PlayerEvent::Insurance;

        assert_eq!(
            state.transition(event), 
            DealerState::Check(Check{
                up_card: 11,
                hole_card: 10,
                total: 21,
            })
        );
    }

    #[test]
    fn  check_state_play_event() {
        let state = DealerState::Check(Check{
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
    fn check_state_end_event() {
        let state = DealerState::Check(Check{
                up_card: 11,
                hole_card: 10,
                total: 21,
        });
        let event = PlayerEvent::End;

        assert_eq!(
            state.transition(event), 
            DealerState::End(End{
                total: 21,
            })
        );
    }

    #[test]
    fn check_state_no_event() {
        let state = DealerState::Check(Check{
                up_card: 11,
                hole_card: 10,
                total: 21,
        });
        let event = PlayerEvent::None;

        assert_eq!(
            state.transition(event), 
            DealerState::Check(Check{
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
            DealerState::End(End{
                total: 21,
            })
        );
    }

    #[test]
    fn wait_state_no_event() {
        let state = DealerState::Wait(Wait{
                up_card: 3,
                hole_card: 4,
                total: 7,
        });
        let event = PlayerEvent::None;

        assert_eq!(
            state.transition(event), 
            DealerState::Play(Play {
                cards: vec![3, 4],
                total: 7,
                soft_total: 7,
                ace_count: 0,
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
            DealerState::End(End {
                total: 11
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