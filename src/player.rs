use crate::dealer::DealerEvent;

#[derive(Debug, PartialEq)]
pub enum PlayerEvent {
    Insurance,
    Play,
    End,
    None,
}

#[derive(Debug, PartialEq)]
pub enum PlayerState {
    Wait(Wait),
    Play(Play),
    End(End),
}

impl PlayerState {
    pub fn new(bet: f64, card1: i32, card2: i32) -> PlayerState {
        PlayerState::Wait(Wait::new(bet, card1, card2))
    }
    
    pub fn print(&self) {
        match self {
            PlayerState::Wait(s) => s.print(),
            PlayerState::Play(s) => s.print(),
            PlayerState::End(s)  => s.print(),
        }
    }

    pub fn transition(self, event: DealerEvent) -> Self {
        match self {
            PlayerState::Wait(s) => s.transition(event),
            PlayerState::Play(s) => s.transition(event),
            PlayerState::End(s)  => s.transition(event),
        }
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
    fn new(bet: f64, card1: i32, card2: i32) -> Self {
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

    fn print(&self) {
        println!("Wait {}", self.bet);
    }

    fn transition(self, event: DealerEvent) -> PlayerState {
        match event {
            DealerEvent::BJ        => PlayerState::End(self.end()),
            DealerEvent::NoBJ      => PlayerState::Play(self.play()),
            DealerEvent::Insurance => PlayerState::Wait(self),
            DealerEvent::End       => PlayerState::End(self.end()),
            DealerEvent::None      => PlayerState::Wait(self),
        }
    }

    fn play(self) -> Play {
        println!("Wait transitioning to Play");
        let cards = vec![self.card1, self.card2];

        Play {
            bet: self.bet,
            cards: cards,
            total: self.total,
            soft_total: self.soft_total,
            can_surrender: true,
            ace_count: self.ace_count,
        }
    }

    fn end(self) -> End {
        println!("Wait transitioning to End");
        End {
            bet: self.bet,
            total: self.total,
        }
    }
}

impl Play {
    fn print(&self) {
        println!("Play ${}", self.bet);
    }

    fn transition(self, event: DealerEvent) -> PlayerState {
        match event {
            DealerEvent::End => PlayerState::End(self.end()),
            _                => PlayerState::Play(self),
        }
    }
  
    fn end(self) -> End {
        println!("Play transitioning to End");

        End {
            bet: self.bet,
            total:self.total,
        }
    }
}

impl End {
    fn print(&self) {
        println!("End {}", self.bet);
    }

    fn transition(self, event: DealerEvent) -> PlayerState {
        PlayerState::End(self)
    }
}

#[cfg(test)] 
mod tests {
    use super::*;

    // Wait State
    #[test]
    fn wait_state_bj_event() {
        let state = PlayerState::new(50.0, 5, 9);
        let event = DealerEvent::BJ;

        assert_eq!(
            state.transition(event), 
            PlayerState::End(End{
                bet: 50.0,
                total: 14,
            })
        );
    }

    #[test]
    fn wait_state_no_bj_event() {
        let state = PlayerState::new(50.0, 5, 9);
        let event = DealerEvent::NoBJ;

        assert_eq!(
            state.transition(event), 
            PlayerState::Play(Play{
                bet: 50.0,
                cards: vec![5, 9],
                total: 14,
                soft_total: 14,
                can_surrender: true,
                ace_count: 0,
            })
        );
    }

    #[test]
    fn wait_state_insurance_event() {
        let state = PlayerState::new(50.0, 5, 9);
        let event = DealerEvent::Insurance;

        assert_eq!(
            state.transition(event), 
            PlayerState::Wait(Wait{
                bet: 50.0,
                insurance_bet: 0.0,
                card1: 5,
                card2: 9,
                total: 14,
                soft_total: 14,
                ace_count: 0,
            })
        );
    }

    #[test]
    fn wait_state_end_event() {
        let state = PlayerState::new(50.0, 5, 9);
        let event = DealerEvent::End;

        assert_eq!(
            state.transition(event), 
            PlayerState::End(End{
                bet: 50.0,
                total: 14,
            })
        );
    }
        
    #[test]
    fn wait_state_no_event() {
        let state = PlayerState::new(50.0, 5, 9);
        let event = DealerEvent::None;

        assert_eq!(
            state.transition(event), 
            PlayerState::Wait(Wait{
                bet: 50.0,
                insurance_bet: 0.0,
                card1: 5,
                card2: 9,
                total: 14,
                soft_total: 14,
                ace_count: 0,
            })
        );
    }
    
    // Play State
    #[test]
    fn play_state_bj_event() {
        let state = PlayerState::Play(Play {
                bet: 50.0,
                cards: vec![5, 3, 7],
                total: 15,
                soft_total: 15,
                can_surrender: false,
                ace_count: 0,
        });
        let event = DealerEvent::BJ;

        assert_eq!(
            state.transition(event), 
            PlayerState::Play(Play {
                bet: 50.0,
                cards: vec![5, 3, 7],
                total: 15,
                soft_total: 15,
                can_surrender: false,
                ace_count: 0,
            })
        );
    }

    #[test]
    fn play_state_no_bj_event() {
        let state = PlayerState::Play(Play {
                bet: 50.0,
                cards: vec![5, 3, 7],
                total: 15,
                soft_total: 15,
                can_surrender: false,
                ace_count: 0,
        });
        let event = DealerEvent::NoBJ;

        assert_eq!(
            state.transition(event), 
            PlayerState::Play(Play {
                bet: 50.0,
                cards: vec![5, 3, 7],
                total: 15,
                soft_total: 15,
                can_surrender: false,
                ace_count: 0,
            })
        );
    }

    #[test]
    fn play_state_insurance_event() {
        let state = PlayerState::Play(Play {
                bet: 50.0,
                cards: vec![5, 3, 7],
                total: 15,
                soft_total: 15,
                can_surrender: false,
                ace_count: 0,
        });
        let event = DealerEvent::Insurance;

        assert_eq!(
            state.transition(event), 
            PlayerState::Play(Play {
                bet: 50.0,
                cards: vec![5, 3, 7],
                total: 15,
                soft_total: 15,
                can_surrender: false,
                ace_count: 0,
            })
        );
    }

    #[test]
    fn play_state_end_event() {
        let state = PlayerState::Play(Play {
                bet: 50.0,
                cards: vec![5, 3, 7],
                total: 15,
                soft_total: 15,
                can_surrender: false,
                ace_count: 0,
        });
        let event = DealerEvent::End;

        assert_eq!(
            state.transition(event), 
            PlayerState::End(End {
                bet: 50.0,
                total: 15,
            })
        );
    }

    #[test]
    fn play_state_no_event() {
        let state = PlayerState::Play(Play {
                bet: 50.0,
                cards: vec![5, 3, 7],
                total: 15,
                soft_total: 15,
                can_surrender: false,
                ace_count: 0,
        });
        let event = DealerEvent::None;

        assert_eq!(
            state.transition(event), 
            PlayerState::Play(Play {
                bet: 50.0,
                cards: vec![5, 3, 7],
                total: 15,
                soft_total: 15,
                can_surrender: false,
                ace_count: 0,
            })
        );
    }
    
    // End State
    #[test]
    fn end_state_bj_event() {
        let state = PlayerState::End(End{
                bet: 50.0,
                total: 17,
        });
        let event = DealerEvent::BJ;

        assert_eq!(
            state.transition(event), 
            PlayerState::End(End{
                bet: 50.0,
                total: 17,
            })
        );
    }

    #[test]
    fn end_state_no_bj_event() {
        let state = PlayerState::End(End{
                bet: 50.0,
                total: 17,
        });
        let event = DealerEvent::NoBJ;

        assert_eq!(
            state.transition(event), 
            PlayerState::End(End{
                bet: 50.0,
                total: 17,
            })
        );
    }

    #[test]
    fn end_state_insurance_event() {
        let state = PlayerState::End(End{
                bet: 50.0,
                total: 17,
        });
        let event = DealerEvent::Insurance;

        assert_eq!(
            state.transition(event), 
            PlayerState::End(End{
                bet: 50.0,
                total: 17,
            })
        );
    }

    #[test]
    fn end_state_end_event() {
        let state = PlayerState::End(End{
                bet: 50.0,
                total: 17,
        });
        let event = DealerEvent::End;

        assert_eq!(
            state.transition(event), 
            PlayerState::End(End{
                bet: 50.0,
                total: 17,
            })
        );
    }

    #[test]
    fn end_state_no_event() {
        let state = PlayerState::End(End{
                bet: 50.0,
                total: 17,
        });
        let event = DealerEvent::None;

        assert_eq!(
            state.transition(event), 
            PlayerState::End(End{
                bet: 50.0,
                total: 17,
            })
        );
    }
}