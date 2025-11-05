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

    let mut planes = Vec::new();

    // For each Y level, merge lines along the Z axis
    for y in 0..=self.dimensions.y {
      // Group lines by their X extent (position and size)
      // We'll process each unique X configuration separately
      let mut x_configs: Vec<(f32, f32)> = lines
        .iter()
        .filter(|(origin, _)| origin.y == y as f32)
        .map(|(origin, size)| (origin.x, size.x))
        .collect();
      x_configs.sort_by(|a, b| a.partial_cmp(b).unwrap());
      x_configs.dedup();

      // For each unique X configuration, do RLE along Z
      for (x_pos, x_size) in x_configs {
        let mut last = false;
        let mut last_pos = Vec3::default();

        for z in 0..=self.dimensions.z {
          // Check if a line exists at this Z level with the same X config
          let line_exists = lines.iter().any(|(origin, size)| {
            origin.y == y as f32
              && origin.z == z as f32
              && origin.x == x_pos
              && size.x == x_size
          });

          if !last && line_exists {
            // Start of a run
            last = line_exists;
            last_pos = Vec3::new(x_pos, y as f32, z as f32);
          } else if !line_exists && last {
            // End of a run - create a plane
            let start = last_pos;
            let end = Vec3::new(x_pos, y as f32, z as f32);

            let distance = end - start;
            let origin = start + distance * 0.5;
            let size = Vec3::new(x_size, 1.0, distance.z);
            planes.push((origin, size));

            last = line_exists;
            last_pos = Vec3::new(x_pos, y as f32, z as f32);
          }
        }
      }
    }

    // Final step: merge planes along the Y axis
    let mut volumes = Vec::new();

    // Group planes by their X and Z extent (position and size)
    let mut xz_configs: Vec<(f32, f32, f32, f32)> = planes
      .iter()
      .map(|(origin, size)| (origin.x, size.x, origin.z, size.z))
      .collect();
    xz_configs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    xz_configs.dedup();

    // For each unique X-Z configuration, do RLE along Y
    for (x_pos, x_size, z_pos, z_size) in xz_configs {
      let mut last = false;
      let mut last_pos = Vec3::default();

      for y in 0..=self.dimensions.y {
        // Check if a plane exists at this Y level with the same X-Z config
        let plane_exists = planes.iter().any(|(origin, size)| {
          origin.x == x_pos
            && size.x == x_size
            && origin.z == z_pos
            && size.z == z_size
            && origin.y == y as f32
        });

        if !last && plane_exists {
          // Start of a run
          last = plane_exists;
          last_pos = Vec3::new(x_pos, y as f32, z_pos);
        } else if !plane_exists && last {
          // End of a run - create a volume
          let start = last_pos;
          let end = Vec3::new(x_pos, y as f32, z_pos);

          let distance = end - start;
          let origin = start + distance * 0.5;
          let size = Vec3::new(x_size, distance.y, z_size);
          volumes.push((origin, size));

          last = plane_exists;
          last_pos = Vec3::new(x_pos, y as f32, z_pos);
        }
      }
    }

    volumes
  }
}
