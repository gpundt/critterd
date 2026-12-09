use critterd_pet::critter::critter::Critter;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldType {
    Ocean,
    Forest,
    Desert,
    Farm,
}

pub struct World {
    pub world_type: WorldType,
}

impl World {
    pub fn new(world_type: WorldType) -> Self {
        Self { world_type }
    }
}
