//! 

#![cfg_attr(not(feature = "std"), no_std)]
#![warn(missing_docs)]

extern crate self as purrgress;

#[cfg(feature = "alloc")]
extern crate alloc;

#[cfg(feature = "rkyv")]
pub use rkyv;
#[cfg(feature = "serde")]
pub use serde;

#[cfg(feature = "train")]
pub use purrgress_macros::{PurrStep, PurrRule};
#[cfg(feature = "dispatcher")]
pub use purrgress_macros::{PurrCommand, PurrReply, PurrKey};

#[cfg(all(feature = "dispatcher", feature = "std"))]
pub use kanal;

#[cfg(feature = "train")]
pub mod prelude;

#[cfg(all(feature = "dispatcher", feature = "std"))]
pub mod cat_telegraph {
    #[cfg(feature = "bundled_line")]
    pub mod dispatcher_line {
        pub mod double;
        pub mod dynamic;
        pub mod fast;
    }
    pub mod dispatcher_condition;
    pub mod dispatcher_error;
    pub mod dispatcher_core;
    pub mod dispatcher_link;
    #[cfg(feature = "bundled_mail")]
    pub mod dispatcher_mail {
        pub mod back_and_forth;
        pub mod error;
        pub mod telegraphist;
    }
    pub mod dispatcher;
}


#[cfg(feature = "train")]
pub mod cat_depot {
    #[cfg(feature = "spatial")]
    pub mod train_conditions_spatial;
    pub mod train_conditions;
    pub mod train_core;
    #[cfg(feature = "cursor")]
    pub mod train_cursor;
    pub mod train_error;
    pub mod train_route;
    #[cfg(feature = "spatial")]
    pub mod train_rule_spatial;
    pub mod train_rule;
    pub mod train_track;
}

#[cfg(feature = "train")]
pub mod cat_malloc {
    #[cfg(feature = "std")]
    pub mod train_design;
    #[cfg(feature = "single")]
    pub mod train_route_single;
    #[cfg(feature = "std")]
    pub mod train_route;
    #[cfg(feature = "alloc")]
    pub mod train_siding;
    pub mod train;
}
