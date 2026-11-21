use kanal::Sender;
use kanal::Receiver;

use wibr::New;

use super::dispatcher_error::*;
use super::dispatcher_core::*;

#[derive(Debug, New)]
pub struct PurrStation<Command: PurrCommand, Reply: PurrReply, K: PurrKey> {
    pub main_channel: Sender<Command>,
    pub line_channel: Receiver<Reply>,
    pub key: K
}

impl<Command, Reply, K> PurrStation<Command, Reply, K> 
where
    Command: PurrCommand,
    Reply: PurrReply,
    K: PurrKey
{
    #[inline]
    pub fn send_command(&self, command: Command) -> DispatcherResult<bool> {
        self.main_channel.try_send(command).map_err(DispatcherError::send_map_command)
    }

    #[inline]
    pub fn read_reply(&mut self) -> DispatcherResult<Option<Reply>> {
        self.line_channel.try_recv().map_err(DispatcherError::recv_from_line)
    }

     #[inline(never)]
    pub async  fn send_command_async(&self, command: Command) -> DispatcherResult<()> {
        self.main_channel.as_async().send(command).await.map_err(DispatcherError::send_map_command)
    }

     #[inline(never)]
    pub async fn read_reply_async(&mut self) -> DispatcherResult<Reply> {
        self.line_channel.as_async().recv().await.map_err(DispatcherError::recv_from_line)
    }
}

#[derive(Debug, New)]
pub struct PurrLink<Command: PurrCommand, Reply: PurrReply> {
    pub main_channel: Sender<Command>,
    pub link_channel: Receiver<Reply>
}

impl<Command, Reply> PurrLink<Command, Reply> 
where
    Command: PurrCommand,
    Reply: PurrReply
{
    #[inline]
    pub fn send_command(&self, command: Command) -> DispatcherResult<bool> {
        self.main_channel.try_send(command).map_err(DispatcherError::send_map_command)
    }

    #[inline]
    pub fn read_reply(&mut self) -> DispatcherResult<Option<Reply>> {
        self.link_channel.try_recv().map_err(DispatcherError::recv_from_link)
    }

    #[inline(never)]
    pub async  fn send_command_async(&self, command: Command) -> DispatcherResult<()> {
        self.main_channel.as_async().send(command).await.map_err(DispatcherError::send_map_command)
    }

     #[inline(never)]
    pub async fn read_reply_async(&mut self) -> DispatcherResult<Reply> {
        self.link_channel.as_async().recv().await.map_err(DispatcherError::recv_from_link)
    }
}

#[derive(Debug, New)]
pub struct PurrDispatcherLink<Command: PurrCommand, Reply: PurrReply> {
    pub main_channel: Receiver<Command>,
    pub link_channel: Sender<Reply>,
}