use wibr_forge::New;

#[cfg(feature = "alloc")]
use crate::cat_malloc::train_siding::PurrSiding;

use super::train_core::PurrStep;
use super::train_rule::PurrRule;
use super::train_error::TrainResult;

pub type RouteResult<'a, T, U> = TrainResult<&'a [RouteBox<T, U>], T>;

pub trait RouteScheduler {
    type Step: PurrStep;
    type Rule: PurrRule;

    fn route_as_slice<'a>(&'a self, carriage: Self::Step) -> RouteResult<'a, Self::Step, Self::Rule>;

    #[cfg(feature = "alloc")]
    fn load(&self, purr_siding: &mut PurrSiding<Self::Step, Self::Rule>, carriage: Self::Step) -> TrainResult<(), Self::Step>;
}

/// **RouteBox** is a convenient container for a carriage and its rule
/// 
/// This structure is used throughout the entire Route - Siding - Train cycle
/// It runs inside Train and all interaction happens with it during and after execution
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "rkyv", derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, New)]
pub struct RouteBox<T, U> {
    /// carriage is a specific stage connected to a concrete rule via the rule field
    /// Pub field for direct interaction with the carriage and writing custom logic for RouteBox
    pub carriage: T,
    /// rule is a specific execution rule for a carriage within the line structure of PurrTrain
    /// Pub field for direct interaction with the rule and writing custom logic for RouteBox
    pub rule: U,
}