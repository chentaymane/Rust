#[derive(Debug, Clone, PartialEq)]
pub struct Object {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ThrowObject {
    pub init_position: Object,
    pub init_velocity: Object,
    pub actual_position: Object,
    pub actual_velocity: Object,
    pub time: f32,
}

impl ThrowObject {
    pub fn new(init_position: Object, init_velocity: Object) -> Self {
        Self {
            actual_position: init_position.clone(),
            actual_velocity: init_velocity.clone(),
            init_position,
            init_velocity,
            time: 0.0,
        }
    }
}

impl Iterator for ThrowObject {
    type Item = Self;

    fn next(&mut self) -> Option<Self> {
        self.time += 1.0;
        let t = self.time;

        self.actual_position.x = self.init_position.x + self.init_velocity.x * t;
        self.actual_position.y = self.init_position.y + self.init_velocity.y * t - 4.9 * t * t;
        self.actual_velocity.y = self.init_velocity.y - 9.8 * t;

        self.actual_position.y = (self.actual_position.y * 10.0).round() / 10.0;
        self.actual_velocity.y = (self.actual_velocity.y * 10.0).round() / 10.0;

        if self.actual_position.y <= 0.0 {
            return None;
        }

        Some(self.clone())
    }
}