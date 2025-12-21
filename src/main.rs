use legion_ecs_test::*;

use specs::*;
use macroquad::prelude::*;

#[macroquad::main("Specs learning")]
async fn main() {
    let mut world = World::new();
    world.register::<Position>();

    let xd = world.create_entity().with(Position { x: 2.0, y: 50.0 }).build();
}
