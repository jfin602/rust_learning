use macroquad::prelude::*;

#[macroquad::main("Meteor Dodge")]
async fn main() {
    let walk_speed: f32 = 120.0;
    let sprint_speed: f32 = 300.0;

    let mut player_position = Vec2::new(400.0, 300.0);

    loop {
        let delta_time = get_frame_time();
        let mut direction = Vec2::ZERO;
        clear_background(BLACK);

        let mut speed = if is_key_down(KeyCode::Space) {
            sprint_speed
        } else {
            walk_speed
        };

        if is_key_down(KeyCode::Right) {
            direction.x += 1.0;
        }

        if is_key_down(KeyCode::Left) {
            direction.x -= 1.0;
        }

        if is_key_down(KeyCode::Up) {
            direction.y -= 1.0;
        }

        if is_key_down(KeyCode::Down) {
            direction.y += 1.0;
        }

        if direction != Vec2::ZERO {
            direction = direction.normalize();
        }

        player_position += direction * speed * delta_time;

        draw_circle(player_position.x, player_position.y, 20.0, BLUE);
        next_frame().await;
    }
}
