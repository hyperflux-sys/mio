use std::io;

use crate::sys::Selector;
use crate::Token;

#[derive(Debug)]
pub(crate) struct Waker {
    waker: std::os::fluxos::net::Waker,
}

impl Waker {
    pub(crate) fn new(selector: &Selector, token: Token) -> io::Result<Waker> {
        selector.poller.waker(token.0).map(|waker| Waker { waker })
    }

    pub(crate) fn wake(&self) -> io::Result<()> {
        self.waker.wake()
    }
}
