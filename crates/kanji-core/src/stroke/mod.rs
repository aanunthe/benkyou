pub mod bezier;
pub mod matcher;

pub use bezier::{
    banded_dtw_cost, discrete_frechet, resample_stroke, resample_user_polyline, ResampledStroke,
    StrokeShapeClass,
};
pub use matcher::{evaluate_stroke, StrokeErrorKind, StrokeEvaluation};
