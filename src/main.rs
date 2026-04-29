use macroquad::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

mod kanye;
use kanye::KanyeEmitter;

const WINDOW_WIDTH: i32 = 1200;
const WINDOW_HEIGHT: i32 = 800;

fn window_conf() -> Conf {
    Conf {
        window_title: "BasicShapes".to_owned(),
        window_width: WINDOW_WIDTH,
        window_height: WINDOW_HEIGHT,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new();
    game.run().await;
}

struct Game {
    game_state: GameState,
    controller: Controller,
}

impl Game {
    fn new() -> Self {
        let game_state = GameState::new();
        let mut controller = Controller {
            subscribers: Vec::new(),
        };

        let player_clone = game_state.player.clone();
        controller.subscribe(Box::new(move |keys| {
            player_clone.borrow_mut().movement(keys);
        }));

        Self {
            game_state,
            controller,
        }
    }

    async fn run(&mut self) {
        loop {
            clear_background(RED);

            self.game_state.player.borrow().shape.draw();
            self.controller.update();
            self.game_state.update();
            self.game_state.draw();

            next_frame().await
        }
    }
}

struct Player {
    shape: Shape,
}

impl Player {
    fn new() -> Self {
        Self {
            shape: Shape { x: WINDOW_WIDTH as f32 / 2.0, y: WINDOW_HEIGHT as f32 / 2.0 },
        }
    }

    fn movement(&mut self, keys: Vec<KeyCode>) {
        // Handle player movement based on key presses
        if keys.contains(&KeyCode::W) {
            self.shape.y -= 5.0; // Move up
        }
        if keys.contains(&KeyCode::S) {
            self.shape.y += 5.0; // Move down
        }
        if keys.contains(&KeyCode::A) {
            self.shape.x -= 5.0; // Move left
        }
        if keys.contains(&KeyCode::D) {
            self.shape.x += 5.0; // Move right
        }
    }
}

struct Controller {
    subscribers: Vec<Box<dyn FnMut(Vec<KeyCode>)>>,
}

impl Controller {
    fn subscribe(&mut self, callback: Box<dyn FnMut(Vec<KeyCode>)>) {
        self.subscribers.push(callback);
    }
    fn trigger(&mut self, keys: Vec<KeyCode>) {
        for subscriber in &mut self.subscribers {
            subscriber(keys.clone());
        }
    }

    fn update(&mut self) {
        let keys = get_keys_down().into_iter().collect::<Vec<_>>();
        self.trigger(keys);
    }
}

struct GameState {
    player: Rc<RefCell<Player>>,
    walls: Vec<Wall>,
    wall_spawner: WallSpawner,
    emitter: KanyeEmitter,
    score: i32,
}

impl GameState {
    fn new() -> Self {
        Self {
            player: Rc::new(RefCell::new(Player::new())),
            walls: Vec::new(),
            wall_spawner: WallSpawner::new(),
            emitter: KanyeEmitter::new(),
            score: 0,
        }
    }

    fn update(&mut self) {
        self.wall_spawner.update(&mut self.walls);
        for wall in &mut self.walls {
            wall.update();
        }
        self.emitter.update();

        let player = self.player.borrow();
        self.score += self.emitter.check_collisions(player.shape.x, player.shape.y, 15.0);
    }

    fn draw(&self) {
        for wall in &self.walls {
            wall.draw();
        }
        self.emitter.draw();
        draw_text(&format!("Score: {}", self.score), 10.0, 30.0, 30.0, WHITE);
    }
}

struct WallSpawner {
    timer: f32,
}

impl WallSpawner {
    fn new() -> Self {
        Self { timer: 0.0 }
    }

    fn update(&mut self, walls: &mut Vec<Wall>) {
        self.timer += get_frame_time();
        if self.timer >= 2.0 && false{
            self.timer = 0.0;
            walls.push(Wall {
                x: WINDOW_WIDTH as f32,
                y: rand::gen_range(0.0, WINDOW_HEIGHT as f32),
                width: 50.0,
                height: 200.0,
            });
        }
    }
}

struct Wall {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

impl Wall {
    fn draw(&self) {
        draw_rectangle(self.x, self.y, self.width, self.height, BLUE);
    }
    fn update(&mut self) {
        self.x -= 1.0; // Move the wall to the left
    }
}

struct Shape {
    x: f32,
    y: f32,
}

impl Shape {
    fn stutter(&mut self) {
        self.x += 1.0;
        self.y += 1.0;
    }
    fn draw(&self) {
        draw_circle(self.x, self.y, 15.0, YELLOW);
    }
}
