//! The projective-geometry shader bodies: the plane/point subset of `Cl(3,0,1)` as a `V4` and a scalar.
//!
//! The packing is the one `structure::pga`'s constructors produce, read as coordinates rather than blades:
//! a plane `(a, b, c, d)` is the `V4` of its coefficients and a point is the `V4` of its homogeneous
//! coordinates `(x, y, z, w)`. In that packing the dual of a plane is the identity on the coordinates and the
//! dual of a point is their negation — so the whole point/plane subset lowers to dot products and one sign.
//!
//! A `V4` carries four coefficients, so it covers points, planes and scalars. A line has six and is not in this
//! subset yet; the graded rows that stay inside four coefficients are the ones with a spelling here.
//!
//! The Rust bodies are the shader bodies. `#[glsl]` reads each one and emits the definition, the node row and the
//! inventory submission; `#[wgsl]` does the same for WGSL.
use crate::gl::{V4, vec4};
use maph_macros::{cuda, glsl, metal, wgsl};

use crate::ir::{
    BlenderNode, CudaNode, MetalNode, Operation, ShaderNode, ToBlenderNode, ToCudaNode,
    ToMetalNode, ToShaderNode, ToWgslNode, WgslNode,
};

/// Pack four coordinates into a `V4`: a plane's `(a, b, c, d)` or a point's `(x, y, z, w)`.
#[glsl]
#[cuda]
#[wgsl]
#[metal]
pub fn pga_coords(a: f32, b: f32, c: f32, d: f32) -> V4 {
    vec4(a, b, c, d)
}

/// The side of the plane `(a, b, c, d)` at the point `(x, y, z, w)`: `a x + b y + c z + d w`.
#[glsl(domain = "planes as (a,b,c,d), points as homogeneous (x,y,z,w)")]
#[cuda(domain = "planes as (a,b,c,d), points as homogeneous (x,y,z,w)")]
#[wgsl(domain = "planes as (a,b,c,d), points as homogeneous (x,y,z,w)")]
#[metal(domain = "planes as (a,b,c,d), points as homogeneous (x,y,z,w)")]
pub fn pga_side(wall: V4, at: V4) -> f32 {
    wall.x * at.x + wall.y * at.y + wall.z * at.z + wall.w * at.w
}

/// The normals' dot product of two planes: `a a' + b b' + c c'`.
#[glsl]
#[cuda]
#[wgsl]
#[metal]
pub fn pga_inner(left: V4, right: V4) -> f32 {
    left.x * right.x + left.y * right.y + left.z * right.z
}

/// The dual of a plane, as a homogeneous point: the same four coordinates.
#[glsl]
#[cuda]
#[wgsl]
#[metal]
pub fn pga_dual_to_point(plane: V4) -> V4 {
    vec4(plane.x, plane.y, plane.z, plane.w)
}

/// The dual of a homogeneous point, as a plane: the coordinates negated.
#[glsl]
#[cuda]
#[wgsl]
#[metal]
pub fn pga_dual_to_plane(at: V4) -> V4 {
    vec4(-at.x, -at.y, -at.z, -at.w)
}

/// The point constructor, `PGA3/point`.
pub struct PgaPoint;

impl Operation for PgaPoint {
    const ALGEBRA: &'static str = "PGA3";
    const NAME: &'static str = "point";
}

impl ToShaderNode for PgaPoint {
    const NODE: ShaderNode = ShaderNode {
        name: "pga_coords",
        node: None,
        root: &GLSL_PGA_COORDS,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToWgslNode for PgaPoint {
    const NODE: WgslNode = WgslNode {
        name: "pga_coords",
        node: None,
        root: &WGSL_PGA_COORDS,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToBlenderNode for PgaPoint {
    const NODE: BlenderNode = BlenderNode::Group("maph.pga_coords");
}

/// The plane constructor, `PGA3/plane`.
pub struct PgaPlane;

impl Operation for PgaPlane {
    const ALGEBRA: &'static str = "PGA3";
    const NAME: &'static str = "plane";
}

impl ToShaderNode for PgaPlane {
    const NODE: ShaderNode = ShaderNode {
        name: "pga_coords",
        node: None,
        root: &GLSL_PGA_COORDS,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToWgslNode for PgaPlane {
    const NODE: WgslNode = WgslNode {
        name: "pga_coords",
        node: None,
        root: &WGSL_PGA_COORDS,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToBlenderNode for PgaPlane {
    const NODE: BlenderNode = BlenderNode::Group("maph.pga_coords");
}

/// The side, `PGA3/wedge` with output `PGA3:ss` (plane wedge point).
pub struct PgaSide;

impl Operation for PgaSide {
    const ALGEBRA: &'static str = "PGA3";
    const NAME: &'static str = "wedge";
}

impl ToShaderNode for PgaSide {
    const NODE: ShaderNode = ShaderNode {
        name: "pga_side",
        node: None,
        root: &GLSL_PGA_SIDE,
        domain: Some("planes as (a,b,c,d), points as homogeneous (x,y,z,w)"),
        error: None,
        field: None,
        signature: None,
    };
}

impl ToWgslNode for PgaSide {
    const NODE: WgslNode = WgslNode {
        name: "pga_side",
        node: None,
        root: &WGSL_PGA_SIDE,
        domain: Some("planes as (a,b,c,d), points as homogeneous (x,y,z,w)"),
        error: None,
        field: None,
        signature: None,
    };
}

impl ToBlenderNode for PgaSide {
    const NODE: BlenderNode = BlenderNode::Group("maph.pga_side");
}

/// The planes' inner product, `PGA3/inner` on `PGA3:v`.
pub struct PgaInner;

impl Operation for PgaInner {
    const ALGEBRA: &'static str = "PGA3";
    const NAME: &'static str = "inner";
}

impl ToShaderNode for PgaInner {
    const NODE: ShaderNode = ShaderNode {
        name: "pga_inner",
        node: None,
        root: &GLSL_PGA_INNER,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToWgslNode for PgaInner {
    const NODE: WgslNode = WgslNode {
        name: "pga_inner",
        node: None,
        root: &WGSL_PGA_INNER,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToBlenderNode for PgaInner {
    const NODE: BlenderNode = BlenderNode::Group("maph.pga_inner");
}

/// The dual of a plane, `PGA3/dual` with output `PGA3:t`.
pub struct PgaDualToPoint;

impl Operation for PgaDualToPoint {
    const ALGEBRA: &'static str = "PGA3";
    const NAME: &'static str = "dual";
}

impl ToShaderNode for PgaDualToPoint {
    const NODE: ShaderNode = ShaderNode {
        name: "pga_dual_to_point",
        node: None,
        root: &GLSL_PGA_DUAL_TO_POINT,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToWgslNode for PgaDualToPoint {
    const NODE: WgslNode = WgslNode {
        name: "pga_dual_to_point",
        node: None,
        root: &WGSL_PGA_DUAL_TO_POINT,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToBlenderNode for PgaDualToPoint {
    const NODE: BlenderNode = BlenderNode::Group("maph.pga_dual_to_point");
}

/// The dual of a point, `PGA3/dual` with output `PGA3:v`.
pub struct PgaDualToPlane;

impl Operation for PgaDualToPlane {
    const ALGEBRA: &'static str = "PGA3";
    const NAME: &'static str = "dual";
}

impl ToShaderNode for PgaDualToPlane {
    const NODE: ShaderNode = ShaderNode {
        name: "pga_dual_to_plane",
        node: None,
        root: &GLSL_PGA_DUAL_TO_PLANE,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToWgslNode for PgaDualToPlane {
    const NODE: WgslNode = WgslNode {
        name: "pga_dual_to_plane",
        node: None,
        root: &WGSL_PGA_DUAL_TO_PLANE,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToBlenderNode for PgaDualToPlane {
    const NODE: BlenderNode = BlenderNode::Group("maph.pga_dual_to_plane");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gl::vec4;

    #[test]
    fn the_side_is_the_plane_equation() {
        let wall = vec4(1.0, 2.0, 3.0, 4.0);
        let at = vec4(1.0, 0.0, 1.0, 1.0);
        assert_eq!(pga_side(wall, at), 8.0);
    }

    #[test]
    fn the_dual_is_the_identity_and_the_negation_in_coordinates() {
        let plane = vec4(2.0, -3.0, 5.0, -7.0);
        let point = pga_dual_to_point(plane);
        assert_eq!((point.x, point.y, point.z, point.w), (2.0, -3.0, 5.0, -7.0));
        let back = pga_dual_to_plane(point);
        assert_eq!((back.x, back.y, back.z, back.w), (-2.0, 3.0, -5.0, 7.0));
    }

    #[test]
    fn the_inner_is_the_normals_dot() {
        assert_eq!(
            pga_inner(vec4(1.0, 2.0, 3.0, 0.0), vec4(1.0, 1.0, 1.0, 5.0)),
            6.0
        );
    }
}

impl ToCudaNode for PgaPoint {
    const NODE: CudaNode = CudaNode {
        name: "pga_coords",
        node: None,
        root: &CUDA_PGA_COORDS,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToMetalNode for PgaPoint {
    const NODE: MetalNode = MetalNode {
        name: "pga_coords",
        node: None,
        root: &METAL_PGA_COORDS,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToCudaNode for PgaPlane {
    const NODE: CudaNode = CudaNode {
        name: "pga_coords",
        node: None,
        root: &CUDA_PGA_COORDS,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToMetalNode for PgaPlane {
    const NODE: MetalNode = MetalNode {
        name: "pga_coords",
        node: None,
        root: &METAL_PGA_COORDS,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToCudaNode for PgaSide {
    const NODE: CudaNode = CudaNode {
        name: "pga_side",
        node: None,
        root: &CUDA_PGA_SIDE,
        domain: Some("planes as (a,b,c,d), points as homogeneous (x,y,z,w)"),
        error: None,
        field: None,
        signature: None,
    };
}

impl ToMetalNode for PgaSide {
    const NODE: MetalNode = MetalNode {
        name: "pga_side",
        node: None,
        root: &METAL_PGA_SIDE,
        domain: Some("planes as (a,b,c,d), points as homogeneous (x,y,z,w)"),
        error: None,
        field: None,
        signature: None,
    };
}

impl ToCudaNode for PgaInner {
    const NODE: CudaNode = CudaNode {
        name: "pga_inner",
        node: None,
        root: &CUDA_PGA_INNER,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToMetalNode for PgaInner {
    const NODE: MetalNode = MetalNode {
        name: "pga_inner",
        node: None,
        root: &METAL_PGA_INNER,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToCudaNode for PgaDualToPoint {
    const NODE: CudaNode = CudaNode {
        name: "pga_dual_to_point",
        node: None,
        root: &CUDA_PGA_DUAL_TO_POINT,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToMetalNode for PgaDualToPoint {
    const NODE: MetalNode = MetalNode {
        name: "pga_dual_to_point",
        node: None,
        root: &METAL_PGA_DUAL_TO_POINT,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToCudaNode for PgaDualToPlane {
    const NODE: CudaNode = CudaNode {
        name: "pga_dual_to_plane",
        node: None,
        root: &CUDA_PGA_DUAL_TO_PLANE,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToMetalNode for PgaDualToPlane {
    const NODE: MetalNode = MetalNode {
        name: "pga_dual_to_plane",
        node: None,
        root: &METAL_PGA_DUAL_TO_PLANE,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}
