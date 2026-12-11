//! The pieces: one field, one window, one palette. Adding an idea is one row.

use maph::pipeline::work::{Palette, Plot, Window, Work};

/// A named work and the sentence a viewer needs.
pub struct Piece {
    /// The work to render.
    pub work: Work,
    /// What the picture is.
    pub about: &'static str,
}

const DOMAIN: Window = Window {
    min: [-2.0, -8.0],
    max: [4.0, 8.0],
};

const STRIP: Window = Window {
    min: [-1.0, -20.0],
    max: [3.0, 20.0],
};

const GAMMA: Window = Window {
    min: [-4.0, -4.0],
    max: [4.0, 4.0],
};

const NEWTON: Window = Window {
    min: [-2.0, -2.0],
    max: [2.0, 2.0],
};

const ZETA_PALETTE: Palette = Palette {
    turn: 0.32,
    saturation: 0.86,
    rings: 1.5,
};

const GAMMA_PALETTE: Palette = Palette {
    turn: 0.12,
    saturation: 0.82,
    rings: 1.2,
};

const FLOW_PALETTE: Palette = Palette {
    turn: 0.55,
    saturation: 0.9,
    rings: 1.8,
};

const NEWTON_PALETTE: Palette = Palette {
    turn: 0.8,
    saturation: 0.88,
    rings: 1.4,
};

/// Every piece, in the order a gallery would hang them.
pub const PIECES: &[Piece] = &[
    Piece {
        work: Work {
            name: "zeta.domain",
            field: "zeta",
            window: DOMAIN,
            palette: ZETA_PALETTE,
            plot: Plot::Complex,
        },
        about: "the domain colouring: hue is arg zeta, ring is log|zeta|",
    },
    Piece {
        work: Work {
            name: "zeta.strip",
            field: "zeta",
            window: STRIP,
            palette: ZETA_PALETTE,
            plot: Plot::Complex,
        },
        about: "the critical strip, with the pole at s = 1 on the left",
    },
    Piece {
        work: Work {
            name: "zeta.phase",
            field: "phase",
            window: DOMAIN,
            palette: ZETA_PALETTE,
            plot: Plot::Cyclic {
                min: -core::f32::consts::PI,
                max: core::f32::consts::PI,
            },
        },
        about: "arg zeta as a colour wheel: the branch cut is a seam in the picture",
    },
    Piece {
        work: Work {
            name: "zeta.energy",
            field: "energy_density",
            window: DOMAIN,
            palette: ZETA_PALETTE,
            plot: Plot::Scalar { min: 0.0, max: 4.0 },
        },
        about: "|zeta'/zeta|^2, clamped: bright at the pole, dark at the zeros",
    },
    Piece {
        work: Work {
            name: "gamma",
            field: "gamma",
            window: GAMMA,
            palette: GAMMA_PALETTE,
            plot: Plot::Complex,
        },
        about: "the Lanczos gamma with the reflection branch below Re = 1/2",
    },
    Piece {
        work: Work {
            name: "log_derivative",
            field: "log_derivative",
            window: DOMAIN,
            palette: FLOW_PALETTE,
            plot: Plot::Complex,
        },
        about: "zeta'/zeta: the local rotation and dilation of the argument",
    },
    Piece {
        work: Work {
            name: "newton_flow",
            field: "newton_flow",
            window: NEWTON,
            palette: NEWTON_PALETTE,
            plot: Plot::Complex,
        },
        about: "the direction a particle falls when it is carried by zeta",
    },
    Piece {
        work: Work {
            name: "log_potential",
            field: "log_potential",
            window: DOMAIN,
            palette: FLOW_PALETTE,
            plot: Plot::Complex,
        },
        about: "log zeta: the modulus is brightness, the argument is hue",
    },
];

/// The pieces whose name contains `needle`, or every piece when it is empty.
pub fn matching(needle: &str) -> Vec<&'static Piece> {
    PIECES
        .iter()
        .filter(|piece| needle.is_empty() || piece.work.name.contains(needle))
        .collect()
}

/// The name as a file stem: `zeta.domain` becomes `zeta-domain`.
pub fn slug(name: &str) -> String {
    name.replace(['.', ' '], "-")
}
