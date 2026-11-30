#![allow(non_snake_case)]

pub mod model;
mod controller;
pub mod view;
mod errors;

use controller::Controller;
use anyhow::{Ok, Result};

fn main() -> Result<()>
{
    let mut app = Controller::new();
    app.start()?;

    Ok(())
}
