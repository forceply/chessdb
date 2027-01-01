//! Typed geometric target-pressure query. Execution belongs to chessdb-exec.
//! The transparent-battery semantics originate in Tulio Vianna's MIT
//! CBVault search-attacks contribution (PR #32, commit 84af41a98aaab2ed933565342848e5229a664012).
use crate::query::{QueryError, Result};
use gigachess::{Color, Role, Square};

/// The named roles and additional arbitrary distinct pieces requested on one side.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AttackForce {
    men: [u8; 6],
    additional: u8,
}
impl AttackForce {
    /// Counts use GigaChess role index order: pawn, knight, bishop, rook, queen, king.
    /// At most sixteen pieces may be requested from one side.
    pub fn new(men: [u8; 6], additional: u8) -> Result<Self> {
        let force = Self { men, additional };
        if force.total() > 16 {
            return Err(QueryError::Invalid("attack force exceeds sixteen men"));
        }
        Ok(force)
    }
    pub fn men(self) -> [u8; 6] {
        self.men
    }
    pub fn additional(self) -> u8 {
        self.additional
    }
    pub fn total(self) -> u32 {
        self.men.iter().map(|&n| u32::from(n)).sum::<u32>() + u32::from(self.additional)
    }
}
/// The interpretation of requested role and total counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ForceCount {
    Minimum,
    Exact,
}
/// Geometric pressure, not legal capture multiplicity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AttackGeometry {
    /// Ordinary geometric attackers/defenders, including pinned pieces.
    Direct,
    /// See through already-aiming pawns, bishops, rooks and queens of either
    /// color; never through a king, knight or a non-aiming blocker.
    TransparentBattery,
}
/// Both force requirements refer to one actual man on one board.
/// Defenders have the target's color, attackers the opposing color.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttackPattern {
    color: Color,
    role: Role,
    square: Option<Square>,
    attackers: AttackForce,
    defenders: AttackForce,
    count: ForceCount,
    geometry: AttackGeometry,
}
impl AttackPattern {
    pub fn new(
        color: Color,
        role: Role,
        square: Option<Square>,
        attackers: AttackForce,
        defenders: AttackForce,
        count: ForceCount,
        geometry: AttackGeometry,
    ) -> Result<Self> {
        let pattern = Self {
            color,
            role,
            square,
            attackers,
            defenders,
            count,
            geometry,
        };
        pattern.validate()?;
        Ok(pattern)
    }
    pub fn validate(&self) -> Result<()> {
        if self.role == Role::King {
            return Err(QueryError::Invalid("attack target cannot be a king"));
        }
        if self.attackers.total() + self.defenders.total() == 0 {
            return Err(QueryError::Invalid("attack pattern needs at least one man"));
        }
        Ok(())
    }
    pub fn color(self) -> Color {
        self.color
    }
    pub fn role(self) -> Role {
        self.role
    }
    pub fn square(self) -> Option<Square> {
        self.square
    }
    pub fn attackers(self) -> AttackForce {
        self.attackers
    }
    pub fn defenders(self) -> AttackForce {
        self.defenders
    }
    pub fn count(self) -> ForceCount {
        self.count
    }
    pub fn geometry(self) -> AttackGeometry {
        self.geometry
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn typed_controls_are_validated() {
        assert!(AttackForce::new([255; 6], 255).is_err());
        let one = AttackForce::new([1, 0, 0, 0, 0, 0], 0).unwrap();
        let pattern = |role, attackers, defenders| {
            AttackPattern::new(
                Color::White,
                role,
                None,
                attackers,
                defenders,
                ForceCount::Minimum,
                AttackGeometry::Direct,
            )
        };
        assert!(pattern(Role::King, one, AttackForce::default()).is_err());
        assert!(pattern(Role::Pawn, AttackForce::default(), AttackForce::default()).is_err());
        assert!(pattern(Role::Pawn, one, AttackForce::default()).is_ok());
    }
}
