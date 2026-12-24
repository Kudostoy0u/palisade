//! What the loading screen says about the game. Data only.
//! Every tip was checked against the rules on 23 December; `source` names the place. Whoever changes a rule there
//! changes the tip here.

/// One tip. `{edit}` and `{jump}` stand for the player's own keys.
pub(crate) struct Tip {
    pub text: &'static str,
    /// Files of the loading pictures it belongs to; empty = any picture.
    pub pictures: &'static [&'static str],
    /// Where the rule stands in the code.
    #[cfg_attr(not(test), allow(dead_code))]
    pub source: &'static str,
}

const fn tip(text: &'static str, pictures: &'static [&'static str], source: &'static str) -> Tip {
    Tip { text, pictures, source }
}

pub(crate) const TIPS: [Tip; 32] = [
    tip("Stand still for a moment: the first shot of a rested rifle lands exactly on the dot.", &["keeper"], "pal_sim weapons.rs spread"),
    tip("Crouching steadies your aim. Jumping ruins it.", &["glasshouses"], "pal_sim weapons.rs crouch_mul, air_spread"),
    tip("Crouched steps are hard to hear. Sprinting gives you away.", &["glasshouses"], "pal_move controller.rs loudness"),
    tip("Sniper bullets drop and need time to arrive. Aim high and ahead.", &["keeper"], "pal_sim weapons.rs SNIPER"),
    tip("A shotgun loses its bite after a few metres. Get close or take another gun.", &["last_wall"], "pal_sim weapons.rs"),
    tip("The pump shotgun loads shell by shell. Reload whenever you have a second.", &[], "pal_sim weapons.rs"),
    tip("An empty gun in a fight? Drawing the pistol is faster than reloading.", &[], "pal_sim weapons.rs"),
    tip("Better rarity means more damage and a quicker reload.", &["finders"], "pal_sim weapons.rs"),
    tip("Rockets tear down walls, but they fly slowly. Listen, then move.", &["last_wall"], "pal_sim weapons.rs"),
    tip("A ramp with a wall in front of it gives you height and cover in the same second.", &["last_wall"], "pal_build"),
    tip("Wood is ready first, metal lasts longest. Brick is in between.", &["last_wall"], "pal_build build_stats"),
    tip("Every piece costs 10 material. You can carry 500 of each kind.", &[], "pal_build, pal_sim inventory.rs"),
    tip("Forts fall when nothing holds them up. Shoot the bottom, not the player.", &["last_wall"], "pal_build graph"),
    tip("Hold the button and keep walking: pieces place themselves one after another.", &[], "pal_input turbo_build"),
    tip("{edit} turns your own wall into a window. Shoot, then close it again.", &["last_wall"], "pal_sim building.rs"),
    tip("Hit the marked spot while harvesting: it counts three times.", &[], "pal_sim combat.rs WEAK_MUL"),
    tip("Trees really fall when you cut them through. Everyone nearby can see it.", &[], "pal_living trees.rs"),
    tip("Salvage lockers hum. If you hear one, it is close.", &["finders"], "pal_audio locker_audible"),
    tip("Supply drops come down inside the next circle and carry two guns.", &[], "pal_sim matchflow.rs, inventory.rs"),
    tip("Fridges, tills and tool bags are quick to search. You will never find a gun in them.", &[], "pal_living search.rs"),
    tip("A leaning stake with a rag marks a buried tin. Three blows with the pickaxe bring it up.", &["finders"], "pal_sandbox stake.rs"),
    tip("Every buried tin holds a gun and a chart to the next one.", &["finders"], "pal_sandbox stake.rs"),
    tip("Small charge cells only take your shield to 50. Save the heavy ones for later.", &[], "pal_sim weapons.rs consumable"),
    tip("Bandages stop at 75 health. A medkit takes you all the way.", &[], "pal_sim weapons.rs consumable"),
    tip("The Squall ignores your shield. Only health counts out there.", &["drowned_street"], "pal_sim matchflow.rs"),
    tip("The Squall starts gently: 1 damage a second. At the end it is 10.", &["drowned_street"], "pal_sim matchflow.rs STORM_PHASES"),
    tip("Your glider opens by itself. Press {jump} to open it earlier.", &["jump"], "pal_move controller.rs AUTO_GLIDE"),
    tip("Two storeys down is safe. Three hurt, and your shield does not help.", &["white_silence"], "pal_move fall_damage"),
    tip("Passengers can shoot, the driver cannot.", &["shortcut"], "pal_vehicle tune.rs arc"),
    tip("When a fuel pump starts ringing, run. You have two and a half seconds.", &["pump"], "pal_sandbox fuel.rs"),
    tip("Cargo lines run both ways, and you have one hand free to shoot.", &["hold_on"], "pal_sandbox line.rs"),
    tip("The brine pans at Glasswort slowly refill your shield.", &["glasshouses"], "pal_sandbox pool.rs"),
];
