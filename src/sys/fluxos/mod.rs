//! FluxOS, where `std::os::fluxos::net::Poller` does what `epoll` does on Linux.

mod selector;
pub(crate) use self::selector::{event, Event, Events, Selector};

mod waker;
pub(crate) use self::waker::Waker;

cfg_io_source! {
    use std::io;

    /// Registering reports what is ready already, and FluxOS reports everything new after
    /// that, so there is no state to keep.
    pub(crate) struct IoSourceState;

    impl IoSourceState {
        pub(crate) fn new() -> IoSourceState {
            IoSourceState
        }

        pub(crate) fn do_io<T, F, R>(&self, f: F, io: &T) -> io::Result<R>
        where
            F: FnOnce(&T) -> io::Result<R>,
        {
            f(io)
        }
    }
}

cfg_net! {
    pub(crate) mod tcp {
        use std::io;
        use std::net::{SocketAddr, TcpListener, TcpStream};

        pub(crate) fn accept(listener: &TcpListener) -> io::Result<(TcpStream, SocketAddr)> {
            let (stream, address) = listener.accept()?;
            stream.set_nonblocking(true)?;
            Ok((stream, address))
        }
    }

    /// There is no UDP yet. A program that can reach these calls does not link.
    pub(crate) mod udp {
        use std::io;
        use std::net::{SocketAddr, UdpSocket};

        pub(crate) fn bind(address: SocketAddr) -> io::Result<UdpSocket> {
            let socket = UdpSocket::bind(address)?;
            socket.set_nonblocking(true)?;
            Ok(socket)
        }

        pub(crate) fn only_v6(_: &UdpSocket) -> io::Result<bool> {
            Ok(false)
        }
    }
}
