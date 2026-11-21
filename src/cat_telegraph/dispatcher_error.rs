use std::error::Error;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result as FmtResult;

use kanal::{SendError, ReceiveError};

use crate::cat_depot::train_core::PurrStep;
use crate::cat_depot::train_error::TrainError;
use crate::cat_depot::train_error::TrainErrorKind;

pub type DispatcherResult<T> = Result<T, DispatcherError>;

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DispatcherError {
    TrainError { error: TrainErrorKind },
    CallBlocked { message: &'static str },
    RouteNotFound,
    DuplicateRoute,
    SidingNotFound,
    HotLineOverFlow,
    MissingCallError,
    LineChannelClosed,
    LineChannelSendClosed,
    LineChannelReceiveClosed,
    LinkChannelClosed,
    LinkChannelSendClosed,
    LinkChannelReceiveClosed,
    CommandChannelClosed,
    CommandChannelSendClosed,
    CommandChannelReceiveClosed,
    RouteChannelClosed,
    CustomError { message: &'static str }
}

impl Display for DispatcherError {
    #[cold]
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::TrainError { error } => write!(f, "Train error: {error}"),
            Self::CallBlocked { message } => write!(f, "Call is blocked by the dispatcher: {message}"),
            Self::RouteNotFound => write!(f, "Route not found: no route is registered for the given key"),
            Self::DuplicateRoute => write!(f, "Route addition failed: the key already exists in the routes"),
            Self::SidingNotFound => write!(f, "Siding not found: no route is set on the telegraphist and the cargo does not contain one"),
            Self::HotLineOverFlow => write!(f, "Hot line overflow: all route slots are occupied"),
            Self::MissingCallError => write!(f, "Unknown call: the code does not match any call"),
            Self::LineChannelClosed => write!(f, "Line channel is closed, intentional close"),
            Self::LineChannelSendClosed => write!(f, "Line channel is closed, all senders dropped"),
            Self::LineChannelReceiveClosed => write!(f, "Line channel is closed, all receivers dropped"),
            Self::LinkChannelClosed => write!(f, "Link channel is closed, intentional close"),
            Self::LinkChannelSendClosed => write!(f, "Link channel is closed, all senders dropped"),
            Self::LinkChannelReceiveClosed => write!(f, "Link channel is closed, all receivers dropped"),
            Self::CommandChannelClosed => write!(f, "Command channel is closed, intentional close"),
            Self::CommandChannelSendClosed => write!(f, "Command channel is closed, all senders dropped"),
            Self::CommandChannelReceiveClosed => write!(f, "Command channel is closed, all receivers dropped"),
            Self::RouteChannelClosed => write!(f, "Route reply channel is closed, receiver dropped"),
            Self::CustomError { message } => write!(f, "Custom error: {message}")
        }
    }
}

impl Error for DispatcherError {}

impl<T: PurrStep> From<TrainError<T>> for DispatcherError {
    #[inline]
    fn from(value: TrainError<T>) -> Self { DispatcherError::TrainError { error: value.into() } }
}

impl DispatcherError {
    #[inline]
    pub const fn recv_from_link(err: ReceiveError) -> DispatcherError {
        match err {
            ReceiveError::SendClosed => DispatcherError::LinkChannelSendClosed,
            ReceiveError::Closed => DispatcherError::LinkChannelClosed
        }
    }

    #[inline]
    pub const fn recv_from_line(err: ReceiveError) -> DispatcherError {
        match err {
            ReceiveError::SendClosed => DispatcherError::LineChannelSendClosed,
            ReceiveError::Closed => DispatcherError::LineChannelClosed
        }
    }

    #[inline]
    pub const fn recv_from_command(err: ReceiveError) -> DispatcherError {
        match err {
            ReceiveError::SendClosed => DispatcherError::CommandChannelSendClosed,
            ReceiveError::Closed => DispatcherError::CommandChannelClosed
        }
    }

    #[inline]
    pub const fn send_map_link(err: SendError) -> DispatcherError {
        match err {
            SendError::ReceiveClosed => DispatcherError::LinkChannelReceiveClosed,
            SendError::Closed => DispatcherError::LinkChannelClosed
        }
    }

    #[inline]
    pub const fn send_map_line(err: SendError) -> DispatcherError {
        match err {
            SendError::ReceiveClosed => DispatcherError::LineChannelReceiveClosed,
            SendError::Closed => DispatcherError::LineChannelClosed
        }
    }

    #[inline]
    pub const fn send_map_command(err: SendError) -> DispatcherError {
        match err {
            SendError::ReceiveClosed => DispatcherError::CommandChannelReceiveClosed,
            SendError::Closed => DispatcherError::CommandChannelClosed
        }
    }
}