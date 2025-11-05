use bevy::math::{IVec3, UVec3, Vec3};
use bit_vec::BitVec;
use std::collections::HashMap;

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

    // Step 2: Merge lines into planes along the Z axis
    // Group lines by (y, x_pos, x_size) - lines with the same key can potentially merge
    let mut line_groups: HashMap<(u32, u32, u32), Vec<u32>> = HashMap::new();
    for (origin, size) in &lines {
      let key = (origin.y.to_bits(), origin.x.to_bits(), size.x.to_bits());
      let z = origin.z.to_bits();
      line_groups.entry(key).or_default().push(z);
    }

    let mut planes = Vec::new();
    for ((y_bits, x_pos_bits, x_size_bits), mut z_values) in line_groups {
      let y = f32::from_bits(y_bits);
      let x_pos = f32::from_bits(x_pos_bits);
      let x_size = f32::from_bits(x_size_bits);

      // Sort Z values to process in order
      z_values.sort_unstable();

      // RLE along Z: merge consecutive Z values
      let mut i = 0;
      while i < z_values.len() {
        let start_z = f32::from_bits(z_values[i]);
        let mut end_z = start_z;

        // Find consecutive Z values (incrementing by 1.0)
        while i + 1 < z_values.len() {
          let next_z = f32::from_bits(z_values[i + 1]);
          if next_z == end_z + 1.0 {
            end_z = next_z;
            i += 1;
          } else {
            break;
          }
        }

        // Create a plane from start_z to end_z + 1
        let plane_start = Vec3::new(x_pos, y, start_z);
        let plane_end = Vec3::new(x_pos, y, end_z + 1.0);
        let distance = plane_end - plane_start;
        let origin = plane_start + distance * 0.5;
        let size = Vec3::new(x_size, 1.0, distance.z);
        planes.push((origin, size));

        i += 1;
      }
    }

    // Step 3: Merge planes into volumes along the Y axis
    // Group planes by (x_pos, x_size, z_pos, z_size) - planes with the same key can potentially merge
    let mut plane_groups: HashMap<(u32, u32, u32, u32), Vec<u32>> =
      HashMap::new();
    for (origin, size) in &planes {
      let key = (
        origin.x.to_bits(),
        size.x.to_bits(),
        origin.z.to_bits(),
        size.z.to_bits(),
      );
      let y = origin.y.to_bits();
      plane_groups.entry(key).or_default().push(y);
    }

    let mut volumes = Vec::new();
    for ((x_pos_bits, x_size_bits, z_pos_bits, z_size_bits), mut y_values) in
      plane_groups
    {
      let x_pos = f32::from_bits(x_pos_bits);
      let x_size = f32::from_bits(x_size_bits);
      let z_pos = f32::from_bits(z_pos_bits);
      let z_size = f32::from_bits(z_size_bits);

      // Sort Y values to process in order
      y_values.sort_unstable();

      // RLE along Y: merge consecutive Y values
      let mut i = 0;
      while i < y_values.len() {
        let start_y = f32::from_bits(y_values[i]);
        let mut end_y = start_y;

        // Find consecutive Y values (incrementing by 1.0)
        while i + 1 < y_values.len() {
          let next_y = f32::from_bits(y_values[i + 1]);
          if next_y == end_y + 1.0 {
            end_y = next_y;
            i += 1;
          } else {
            break;
          }
        }

        // Create a volume from start_y to end_y + 1
        let volume_start = Vec3::new(x_pos, start_y, z_pos);
        let volume_end = Vec3::new(x_pos, end_y + 1.0, z_pos);
        let distance = volume_end - volume_start;
        let origin = volume_start + distance * 0.5;
        let size = Vec3::new(x_size, distance.y, z_size);
        volumes.push((origin, size));

        i += 1;
      }
    }

    volumes
  }
}
