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

/// Rope materials (Rope and RopeV5, the engine's `RS_ROPE_V6` and `RS_ROPE_V5`): the default material, then the rope's header
/// (`ROPE_HEADER_V6`, 28 bytes; `ROPE_HEADER_V5` has no low point index, 24), its nodes (20 bytes each) and the links between them.
///
/// There's one link fewer than nodes, and the file doesn't store their count.
impl Material {
    pub fn read_rope<R: ReadBytes>(data: &mut R, version: u32, mtype: MaterialType) -> Result<Self> {
        let mut material = Self::read_default(data, version)?;

        let node_count = data.read_u32()?;
        let rope = &mut material.rope;
        rope.first_connection = data.read_i32()?;
        rope.first_mesh_index = data.read_i32()?;
        rope.last_connection = data.read_i32()?;
        rope.last_mesh_index = data.read_i32()?;
        rope.radius = data.read_f32()?;
        if mtype != MaterialType::RopeV5 {
            rope.low_point_index = data.read_u32()?;
        }

        rope.nodes = Vec::with_capacity(node_count as usize);
        for _ in 0..node_count {
            rope.nodes.push(RopeNode {
                position: Vector3::new(data.read_f32()?, data.read_f32()?, data.read_f32()?),
                weight: data.read_f32()?,
                texture_v: data.read_f32()?,
            });
        }

        let link_count = node_count.saturating_sub(1);
        rope.links = Vec::with_capacity(link_count as usize);
        for _ in 0..link_count {
            rope.links.push(RopeLink {
                node_a: data.read_u32()?,
                node_b: data.read_u32()?,
                length: data.read_f32()?,
            });
        }

        Ok(material)
    }

    pub fn write_rope<W: WriteBytes>(&self, buffer: &mut W, version: u32, mtype: MaterialType) -> Result<()> {
        let rope = &self.rope;
        if rope.links.len() != rope.nodes.len().saturating_sub(1) {
            return Err(RLibError::EncodingRigidModelRopeLinkCountMismatch(rope.nodes.len(), rope.links.len()));
        }

        self.write_default(buffer, version)?;

        buffer.write_u32(rope.nodes.len() as u32)?;
        buffer.write_i32(rope.first_connection)?;
        buffer.write_i32(rope.first_mesh_index)?;
        buffer.write_i32(rope.last_connection)?;
        buffer.write_i32(rope.last_mesh_index)?;
        buffer.write_f32(rope.radius)?;
        if mtype != MaterialType::RopeV5 {
            buffer.write_u32(rope.low_point_index)?;
        }

        for node in &rope.nodes {
            buffer.write_f32(node.position.x)?;
            buffer.write_f32(node.position.y)?;
            buffer.write_f32(node.position.z)?;
            buffer.write_f32(node.weight)?;
            buffer.write_f32(node.texture_v)?;
        }

        for link in &rope.links {
            buffer.write_u32(link.node_a)?;
            buffer.write_u32(link.node_b)?;
            buffer.write_f32(link.length)?;
        }

        Ok(())
    }
}
