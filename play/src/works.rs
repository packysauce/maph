//! The pieces: one field, one window, one palette. Adding an idea is one row.

use maph::pipeline::work::{Bounds, Camera, Palette, Plot, Volume, Window, Work};

/// What a piece samples: a rectangle of the plane, or a box of space.
#[derive(Clone, Copy, Debug)]
pub enum Subject {
    /// A plane plot.
    Plane(Work),
    /// A raymarched volume.
    Volume(Volume),
}

impl Subject {
    /// The edition name, which is also the shader's comment header.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Plane(work) => work.name,
            Self::Volume(volume) => volume.name,
        }
    }

    /// The standalone WGSL fragment.
    pub fn fragment(&self) -> Result<String, String> {
        match self {
            Self::Plane(work) => work.fragment(),
            Self::Volume(volume) => volume.fragment(),
        }
    }

    /// The Bevy `Material2d` module.
    pub fn bevy_fragment(&self) -> Result<String, String> {
        match self {
            Self::Plane(work) => work.bevy_fragment(),
            Self::Volume(volume) => volume.bevy_fragment(),
        }
    }
}

/// A named work and the sentence a viewer needs.
pub struct Piece {
    /// What the piece samples.
    pub subject: Subject,
    /// What the picture is.
    pub about: &'static str,
}

impl Piece {
    /// The edition name.
    pub fn name(&self) -> &'static str {
        self.subject.name()
    }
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

const GYROID: Volume = Volume {
    name: "gyroid.volume",
    field: "gyroid",
    bounds: Bounds {
        min: [-1.25, -1.25, -1.25],
        max: [1.25, 1.25, 1.25],
    },
    range: [0.0, 1.0],
    palette: Palette {
        turn: 0.15,
        saturation: 0.85,
        rings: 0.35,
    },
    camera: Camera {
        yaw: 0.65,
        pitch: 0.32,
        distance: 3.2,
        fov: 0.95,
        spin: 0.0,
    },
    steps: 160,
    density: 3.0,
};

/// Every piece, in the order a gallery would hang them.
pub const PIECES: &[Piece] = &[
    Piece {
        subject: Subject::Plane(Work {
            name: "zeta.domain",
            field: "zeta",
            window: DOMAIN,
            palette: ZETA_PALETTE,
            plot: Plot::Complex,
        }),
        about: "the domain colouring: hue is arg zeta, ring is log|zeta|",
    },
    Piece {
        subject: Subject::Plane(Work {
            name: "zeta.strip",
            field: "zeta",
            window: STRIP,
            palette: ZETA_PALETTE,
            plot: Plot::Complex,
        }),
        about: "the critical strip, with the pole at s = 1 on the left",
    },
    Piece {
        subject: Subject::Plane(Work {
            name: "zeta.phase",
            field: "phase",
            window: DOMAIN,
            palette: ZETA_PALETTE,
            plot: Plot::Cyclic {
                min: -core::f32::consts::PI,
                max: core::f32::consts::PI,
            },
        }),
        about: "arg zeta as a colour wheel: the branch cut is a seam in the picture",
    },
    Piece {
        subject: Subject::Plane(Work {
            name: "zeta.energy",
            field: "energy_density",
            window: DOMAIN,
            palette: ZETA_PALETTE,
            plot: Plot::Scalar { min: 0.0, max: 4.0 },
        }),
        about: "|zeta'/zeta|^2, clamped: bright at the pole, dark at the zeros",
    },
    Piece {
        subject: Subject::Plane(Work {
            name: "gamma",
            field: "gamma",
            window: GAMMA,
            palette: GAMMA_PALETTE,
            plot: Plot::Complex,
        }),
        about: "the Lanczos gamma with the reflection branch below Re = 1/2",
    },
    Piece {
        subject: Subject::Plane(Work {
            name: "log_derivative",
            field: "log_derivative",
            window: DOMAIN,
            palette: FLOW_PALETTE,
            plot: Plot::Complex,
        }),
        about: "zeta'/zeta: the local rotation and dilation of the argument",
    },
    Piece {
        subject: Subject::Plane(Work {
            name: "newton_flow",
            field: "newton_flow",
            window: NEWTON,
            palette: NEWTON_PALETTE,
            plot: Plot::Complex,
        }),
        about: "the direction a particle falls when it is carried by zeta",
    },
    Piece {
        subject: Subject::Plane(Work {
            name: "log_potential",
            field: "log_potential",
            window: DOMAIN,
            palette: FLOW_PALETTE,
            plot: Plot::Complex,
        }),
        about: "log zeta: the modulus is brightness, the argument is hue",
    },
    Piece {
        subject: Subject::Volume(GYROID),
        about: "a raymarched gyroid level set: sin X cos Y + sin Y cos Z + sin Z cos X = 0, shelled and faded",
    },
];

/// The pieces whose name contains `needle`, or every piece when it is empty.
pub fn matching(needle: &str) -> Vec<&'static Piece> {
    PIECES
        .iter()
        .filter(|piece| needle.is_empty() || piece.name().contains(needle))
        .collect()
}

/// The name as a file stem: `zeta.domain` becomes `zeta-domain`.
pub fn slug(name: &str) -> String {
    name.replace(['.', ' '], "-")
}
