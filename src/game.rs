//! Handles the game's turn loop.
//!
//! This module is the only place that knows the order that things will happen.

// Make sure to include the required files
// Brining in setup.rs (Part 1s file)
use crate::setup;
// travel.rs (part 3 file)
use crate::travel;
// Adding GameOver and GameState
use crate::types::{GameOver, GameState};

// One full turn. Any `Err` ends the game.
// Here im borrowing the GameState with mut, it will return OK(()) if the turn went fine or will give you a gameover err if the game needs to end
fn play_turn(state: &mut GameState) -> Result<(), GameOver> {
    // Apply doctors bill if needed
// This calls the doctors bill function, and if you can't afford it, it will stop the turn and give a gameover
    setup::apply_doctor_bill(state)?;
    // Print the current status
    // Clean up the state (set everything to 0 if negative)
// This calls for my print status function which sets everything to 0 if negative and prints the table and low food war>
    setup::print_status_table(state);

    // Get the new turn choice, then run that choice


    // Get the new eating level
    travel::choose_eating_level(state)?;

    // Calculate mileage for this turn
    travel::calculate_daily_mileage(state);

    // Handle the rider encounter possibility
    if let Some(looks) = travel::rider_encounter_roll(state.mileage) {
	travel::resolve_rider_encounter(state, looks)?;
    }

    // Check for random event and apply event if needed


    // Cross the mountains


    Ok(())
}

// Plays one whole game.
pub fn run() {
    // Needs to show the instructions, get the shooting skill,
    // starting purchases, then the game loop, running each turn
// This asks the player for their shooting skill level
    let skill = setup::get_shooting_skill_level();
// Sets up purchases and the resources you will use
    let mut state = setup::purchase_supplies(skill);
    // It should run a new turn until either a game over is encountered, or mileage has reached 2040


    // LOOP
    //    IF Err(cause) <-- play_turn(REF MUT state) THEN
    //        resolve_ending(REF state, cause)
    //        RETURN
    //    IF state.milage GREATER OR EQUAL TO 2040 THEN
    //        arrive_at_oregon_city(REF MUT state)
    //    IF Err(cause) <-- advance_turn_date(REF MUT state) THEN
    //        resolve_ending(REF state, cause)
    //        RETURN
    loop {
	if let Err(cause) = play_turn(&mut state) {
	    //Part 4s work
	    println!("GAME OVER: {:?}", cause); //This will print the GameOver Err that made the game over until the ending part is coded
	    return;
	}

	if state.mileage >= 2040.0 {
	    //Part 4s work
	    println!("YOU MADE IT TO OREGON CITY"); // Just displays you made it to Oregon City for now until part 4s part is implemented
	    return;
	}
	// This will advance the turn's date and will give a game over if you go to 20 turns
	if let Err(cause) = setup::advance_turn_date(&mut state) {
	    // Part 4s work
	    println!("GAME OVER: {:?}", cause); //This will again just show why it ended until part 4s code is added
	    return;
	}
    }
}







}
