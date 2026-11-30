#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CurrentMode {
    #[default]
    Tuner,
    BendVibratoCurve,
}
