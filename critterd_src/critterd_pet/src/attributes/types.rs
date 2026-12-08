#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CritterType {
    Fire,
    Water,
    Ice,
    Life,
    Death,
    Lightning,
    Rock,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttributeType {
    Age,
    MaxHealth,
    CurrentHealth,
    WeightLBS,
    MaxHappiness,
    CurrentHappiness,
    MaxScare,
    CurrentScare,
    MaxSurprise,
    CurrentSurprise,
    MaxHunger,
    CurrentHunger,
    MaxAttack,
    CurrentAttack,
    MaxDefense,
    CurrentDefense,
    MaxSpeed,
    CurrentSpeed,
    Idle,
}