use std::io;
use std::os::fluxos::net::Poller;
#[cfg(all(debug_assertions, feature = "net"))]
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

pub(crate) use std::os::fluxos::net::Event;

/// Unique id for use as `SelectorId`.
#[cfg(all(debug_assertions, feature = "net"))]
static NEXT_ID: AtomicUsize = AtomicUsize::new(1);

#[derive(Debug)]
pub(crate) struct Selector {
    #[cfg(all(debug_assertions, feature = "net"))]
    id: usize,
    pub(super) poller: Arc<Poller>,
}

impl Selector {
    pub(crate) fn new() -> io::Result<Selector> {
        Ok(Selector {
            #[cfg(all(debug_assertions, feature = "net"))]
            id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
            poller: Arc::new(Poller::new()?),
        })
    }

    pub(crate) fn try_clone(&self) -> io::Result<Selector> {
        Ok(Selector {
            #[cfg(all(debug_assertions, feature = "net"))]
            id: self.id,
            poller: Arc::clone(&self.poller),
        })
    }

    pub(crate) fn select(&self, events: &mut Events, timeout: Option<Duration>) -> io::Result<()> {
        events.clear();
        events.len = self.poller.wait(&mut events.buffer, timeout)?;
        Ok(())
    }
}

cfg_io_source! {
    use std::os::fluxos::net::Pollable;

    use crate::{Interest, Token};

    impl Selector {
        #[cfg(debug_assertions)]
        pub(crate) fn id(&self) -> usize {
            self.id
        }

        pub(crate) fn register(
            &self,
            source: &impl Pollable,
            token: Token,
            interests: Interest,
        ) -> io::Result<()> {
            let (readable, writable) = (interests.is_readable(), interests.is_writable());
            source.register(&self.poller, token.0, readable, writable)
        }

        pub(crate) fn reregister(
            &self,
            source: &impl Pollable,
            token: Token,
            interests: Interest,
        ) -> io::Result<()> {
            let (readable, writable) = (interests.is_readable(), interests.is_writable());
            source.reregister(&self.poller, token.0, readable, writable)
        }

        pub(crate) fn deregister(&self, source: &impl Pollable) -> io::Result<()> {
            source.deregister(&self.poller)
        }
    }
}

/// The first `len` events of the buffer are valid. The others are from earlier calls.
pub(crate) struct Events {
    buffer: Box<[Event]>,
    len: usize,
}

impl Events {
    pub(crate) fn with_capacity(capacity: usize) -> Events {
        Events {
            buffer: vec![Event::default(); capacity].into_boxed_slice(),
            len: 0,
        }
    }

    pub(crate) fn capacity(&self) -> usize {
        self.buffer.len()
    }

    pub(crate) fn len(&self) -> usize {
        self.len
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub(crate) fn get(&self, index: usize) -> Option<&Event> {
        self.buffer[..self.len].get(index)
    }

    pub(crate) fn clear(&mut self) {
        self.len = 0;
    }
}

#[allow(clippy::trivially_copy_pass_by_ref)]
pub(crate) mod event {
    use std::fmt;

    use crate::sys::Event;
    use crate::Token;

    pub(crate) fn token(event: &Event) -> Token {
        Token(event.token())
    }

    pub(crate) fn is_readable(event: &Event) -> bool {
        event.is_readable()
    }

    pub(crate) fn is_writable(event: &Event) -> bool {
        event.is_writable()
    }

    pub(crate) fn is_error(event: &Event) -> bool {
        event.is_error()
    }

    pub(crate) fn is_read_closed(event: &Event) -> bool {
        event.is_read_closed()
    }

    pub(crate) fn is_write_closed(event: &Event) -> bool {
        event.is_write_closed()
    }

    pub(crate) fn is_priority(_: &Event) -> bool {
        false
    }

    pub(crate) fn is_aio(_: &Event) -> bool {
        false
    }

    pub(crate) fn is_lio(_: &Event) -> bool {
        false
    }

    pub(crate) fn debug_details(f: &mut fmt::Formatter<'_>, event: &Event) -> fmt::Result {
        fmt::Debug::fmt(event, f)
    }
}
