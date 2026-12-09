mod player;

use macroquad::prelude::*;
use player::Player;

#[macroquad::main("Meteor Dodge")]
async fn main() {
    let mut  player = Player::new(Vec2::new(400.0, 500.0));

    loop {
        let delta_time = get_frame_time();
        clear_background(BLACK);

        player.update(delta_time);
        player.draw();
        
        next_frame().await;
    }
}
