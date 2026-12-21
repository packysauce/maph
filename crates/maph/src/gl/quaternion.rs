//! The 3D rotor as a quaternion: `q v q*` is the sandwich, not a `Mul` against a vector.
//!
//! The Rust bodies are the shader bodies. `#[glsl]` reads the same source and emits `qmul`, `qconj`
//! and `qrot` into the generated block; the `#[cfg(test)]` module below runs the Rust twin.

use crate::gl::{V3, V4, vec3, vec4};
use maph_macros::{cuda, glsl, metal, wgsl};

use crate::ir::{
    BlenderNode, CudaNode, MetalNode, Operation, ShaderNode, ToBlenderNode, ToCudaNode,
    ToMetalNode, ToShaderNode, ToWgslNode, WgslNode,
};

/// The quaternion product, the even subalgebra's one product.
#[glsl]
#[cuda]
#[wgsl]
#[metal]
pub fn qmul(a: V4, b: V4) -> V4 {
    vec4(
        a.x * b.x - a.y * b.y - a.z * b.z - a.w * b.w,
        a.x * b.y + a.y * b.x + a.z * b.w - a.w * b.z,
        a.x * b.z - a.y * b.w + a.z * b.x + a.w * b.y,
        a.x * b.w + a.y * b.z - a.z * b.y + a.w * b.x,
    )
}

/// The reverse/conjugate: `a + v` becomes `a - v`.
#[glsl]
#[cuda]
#[wgsl]
#[metal]
pub fn qconj(q: V4) -> V4 {
    vec4(q.x, -q.y, -q.z, -q.w)
}

/// Rotate a vector by a unit rotor: `q * (0, v) * q*`.
#[glsl(domain = "unit quaternions; q v q* is the sandwich")]
#[cuda(domain = "unit quaternions; q v q* is the sandwich")]
#[wgsl(domain = "unit quaternions; q v q* is the sandwich")]
#[metal(domain = "unit quaternions; q v q* is the sandwich")]
pub fn qrot(q: V4, v: V3) -> V3 {
    let p: V4 = vec4(0.0, v.x, v.y, v.z);
    let r: V4 = qmul(qmul(q, p), qconj(q));
    vec3(r.y, r.z, r.w)
}

/// The high-level quaternion product: users see `a * b`, lowering sees this marker.
pub struct QuaternionMul;

impl Operation for QuaternionMul {
    const ALGEBRA: &'static str = "Quaternion";
    const NAME: &'static str = "compose";
}

impl ToShaderNode for QuaternionMul {
    const NODE: ShaderNode = ShaderNode {
        name: "qmul",
        node: None,
        root: &GLSL_QMUL,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToWgslNode for QuaternionMul {
    const NODE: WgslNode = WgslNode {
        name: "qmul",
        node: None,
        root: &WGSL_QMUL,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToBlenderNode for QuaternionMul {
    const NODE: BlenderNode = BlenderNode::Group("maph.qmul");
}

/// The quaternion action: `q v q*`.
pub struct QuaternionAct;

impl Operation for QuaternionAct {
    const ALGEBRA: &'static str = "Quaternion";
    const NAME: &'static str = "act";
}

impl ToShaderNode for QuaternionAct {
    const NODE: ShaderNode = ShaderNode {
        name: "qrot",
        node: None,
        root: &GLSL_QROT,
        domain: Some("unit quaternions; q v q* is the sandwich"),
        error: None,
        field: None,
        signature: None,
    };
}

impl ToWgslNode for QuaternionAct {
    const NODE: WgslNode = WgslNode {
        name: "qrot",
        node: None,
        root: &WGSL_QROT,
        domain: Some("unit quaternions; q v q* is the sandwich"),
        error: None,
        field: None,
        signature: None,
    };
}

impl ToBlenderNode for QuaternionAct {
    const NODE: BlenderNode = BlenderNode::Native("ShaderNodeVectorRotate");
}

/// The quaternion reverse.
pub struct QuaternionReverse;

impl Operation for QuaternionReverse {
    const ALGEBRA: &'static str = "Quaternion";
    const NAME: &'static str = "reverse";
}

impl ToShaderNode for QuaternionReverse {
    const NODE: ShaderNode = ShaderNode {
        name: "qconj",
        node: None,
        root: &GLSL_QCONJ,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToWgslNode for QuaternionReverse {
    const NODE: WgslNode = WgslNode {
        name: "qconj",
        node: None,
        root: &WGSL_QCONJ,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToBlenderNode for QuaternionReverse {
    const NODE: BlenderNode = BlenderNode::Group("maph.qconj");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(left: f32, right: f32) -> bool {
        (left - right).abs() < 1.0e-5
    }

    #[test]
    fn i_times_j_is_k() {
        let i = V4 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
            w: 0.0,
        };
        let j = V4 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
            w: 0.0,
        };
        let k = V4 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 1.0,
        };
        assert_eq!(qmul(i, j), k);
    }

    #[test]
    fn a_quarter_turn_about_z_moves_x_to_y() {
        let half = core::f32::consts::FRAC_1_SQRT_2;
        let rotor = V4 {
            x: half,
            y: 0.0,
            z: 0.0,
            w: half,
        };
        let point = V3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        };
        let turned = qrot(rotor, point);
        assert!(close(turned.x, 0.0), "{turned:?}");
        assert!(close(turned.y, 1.0), "{turned:?}");
        assert!(close(turned.z, 0.0), "{turned:?}");
    }

    #[test]
    fn a_rotor_and_its_negative_rotate_the_same() {
        let half = core::f32::consts::FRAC_1_SQRT_2;
        let rotor = V4 {
            x: half,
            y: 0.0,
            z: 0.0,
            w: half,
        };
        let negative = V4 {
            x: -half,
            y: 0.0,
            z: 0.0,
            w: -half,
        };
        let point = V3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        };
        let left = qrot(rotor, point);
        let right = qrot(negative, point);
        assert!(close(left.x, right.x));
        assert!(close(left.y, right.y));
        assert!(close(left.z, right.z));
    }

    #[cfg(feature = "registry")]
    #[test]
    fn the_quaternion_bodies_have_wgsl_rows() {
        for name in ["qmul", "qconj", "qrot"] {
            assert!(
                maph::gl::wgsl_nodes().any(|node| node.name == name),
                "`{name}` has no WGSL row"
            );
        }
    }

    #[test]
    fn the_conjugate_negates_the_vector_part() {
        let q = V4 {
            x: 1.0,
            y: 2.0,
            z: 3.0,
            w: 4.0,
        };
        assert_eq!(
            qconj(q),
            V4 {
                x: 1.0,
                y: -2.0,
                z: -3.0,
                w: -4.0
            }
        );
    }
    #[test]
    fn quaternion_operations_carry_their_target_rows() {
        use crate::ir::{ToBlenderNode, ToShaderNode, ToWgslNode};
        assert_eq!(
            (QuaternionMul::ALGEBRA, QuaternionMul::NAME),
            ("Quaternion", "compose")
        );
        assert_eq!(<QuaternionMul as ToShaderNode>::NODE.root.name, "qmul");
        assert_eq!(<QuaternionMul as ToShaderNode>::NODE.name, "qmul");
        assert_eq!(<QuaternionAct as ToShaderNode>::NODE.root.name, "qrot");
        assert_eq!(<QuaternionReverse as ToShaderNode>::NODE.root.name, "qconj");
        assert_eq!(
            <QuaternionMul as ToBlenderNode>::NODE,
            BlenderNode::Group("maph.qmul")
        );
        assert_eq!(
            <QuaternionAct as ToBlenderNode>::NODE,
            BlenderNode::Native("ShaderNodeVectorRotate")
        );
    }
}

impl ToCudaNode for QuaternionMul {
    const NODE: CudaNode = CudaNode {
        name: "qmul",
        node: None,
        root: &CUDA_QMUL,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToMetalNode for QuaternionMul {
    const NODE: MetalNode = MetalNode {
        name: "qmul",
        node: None,
        root: &METAL_QMUL,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToCudaNode for QuaternionAct {
    const NODE: CudaNode = CudaNode {
        name: "qrot",
        node: None,
        root: &CUDA_QROT,
        domain: Some("unit quaternions; q v q* is the sandwich"),
        error: None,
        field: None,
        signature: None,
    };
}

impl ToMetalNode for QuaternionAct {
    const NODE: MetalNode = MetalNode {
        name: "qrot",
        node: None,
        root: &METAL_QROT,
        domain: Some("unit quaternions; q v q* is the sandwich"),
        error: None,
        field: None,
        signature: None,
    };
}

impl ToCudaNode for QuaternionReverse {
    const NODE: CudaNode = CudaNode {
        name: "qconj",
        node: None,
        root: &CUDA_QCONJ,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToMetalNode for QuaternionReverse {
    const NODE: MetalNode = MetalNode {
        name: "qconj",
        node: None,
        root: &METAL_QCONJ,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}
