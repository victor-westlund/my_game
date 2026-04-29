

use macroquad::prelude::*;
use crate::{WINDOW_WIDTH, WINDOW_HEIGHT};
use super::api;

struct Quote {
    text: String,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    is_kanye: bool,
}

impl Quote {
    fn spawn_at_edge(text: String, is_kanye: bool) -> Self {
        let speed = 100.0;
        let cx = WINDOW_WIDTH as f32 / 2.0;
        let cy = WINDOW_HEIGHT as f32 / 2.0;

        let edge = rand::gen_range(0, 4);
        let (x, y) = match edge {
            0 => (rand::gen_range(0.0, WINDOW_WIDTH as f32), 0.0),            // top
            1 => (rand::gen_range(0.0, WINDOW_WIDTH as f32), WINDOW_HEIGHT as f32), // bottom
            2 => (0.0, rand::gen_range(0.0, WINDOW_HEIGHT as f32)),           // left
            _ => (WINDOW_WIDTH as f32, rand::gen_range(0.0, WINDOW_HEIGHT as f32)), // right
        };

        let dx = cx - x;
        let dy = cy - y;
        let len = (dx * dx + dy * dy).sqrt();
        let vx = dx / len * speed;
        let vy = dy / len * speed;

        Self { text, x, y, vx, vy, is_kanye }
    }

    fn update(&mut self) {
        let dt = get_frame_time();
        self.x += self.vx * dt;
        self.y += self.vy * dt;
    }

    fn is_off_screen(&self) -> bool {
        self.x < -200.0 || self.x > WINDOW_WIDTH as f32 + 200.0
            || self.y < -50.0 || self.y > WINDOW_HEIGHT as f32 + 50.0
    }

    fn hits_player(&self, px: f32, py: f32, pradius: f32) -> bool {
        let text_width = self.text.len() as f32 * 10.0;
        let text_height = 20.0;
        let closest_x = px.clamp(self.x, self.x + text_width);
        let closest_y = py.clamp(self.y - text_height, self.y);
        let dx = px - closest_x;
        let dy = py - closest_y;
        dx * dx + dy * dy < pradius * pradius
    }

    fn draw(&self) {
        draw_text(&self.text, self.x, self.y, 20.0, BLACK);
    }
}

const FAKE_QUOTES: &[&str] = &[
    "Be yourself; everyone else is taken",
    "The only way to do great work is to love what you do",
    "In the middle of difficulty lies opportunity",
    "Stay hungry, stay foolish",
    "The future belongs to those who believe",
    "Life is what happens when you're busy making plans",
    "To be or not to be, that is the question",
    "Just do it",
    "Think different",
    "Knowledge is power",
];

struct Particle {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
    color: Color,
}

impl Particle {
    fn burst(x: f32, y: f32) -> Vec<Particle> {
        let colors = [GOLD, YELLOW, ORANGE, WHITE, GREEN, PINK];
        (0..30)
            .map(|_| {
                let angle = rand::gen_range(0.0, std::f32::consts::TAU);
                let speed = rand::gen_range(50.0, 300.0);
                Particle {
                    x,
                    y,
                    vx: angle.cos() * speed,
                    vy: angle.sin() * speed,
                    life: rand::gen_range(0.5, 1.5),
                    color: colors[rand::gen_range(0, colors.len())],
                }
            })
            .collect()
    }

    fn update(&mut self) {
        let dt = get_frame_time();
        self.x += self.vx * dt;
        self.y += self.vy * dt;
        self.life -= dt;
    }

    fn draw(&self) {
        let size = self.life * 4.0;
        draw_rectangle(self.x, self.y, size, size, self.color);
    }
}

pub struct KanyeEmitter {
    quotes: Vec<Quote>,
    particles: Vec<Particle>,
    spawn_timer: f32,
}

impl KanyeEmitter {
    pub fn new() -> Self {
        Self {
            quotes: Vec::new(),
            particles: Vec::new(),
            spawn_timer: 0.0,
        }
    }

    pub fn update(&mut self) {
        self.spawn_timer += get_frame_time();
        if self.spawn_timer >= 3.0 {
            self.spawn_timer = 0.0;

            if rand::gen_range(0, 2) == 0 {
                let text = api::get_quote().unwrap_or_else(|_| "I am a god".to_string());
                self.quotes.push(Quote::spawn_at_edge(text, true));
            } else {
                let text = FAKE_QUOTES[rand::gen_range(0, FAKE_QUOTES.len())].to_string();
                self.quotes.push(Quote::spawn_at_edge(text, false));
            }
        }

        for quote in &mut self.quotes {
            quote.update();
        }

        self.quotes.retain(|q| !q.is_off_screen());

        for particle in &mut self.particles {
            particle.update();
        }
        self.particles.retain(|p| p.life > 0.0);
    }

    pub fn check_collisions(&mut self, px: f32, py: f32, pradius: f32) -> i32 {
        let mut score_delta = 0i32;
        self.quotes.retain(|q| {
            if q.hits_player(px, py, pradius) {
                if q.is_kanye {
                    score_delta += 1;
                } else {
                    score_delta -= 1;
                }
                false
            } else {
                true
            }
        });
        // Spawn confetti for each kanye hit
        if score_delta > 0 {
            self.particles.extend(Particle::burst(px, py));
        }
        score_delta
    }

    pub fn draw(&self) {
        for quote in &self.quotes {
            quote.draw();
        }
        for particle in &self.particles {
            particle.draw();
        }
    }
}