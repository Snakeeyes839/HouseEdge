# HouseEdge
HouseEdge is a blackjack simulator that calculates the house edge based on varying casino rules, playing conditions, and card counting index deviations

## Goal
My main objective was to create a blackjack simulation that utilized state machines in Rust, while also utilizing the stack as much as possible, while keeping heap use to a minimum. The program is to run a large number of hands of blackjack to calculate the statistical house edge using rules that are defined for the specific simulation instance. Concurrency and Parallelizism will eventually be implemented to shorten the simulation time for the user.