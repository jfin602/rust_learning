use macroquad::prelude::*;

pub struct Player {
    position: Vec2,
    radius: f32,
}

impl Player {
    pub fn new(position: Vec2) -> Self {
        Self {
            position,
            radius: 20.0,
        }
    }

    pub fn update(&mut self, delta_time: f32) {
        let _ = delta_time;
        let mut direction = Vec2::ZERO;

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
        self.position += direction * 220.0 * delta_time;

        self.position.x = self.position.x.clamp(
            self.radius,
            screen_width() - self.radius
        );

        self.position.y = self.position.y.clamp(
            screen_height()-(screen_height()/2.0) ,
            screen_height() - self.radius
        );
    }

    pub fn draw(&self) {
        draw_circle(self.position.x, self.position.y, self.radius, BLUE);
    }
}
