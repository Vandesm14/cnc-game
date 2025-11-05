use bevy::math::Vec3;
use bit_vec::BitVec;

pub struct Part {
  dimensions: Vec3,
  stock: BitVec,
}

impl Part {
  pub fn new_cube(size: usize) -> Self {
    Self {
      dimensions: Vec3::splat(size as f32),
      stock: BitVec::from_elem(size.pow(3), true),
    }
  }

  pub fn pos_to_idx(&self, pos: Vec3) -> usize {
    let x = pos.x;
    let y = pos.y * self.dimensions.x;
    let z = pos.z * self.dimensions.x * self.dimensions.y;

    (x + y + z) as usize
  }

  pub fn idx_to_pos(&self, idx: usize) -> Vec3 {
    let x = idx % self.dimensions.x as usize;
    let y = (idx / self.dimensions.x as usize) % self.dimensions.y as usize;
    let z = idx / (self.dimensions.x as usize * self.dimensions.y as usize);

    Vec3::new(x as f32, y as f32, z as f32)
  }

  pub fn make_cut(&mut self, pos: Vec3) {
    let idx = self.pos_to_idx(pos);
    self.stock.set(idx, false);
  }

  pub fn stock(&self) -> &BitVec {
    &self.stock
  }
}
