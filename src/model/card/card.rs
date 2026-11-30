use super::ESuit;

pub struct Card
{
    suit: ESuit,
    value: u8,
    flipped: bool
}

impl Card
{
    pub fn new(suit: ESuit, value: u8) -> Self
    {
        Self {suit, value, flipped: false}
    }

    pub fn newNoValue(suit: ESuit) -> Self
    {
        Self {suit, value: 0, flipped: false}
    }

    pub fn gSuit(&self) -> &ESuit
    {
        &self.suit
    }

    pub fn gValue(&self) -> &u8
    {
        &self.value
    }

    pub fn gFlipped(&self) -> &bool
    {
        &self.flipped
    }
}