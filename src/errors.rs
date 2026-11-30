use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError
{
    #[error("The value '{0}' is not a valid value for a card.")]
    InvalidCardValue(u8)
}