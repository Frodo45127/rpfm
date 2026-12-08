//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

use crate::error::Result;
use crate::binary::{ReadBytes, WriteBytes};

use super::*;

//---------------------------------------------------------------------------//
//                       Implementation of Cs2Parsed
//---------------------------------------------------------------------------//

impl Cs2Parsed {

    pub(crate) fn read_v21<R: ReadBytes>(&mut self, data: &mut R) -> Result<()> {
        self.ui_flag.name = data.read_sized_string_u8()?;
        self.ui_flag.transform = Transform4x4::decode(data, &None)?;

        self.int_1 = data.read_i32()?;

        // Pieces
        for _ in 0..data.read_u32()? {
            let mut piece = Piece::default();

            // Tech node.
            piece.name = data.read_sized_string_u8()?;
            piece.node_name = data.read_sized_string_u8()?;
            piece.node_transform = Transform4x4::decode(data, &None)?;
            piece.int_3 = data.read_i32()?;
            piece.int_4 = data.read_i32()?;

            for _ in 0..data.read_u32()? {
                let mut destruct = Destruct::default();
                destruct.name = data.read_sized_string_u16()?;
                destruct.index = data.read_u32()?;

                // Collision outlines?
                for _ in 0..data.read_u32()? {
                    destruct.collision_outlines.push(CollisionOutline {
                        name: data.read_sized_string_u16()?,
                        vertices: Outline3d::decode(data, &None)?,
                        uk_1: data.read_u32()?,
                    });
                }

                // Pipes.
                for _ in 0..data.read_u32()? {
                    destruct.pipes.push(Pipe {
                        name: data.read_sized_string_u16()?,
                        line: Outline3d::decode(data, &None)?,
                        line_type: PipeType::try_from(data.read_i32()?)?,
                    });

                }

                // The footprint rings (drawn as an orange line in Terry).
                for _ in 0..data.read_u32()? {
                    let mut corners = vec![];
                    for _ in 0..data.read_u32()? {
                        corners.push(FootprintCorner {
                            vertex: Point2d::decode(data, &None)?,
                            vertex_type: data.read_u32()?,
                        });
                    }

                    destruct.footprints.push(corners);
                }

                // Platforms.
                for _ in 0..data.read_u32()? {
                    destruct.platforms.push(Platform {
                        normal: Point3d::decode(data, &None)?,
                        vertices: Outline3d::decode(data, &None)?,
                        no_teleport: data.read_bool()?,
                        is_ground: data.read_bool()?,
                        disabled: data.read_bool()?,
                    });
                }

                destruct.hit_points_threshold = data.read_u8()? as i32;

                destruct.extents = Cube::decode(data, &None)?;

                destruct.cannon_emitters = data.read_i32()?;

                for _ in 0..data.read_u32()? {
                    destruct.arrow_emitters.push(ProjectileEmitter {
                        name: data.read_sized_string_u8()?,
                        transform: Transform4x4::decode(data, &None)?,
                    });
                }

                destruct.docking_points = data.read_i32()?;

                for _ in 0..data.read_u32()? {
                    destruct.soft_collisions.push(SoftCollisions {
                        name: data.read_sized_string_u16()?,
                        transform: Transform4x4::decode(data, &None)?,
                        matrix_node_index: data.read_i16()?,
                        radius_height: Point2d::decode(data, &None)?,
                    });
                }

                destruct.uk_7 = data.read_i32()?;

                // Destructible pillars.
                for _ in 0..data.read_u32()? {
                    destruct.file_refs.push(FileRef {
                        key: data.read_sized_string_u8()?,
                        name: data.read_sized_string_u8()?,
                        transform: Transform4x4::decode(data, &None)?,
                        matrix_node_index: data.read_i16()?
                    });
                }

                // EF lines.
                for _ in 0..data.read_u32()? {
                    destruct.ef_lines.push(EFLine {
                        name: data.read_sized_string_u16()?,
                        action: EFLineType::try_from(data.read_i32()?)?,
                        start: Point3d::decode(data, &None)?,
                        end: Point3d::decode(data, &None)?,
                        direction: Point3d::decode(data, &None)?,
                        platform_id: data.read_u32()?
                    });
                }

                // Docking lines.
                for _ in 0..data.read_u32()? {
                    destruct.docking_lines.push(DockingLine {
                        key: data.read_sized_string_u16()?,
                        start: Point2d::decode(data, &None)?,
                        end: Point2d::decode(data, &None)?,
                        direction: Point2d::decode(data, &None)?,
                    });
                }

                destruct.f_1 = data.read_f32()?;

                for _ in 0..data.read_u32()? {
                    destruct.incendiary_points_1.push(Vfx {
                        key: data.read_sized_string_u8()?,
                        matrix_1: Transform4x4::decode(data, &None)?,
                    });
                }

                for _ in 0..data.read_u32()? {
                    destruct.incendiary_points_2.push(Vfx {
                        key: data.read_sized_string_u8()?,
                        matrix_1: Transform4x4::decode(data, &None)?,
                    });
                }

                for _ in 0..data.read_u32()? {
                    let mut vec = vec![];
                    for _ in 0..data.read_u32()? {
                        vec.push(data.read_i16()?);
                    }
                    destruct.influence_map_1.push(vec);
                }

                for _ in 0..data.read_u32()? {
                    let mut vec = vec![];
                    for _ in 0..data.read_u32()? {
                        vec.push(data.read_i16()?);
                    }
                    destruct.influence_map_2.push(vec.clone());
                }

                piece.destructs.push(destruct);
            }

            piece.f_6 = data.read_f32()?;

            self.pieces.push(piece);
        }

        Ok(())
    }

    pub(crate) fn write_v21<W: WriteBytes>(&mut self, buffer: &mut W) -> Result<()> {
        buffer.write_sized_string_u8(&self.ui_flag.name)?;
        self.ui_flag.transform.encode(buffer, &None)?;

        buffer.write_i32(self.int_1)?;
        buffer.write_u32(self.pieces.len() as u32)?;
        for piece in &mut self.pieces {
            buffer.write_sized_string_u8(&piece.name)?;
            buffer.write_sized_string_u8(&piece.node_name)?;

            piece.node_transform.encode(buffer, &None)?;

            buffer.write_i32(piece.int_3)?;
            buffer.write_i32(piece.int_4)?;
            buffer.write_u32(piece.destructs.len() as u32)?;
            for destruct in &mut piece.destructs {
                buffer.write_sized_string_u16(&destruct.name)?;
                buffer.write_u32(destruct.index)?;

                buffer.write_u32(destruct.collision_outlines.len() as u32)?;
                for outline in &mut destruct.collision_outlines {
                    buffer.write_sized_string_u16(&outline.name)?;
                    outline.vertices.encode(buffer, &None)?;
                    buffer.write_u32(outline.uk_1)?;
                }

                buffer.write_u32(destruct.pipes.len() as u32)?;
                for pipe in &mut destruct.pipes {
                    buffer.write_sized_string_u16(&pipe.name)?;
                    pipe.line.encode(buffer, &None)?;
                    buffer.write_i32(pipe.line_type.into())?;
                }

                buffer.write_u32(destruct.footprints.len() as u32)?;
                for footprint in &mut destruct.footprints {

                    buffer.write_u32(footprint.len() as u32)?;
                    for corner in footprint {
                        corner.vertex.encode(buffer, &None)?;
                        buffer.write_u32(corner.vertex_type)?;
                    }
                }

                buffer.write_u32(destruct.platforms.len() as u32)?;
                for platform in &mut destruct.platforms {
                    platform.normal.encode(buffer, &None)?;
                    platform.vertices.encode(buffer, &None)?;

                    buffer.write_bool(platform.no_teleport)?;
                    buffer.write_bool(platform.is_ground)?;
                    buffer.write_bool(platform.disabled)?;
                }

                buffer.write_u8(destruct.hit_points_threshold as u8)?;
                destruct.extents.encode(buffer, &None)?;
                buffer.write_i32(destruct.cannon_emitters)?;

                buffer.write_u32(destruct.arrow_emitters.len() as u32)?;
                for emitter in &mut destruct.arrow_emitters {
                    buffer.write_sized_string_u8(&emitter.name)?;
                    emitter.transform.encode(buffer, &None)?;
                }

                buffer.write_i32(destruct.docking_points)?;

                buffer.write_u32(destruct.soft_collisions.len() as u32)?;
                for soft_collision in &mut destruct.soft_collisions {
                    buffer.write_sized_string_u16(&soft_collision.name)?;
                    soft_collision.transform.encode(buffer, &None)?;
                    buffer.write_i16(soft_collision.matrix_node_index)?;
                    soft_collision.radius_height.encode(buffer, &None)?;
                }

                buffer.write_i32(destruct.uk_7)?;

                buffer.write_u32(destruct.file_refs.len() as u32)?;
                for file_ref in &mut destruct.file_refs {
                    buffer.write_sized_string_u8(&file_ref.key)?;
                    buffer.write_sized_string_u8(&file_ref.name)?;

                    file_ref.transform.encode(buffer, &None)?;
                    buffer.write_i16(file_ref.matrix_node_index)?;
                }

                buffer.write_u32(destruct.ef_lines.len() as u32)?;
                for ef_line in &mut destruct.ef_lines {
                    buffer.write_sized_string_u16(&ef_line.name)?;
                    buffer.write_i32(ef_line.action.into())?;
                    ef_line.start.encode(buffer, &None)?;
                    ef_line.end.encode(buffer, &None)?;
                    ef_line.direction.encode(buffer, &None)?;
                    buffer.write_u32(ef_line.platform_id)?;
                }

                buffer.write_u32(destruct.docking_lines.len() as u32)?;
                for docking_line in &mut destruct.docking_lines {
                    buffer.write_sized_string_u16(&docking_line.key)?;
                    docking_line.start.encode(buffer, &None)?;
                    docking_line.end.encode(buffer, &None)?;
                    docking_line.direction.encode(buffer, &None)?;
                }

                buffer.write_f32(destruct.f_1)?;

                buffer.write_u32(destruct.incendiary_points_1.len() as u32)?;
                for vfx in &mut destruct.incendiary_points_1 {
                    buffer.write_sized_string_u8(&vfx.key)?;
                    vfx.matrix_1.encode(buffer, &None)?;
                }

                buffer.write_u32(destruct.incendiary_points_2.len() as u32)?;
                for vfx in &mut destruct.incendiary_points_2 {
                    buffer.write_sized_string_u8(&vfx.key)?;
                    vfx.matrix_1.encode(buffer, &None)?;
                }

                buffer.write_u32(destruct.influence_map_1.len() as u32)?;
                for triangles in &destruct.influence_map_1 {
                    buffer.write_u32(triangles.len() as u32)?;
                    for triangle in triangles {
                        buffer.write_i16(*triangle)?;
                    }
                }

                buffer.write_u32(destruct.influence_map_2.len() as u32)?;
                for bin_data in &destruct.influence_map_2 {
                    buffer.write_u32(bin_data.len() as u32)?;
                    for bin_data in bin_data {
                        buffer.write_i16(*bin_data)?;
                    }
                }
            }

            buffer.write_f32(piece.f_6)?;
        }

        Ok(())
    }
}
