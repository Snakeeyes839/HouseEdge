# HouseEdge
HouseEdge is a blackjack simulator that calculates the house edge based on varying casino rules, playing conditions, and card counting index deviations

## Goal
My main objective was to create a blackjack simulation that utilized state machines in Rust, while also utilizing the stack as much as possible, while keeping heap use to a minimum. The program is to run a large number of hands of blackjack to calculate the statistical house edge using rules that are defined for the specific simulation instance. Concurrency and Parallelizism will eventually be implemented to shorten the simulation time for the user.

## States
The two states that in play for the simulation are the Dealer State and the Player State. As the names suggest these are the states of the blackjack dealer and player and that will produce events that drive each other into new states. The dealer will produce events that change the players state and the player with produce events that will drive the dealers states. The end states of each will determine when a round is complete and will produce the results required for calculating the house edge 