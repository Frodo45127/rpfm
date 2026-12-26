//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

use super::*;

//---------------------------------------------------------------------------//
//                            Implementation
//---------------------------------------------------------------------------//

impl Material {
    pub fn read_cloth<R: ReadBytes>(data: &mut R, version: u32) -> Result<Self> {
        let mut mat = Self::read_default(data, version)?;

        // These have a ton of extra data here.
        let links_count = data.read_u32()?;
        mat.cloth_links = Vec::with_capacity(links_count as usize);

        let counts_count = data.read_u32()?;
        mat.cloth_triangle_counts = Vec::with_capacity(counts_count as usize);

        let triangles_count = data.read_u32()?;
        mat.cloth_triangles = Vec::with_capacity(triangles_count as usize);

        for _ in 0..mat.cloth_links.capacity() {
            let mut link = ClothLink::default();

            link.particle_a = data.read_i32()?;
            link.particle_b = data.read_i32()?;
            link.rest_length = data.read_f32()?;

            mat.cloth_links.push(link);
        }

        for _ in 0..mat.cloth_triangle_counts.capacity() {
            let mut count = ClothTriangleCount::default();

            count.count = data.read_i32()?;

            mat.cloth_triangle_counts.push(count);
        }

        for _ in 0..mat.cloth_triangles.capacity() {
            let mut triangle = ClothTriangle::default();

            triangle.index_0 = data.read_i32()?;
            triangle.index_1 = data.read_i32()?;
            triangle.index_2 = data.read_i32()?;

            mat.cloth_triangles.push(triangle);
        }

        Ok(mat)
    }
    pub fn write_cloth<W: WriteBytes>(&self, buffer: &mut W, version: u32) -> Result<()> {
        self.write_default(buffer, version)?;

        buffer.write_i32(self.cloth_links.len() as i32)?;
        buffer.write_i32(self.cloth_triangle_counts.len() as i32)?;
        buffer.write_i32(self.cloth_triangles.len() as i32)?;

        for link in self.cloth_links() {
            buffer.write_i32(link.particle_a)?;
            buffer.write_i32(link.particle_b)?;
            buffer.write_f32(link.rest_length)?;
        }

        for count in self.cloth_triangle_counts() {
            buffer.write_i32(count.count)?;
        }

        for triangle in self.cloth_triangles() {
            buffer.write_i32(triangle.index_0)?;
            buffer.write_i32(triangle.index_1)?;
            buffer.write_i32(triangle.index_2)?;
        }

        Ok(())
    }
}
