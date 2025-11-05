use bevy::math::{IVec3, UVec3, Vec3};
use bit_vec::BitVec;

pub struct Part {
  dimensions: UVec3,
  stock: BitVec,
}

impl Part {
  pub fn new_cube(size: u32) -> Self {
    Self {
      dimensions: UVec3::splat(size),
      stock: BitVec::from_elem(size.pow(3) as usize, true),
    }
  }

  pub fn pos_to_idx(&self, pos: IVec3) -> Option<i32> {
    let dimensions = self.dimensions.as_ivec3();
    if pos.min_element().is_negative()
      || pos.x >= dimensions.x
      || pos.y >= dimensions.y
      || pos.z >= dimensions.z
    {
      return None;
    }

    let x = pos.x;
    let y = pos.y * dimensions.x;
    let z = pos.z * dimensions.x * dimensions.y;

    Some(x + y + z)
  }

  pub fn idx_to_pos(&self, idx: i32) -> IVec3 {
    let dimensions = self.dimensions.as_ivec3();
    let x = idx % dimensions.x;
    let y = (idx / dimensions.x) % dimensions.y;
    let z = idx / (dimensions.x * dimensions.y);

    IVec3::new(x, y, z)
  }

  pub fn make_cut(&mut self, pos: IVec3) {
    if let Some(idx) = self.pos_to_idx(pos) {
      self.stock.set(idx as usize, false);
    }
  }

  pub fn stock(&self) -> &BitVec {
    &self.stock
  }

  pub fn dimensions(&self) -> UVec3 {
    self.dimensions
  }

  pub fn stock_outline(&self) -> BitVec {
    let mut clone = self.stock.clone();
    for (i, b) in self.stock.iter().enumerate() {
      if !b {
        continue;
      }

      let pos = self.idx_to_pos(i as i32);

      let top = self.pos_to_idx(pos + IVec3::new(0, 1, 0));
      let bottom = self.pos_to_idx(pos + IVec3::new(0, -1, 0));
      let left = self.pos_to_idx(pos + IVec3::new(-1, 0, 0));
      let right = self.pos_to_idx(pos + IVec3::new(1, 0, 0));
      let forward = self.pos_to_idx(pos + IVec3::new(0, 0, 1));
      let backward = self.pos_to_idx(pos + IVec3::new(0, 0, -1));

      let top =
        top.is_some_and(|x| self.stock.get(x as usize).unwrap_or_default());
      let bottom =
        bottom.is_some_and(|x| self.stock.get(x as usize).unwrap_or_default());
      let left =
        left.is_some_and(|x| self.stock.get(x as usize).unwrap_or_default());
      let right =
        right.is_some_and(|x| self.stock.get(x as usize).unwrap_or_default());
      let forward =
        forward.is_some_and(|x| self.stock.get(x as usize).unwrap_or_default());
      let backward = backward
        .is_some_and(|x| self.stock.get(x as usize).unwrap_or_default());

      if top && bottom && left && right && forward && backward {
        clone.set(i, false);
      }
    }

    clone
  }

  pub fn linear_mesher(&self) -> Vec<(Vec3, Vec3)> {
    let mut lines = Vec::new();
    let mut last_pos = IVec3::default();

    for z in 0..=self.dimensions.z {
      for y in 0..=self.dimensions.y {
        let mut last = false;

        for x in 0..=self.dimensions.x {
          let pos = IVec3::new(x as i32, y as i32, z as i32);

          let b = self
            .pos_to_idx(pos)
            .is_some_and(|x| self.stock.get(x as usize).unwrap_or_default());
          if !last && b {
            last = b;
            last_pos = pos;
          } else if !b && last {
            let start = last_pos.as_vec3();
            let end = (pos).as_vec3();

            let distance = end - start;
            let origin = start + distance * 0.5;
            let size = Vec3::new(distance.x, 1.0, 1.0);
            lines.push((origin, size));

            last = b;
            last_pos = pos;
          }
        }
      }
    }

    lines
  }
}
