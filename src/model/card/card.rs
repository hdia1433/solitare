use super::ESuit;

pub struct Card
{
    suit: ESuit,
    value: u8,
}

impl Card
{
    pub fn new(suit: ESuit, value: u8) -> Self
    {
        Self {suit, value}
    }
}