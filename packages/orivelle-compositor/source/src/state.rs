//! Shared compositor state. Smithay backend and protocol dispatchers will be
//! added around this state one subsystem at a time.

#[derive(Debug)]
pub struct OrivelleState {
    pub name: String,
    pub xwayland: bool,
    pub reduced_transparency: bool,
    pub reduced_motion: bool,
}

impl OrivelleState {
    pub fn new() -> Self {
        Self {
            name: "Orivelle".to_owned(),
            xwayland: true,
            reduced_transparency: false,
            reduced_motion: false,
        }
    }
}

