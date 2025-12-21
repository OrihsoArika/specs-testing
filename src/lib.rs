use specs::*;

#[derive(Debug, Component)]
#[storage(VecStorage)]
pub struct Position {
    pub x: f32,
    pub y: f32,
}



struct App;
impl<'a> System<'a> for App {
    type SystemData = ();
    fn run(&mut self, data: Self::SystemData) {

    }
}
