//! Loads the baked `.mesh` files of `content/space/` into Macroquad meshes.
//!
//! Format (little endian): `AMSH`, `u32` version 1, `u32` vertex count, `u32` index count; then
//! the positions (3 × `f32`), the normals (`i8` × 4, last byte padding, scaled by 127), the colours
//! (`u8` × 4, ambient occlusion baked in) and the `u16` triangle indices. Mesh axes: +x is the
//! nose, +y up, +z the right wing.

use std::collections::HashMap;

use macroquad::models::{Mesh, Vertex};
use macroquad::prelude::*;

/// The most vertices one chunk holds: a chunk is one draw-call slice, kept under the buffer
/// capacity the space loop asks Macroquad for.
pub(crate) const CHUNK_VERTICES: usize = 3000;

/// The most indices one chunk holds.
pub(crate) const CHUNK_INDICES: usize = 9000;

const MAGIC: &[u8; 4] = b"AMSH";
const VERSION: u32 = 1;
const HEADER_BYTES: usize = 16;

/// A parsed `.mesh`, still on the CPU.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MeshData {
    pub(crate) positions: Vec<[f32; 3]>,
    pub(crate) normals: Vec<[i8; 3]>,
    pub(crate) colors: Vec<[u8; 4]>,
    pub(crate) indices: Vec<u16>,
}

/// A mesh ready to draw: its chunks and its measures in mesh units.
pub(crate) struct SpaceMesh {
    pub(crate) chunks: Vec<Mesh>,
    /// Distance from the origin to the farthest vertex.
    pub(crate) radius: f32,
    /// Half of the longest side of the bounding box: the radius of a sphere-shaped body.
    pub(crate) body_radius: f32,
}

fn read_u32(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

/// Parses the bytes of a `.mesh`, checking the header, the sizes and that every index points at a
/// vertex of a whole triangle.
pub(crate) fn parse(bytes: &[u8]) -> Result<MeshData, String> {
    if bytes.len() < HEADER_BYTES || &bytes[0..4] != MAGIC {
        return Err("not a .mesh file".to_owned());
    }
    let version = read_u32(bytes, 4);
    if version != VERSION {
        return Err(format!("unsupported .mesh version {version}"));
    }
    let vertices = read_u32(bytes, 8) as usize;
    let indices = read_u32(bytes, 12) as usize;
    let expected = HEADER_BYTES + vertices * (12 + 4 + 4) + indices * 2;
    if bytes.len() != expected {
        return Err(format!(
            ".mesh is {} bytes, its header says {expected}",
            bytes.len()
        ));
    }
    if !indices.is_multiple_of(3) {
        return Err("index count is not a whole number of triangles".to_owned());
    }
    let positions_at = HEADER_BYTES;
    let normals_at = positions_at + vertices * 12;
    let colors_at = normals_at + vertices * 4;
    let indices_at = colors_at + vertices * 4;
    let positions = (0..vertices)
        .map(|v| {
            let at = positions_at + v * 12;
            let float = |k: usize| f32::from_bits(read_u32(bytes, at + k * 4));
            [float(0), float(1), float(2)]
        })
        .collect();
    let normals = (0..vertices)
        .map(|v| {
            let at = normals_at + v * 4;
            [bytes[at] as i8, bytes[at + 1] as i8, bytes[at + 2] as i8]
        })
        .collect();
    let colors = (0..vertices)
        .map(|v| {
            let at = colors_at + v * 4;
            [bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]
        })
        .collect();
    let indices: Vec<u16> = (0..indices)
        .map(|i| {
            let at = indices_at + i * 2;
            u16::from_le_bytes([bytes[at], bytes[at + 1]])
        })
        .collect();
    if indices.iter().any(|&index| usize::from(index) >= vertices) {
        return Err("an index points past the last vertex".to_owned());
    }
    Ok(MeshData {
        positions,
        normals,
        colors,
        indices,
    })
}

fn vertex_of(data: &MeshData, index: usize) -> Vertex {
    let [x, y, z] = data.positions[index];
    let [nx, ny, nz] = data.normals[index];
    Vertex {
        position: vec3(x, y, z),
        uv: Vec2::ZERO,
        color: data.colors[index],
        normal: vec4(
            f32::from(nx) / 127.0,
            f32::from(ny) / 127.0,
            f32::from(nz) / 127.0,
            0.0,
        ),
    }
}

/// Splits `data` into meshes of at most [`CHUNK_VERTICES`] vertices and [`CHUNK_INDICES`] indices,
/// triangle by triangle, so that none outgrows a draw call.
pub(crate) fn chunks(data: &MeshData) -> Vec<Mesh> {
    let mut out = Vec::new();
    let mut vertices: Vec<Vertex> = Vec::new();
    let mut indices: Vec<u16> = Vec::new();
    let mut remap: HashMap<u16, u16> = HashMap::new();
    for triangle in data.indices.as_chunks::<3>().0 {
        let fresh = triangle
            .iter()
            .enumerate()
            .filter(|(k, index)| !remap.contains_key(index) && !triangle[..*k].contains(index))
            .count();
        if vertices.len() + fresh > CHUNK_VERTICES || indices.len() + 3 > CHUNK_INDICES {
            out.push(Mesh {
                vertices: std::mem::take(&mut vertices),
                indices: std::mem::take(&mut indices),
                texture: None,
            });
            remap.clear();
        }
        for &index in triangle {
            let slot = *remap.entry(index).or_insert_with(|| {
                vertices.push(vertex_of(data, usize::from(index)));
                (vertices.len() - 1) as u16
            });
            indices.push(slot);
        }
    }
    if !indices.is_empty() {
        out.push(Mesh {
            vertices,
            indices,
            texture: None,
        });
    }
    out
}

/// The farthest vertex's distance from the origin and half of the longest side of the box.
pub(crate) fn measures(data: &MeshData) -> (f32, f32) {
    let mut radius = 0.0_f32;
    let mut low = [f32::MAX; 3];
    let mut high = [f32::MIN; 3];
    for position in &data.positions {
        radius = radius.max(vec3(position[0], position[1], position[2]).length());
        for axis in 0..3 {
            low[axis] = low[axis].min(position[axis]);
            high[axis] = high[axis].max(position[axis]);
        }
    }
    let longest = (0..3)
        .map(|axis| high[axis] - low[axis])
        .fold(0.0, f32::max);
    (radius, longest / 2.0)
}

/// Builds the drawable mesh of parsed `data`.
pub(crate) fn build(data: &MeshData) -> SpaceMesh {
    let (radius, body_radius) = measures(data);
    SpaceMesh {
        chunks: chunks(data),
        radius,
        body_radius,
    }
}

/// Where a bundled space mesh is fetched from, as the world content does.
#[cfg(target_arch = "wasm32")]
fn mesh_path(name: &str) -> String {
    format!("./content/space/{name}.mesh")
}

/// Where a bundled space mesh is fetched from, as the world content does.
#[cfg(not(target_arch = "wasm32"))]
fn mesh_path(name: &str) -> String {
    crate::app::asset_path(&format!("content/space/{name}.mesh"))
}

/// Fetches and parses `content/space/<name>.mesh`.
pub(crate) async fn load(name: &str) -> Result<SpaceMesh, String> {
    let bytes = macroquad::file::load_file(&mesh_path(name))
        .await
        .map_err(|error| format!("cannot read the {name} mesh: {error}"))?;
    let data = parse(&bytes).map_err(|reason| format!("{name}: {reason}"))?;
    Ok(build(&data))
}

#[cfg(test)]
#[path = "mesh_asset.test.rs"]
mod tests;
