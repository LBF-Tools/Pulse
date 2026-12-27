//! A read-only view of the selected process's Windows socket tables.
use crate::{actions, model::Key};
use std::{
    mem::{offset_of, size_of},
    net::{Ipv4Addr, SocketAddr, SocketAddrV6},
};
use windows_sys::Win32::{
    Foundation::{ERROR_INSUFFICIENT_BUFFER, ERROR_SUCCESS, WAIT_TIMEOUT},
    NetworkManagement::IpHelper::*,
    Networking::WinSock::{AF_INET, AF_INET6},
    System::Threading::{WaitForSingleObject, PROCESS_SYNCHRONIZE},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Kind {
    Connection,
    Listener,
    Udp,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Endpoint {
    pub kind: Kind,
    pub local: SocketAddr,
    pub remote: Option<SocketAddr>,
    state: u32,
}
impl Endpoint {
    fn new(local: SocketAddr, peer: Option<SocketAddr>, state: u32) -> Self {
        let kind = if peer.is_none() {
            Kind::Udp
        } else if state == MIB_TCP_STATE_LISTEN as u32 {
            Kind::Listener
        } else {
            Kind::Connection
        };
        Self {
            kind,
            local,
            remote: peer.filter(|_| kind == Kind::Connection),
            state,
        }
    }
    pub fn protocol(&self) -> &'static str {
        match (self.kind == Kind::Udp, self.local.is_ipv4()) {
            (true, true) => "UDP 4",
            (true, false) => "UDP 6",
            (false, true) => "TCP 4",
            (false, false) => "TCP 6",
        }
    }
    pub fn status(&self) -> &'static str {
        if self.kind == Kind::Udp {
            return "Bound";
        }
        match self.state as i32 {
            MIB_TCP_STATE_CLOSED => "Closed",
            MIB_TCP_STATE_LISTEN => "Listening",
            MIB_TCP_STATE_SYN_SENT => "SYN sent",
            MIB_TCP_STATE_SYN_RCVD => "SYN received",
            MIB_TCP_STATE_ESTAB => "Established",
            MIB_TCP_STATE_FIN_WAIT1 => "FIN wait 1",
            MIB_TCP_STATE_FIN_WAIT2 => "FIN wait 2",
            MIB_TCP_STATE_CLOSE_WAIT => "Close wait",
            MIB_TCP_STATE_CLOSING => "Closing",
            MIB_TCP_STATE_LAST_ACK => "Last ACK",
            MIB_TCP_STATE_TIME_WAIT => "Time wait",
            MIB_TCP_STATE_DELETE_TCB => "Deleting",
            _ => "Unknown",
        }
    }
    pub fn same_socket(&self, other: &Self) -> bool {
        (self.kind, self.local, self.remote) == (other.kind, other.local, other.remote)
    }
    pub fn copy_text(&self) -> String {
        format!(
            "{}\t{}\t{}\t{}",
            self.protocol(),
            self.local,
            self.remote.map_or_else(String::new, |v| v.to_string()),
            self.status()
        )
    }
}
#[derive(Default, PartialEq, Eq)]
pub struct Snapshot {
    pub rows: Vec<Endpoint>,
    pub missing: Vec<&'static str>,
}
pub type Outcome = Result<Snapshot, &'static str>;

fn v4(address: u32, port: u32) -> SocketAddr {
    (
        Ipv4Addr::from(address.to_ne_bytes()),
        u16::from_be(port as u16),
    )
        .into()
}
fn v6(address: [u8; 16], scope: u32, port: u32) -> SocketAddr {
    SocketAddr::V6(SocketAddrV6::new(
        address.into(),
        u16::from_be(port as u16),
        0,
        u32::from_be(scope),
    ))
}

// The tables may grow between calls. Reuse one aligned allocation across all
// four families and bound both memory and the number of retries.
fn query(buf: &mut Vec<u32>, tcp: bool, family: u16) -> Option<usize> {
    const LIMIT: usize = 16 * 1024 * 1024;
    for _ in 0..4 {
        let capacity = buf.len() * 4;
        let mut size = capacity as u32;
        let p = buf.as_mut_ptr().cast();
        let status = unsafe {
            if tcp {
                GetExtendedTcpTable(p, &mut size, 0, family.into(), TCP_TABLE_OWNER_PID_ALL, 0)
            } else {
                GetExtendedUdpTable(p, &mut size, 0, family.into(), UDP_TABLE_OWNER_PID, 0)
            }
        };
        let n = size as usize;
        if status == ERROR_SUCCESS {
            return (4..=capacity).contains(&n).then_some(n);
        }
        if status != ERROR_INSUFFICIENT_BUFFER || n <= capacity || n > LIMIT {
            return None;
        }
        buf.resize((n + 4096).min(LIMIT).div_ceil(4), 0);
    }
    None
}

fn valid_size(bytes: usize, count: u32, offset: usize, stride: usize) -> bool {
    bytes
        .checked_sub(offset)
        .is_some_and(|available| count as usize <= available / stride)
}

pub fn read(key: Key) -> Outcome {
    let process = actions::verified(key, PROCESS_SYNCHRONIZE)?;
    let running = || unsafe { WaitForSingleObject(process.0, 0) == WAIT_TIMEOUT };
    if !running() {
        return Err("Process exited.");
    }
    let mut buf = vec![0u32; 4096];
    let mut result = Snapshot::default();
    macro_rules! collect {
        ($name:literal,$tcp:literal,$af:expr,$table:ty,$row:ty,|$r:ident| $convert:expr) => {{
            let start = offset_of!($table, table);
            let stride = size_of::<$row>();
            if query(&mut buf, $tcp, $af).is_some_and(|n| valid_size(n, buf[0], start, stride)) {
                for i in 0..buf[0] as usize {
                    // The SDK rows contain only byte arrays and integers. The
                    // number of complete rows was checked against the buffer.
                    let $r = unsafe {
                        buf.as_ptr()
                            .cast::<u8>()
                            .add(start + i * stride)
                            .cast::<$row>()
                            .read_unaligned()
                    };
                    if $r.dwOwningPid == key.pid {
                        result.rows.push($convert);
                    }
                }
            } else {
                result.missing.push($name);
            }
        }};
    }
    collect!(
        "TCP 4",
        true,
        AF_INET,
        MIB_TCPTABLE_OWNER_PID,
        MIB_TCPROW_OWNER_PID,
        |r| Endpoint::new(
            v4(r.dwLocalAddr, r.dwLocalPort),
            Some(v4(r.dwRemoteAddr, r.dwRemotePort)),
            r.dwState
        )
    );
    collect!(
        "TCP 6",
        true,
        AF_INET6,
        MIB_TCP6TABLE_OWNER_PID,
        MIB_TCP6ROW_OWNER_PID,
        |r| Endpoint::new(
            v6(r.ucLocalAddr, r.dwLocalScopeId, r.dwLocalPort),
            Some(v6(r.ucRemoteAddr, r.dwRemoteScopeId, r.dwRemotePort)),
            r.dwState
        )
    );
    collect!(
        "UDP 4",
        false,
        AF_INET,
        MIB_UDPTABLE_OWNER_PID,
        MIB_UDPROW_OWNER_PID,
        |r| Endpoint::new(v4(r.dwLocalAddr, r.dwLocalPort), None, 0)
    );
    collect!(
        "UDP 6",
        false,
        AF_INET6,
        MIB_UDP6TABLE_OWNER_PID,
        MIB_UDP6ROW_OWNER_PID,
        |r| Endpoint::new(v6(r.ucLocalAddr, r.dwLocalScopeId, r.dwLocalPort), None, 0)
    );
    // The original handle must still be live after the last table read.
    if !running() {
        return Err("Process exited.");
    }
    if result.missing.len() == 4 {
        return Err("Windows could not read the network tables.");
    }
    result.rows.sort_unstable();
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::{TcpListener, TcpStream, UdpSocket};
    #[test]
    fn addresses_and_tables_are_bounded() {
        assert_eq!(
            v4(
                u32::from_ne_bytes([127, 0, 0, 1]),
                0xabcd0000 | u32::from(443u16.to_be())
            )
            .to_string(),
            "127.0.0.1:443"
        );
        let ip = "fe80::1".parse::<std::net::Ipv6Addr>().unwrap();
        assert_eq!(
            v6(ip.octets(), 7u32.to_be(), 80u16.to_be().into()).to_string(),
            "[fe80::1%7]:80"
        );
        assert!(valid_size(28, 1, 4, 24));
        assert!(!valid_size(27, 1, 4, 24));
        assert!(!valid_size(3, 0, 4, 24));
        assert!(!valid_size(4096, u32::MAX, 4, 24));
    }
    #[test]
    fn loopback_process_owns_both_ends_and_a_datagram_socket() {
        let pid = std::process::id();
        let born = crate::collect::times(&crate::collect::open(pid, 0).unwrap())
            .unwrap()
            .0;
        assert!(read(Key {
            pid,
            born: born + 1
        })
        .is_err());
        for addr in ["127.0.0.1:0", "[::1]:0"] {
            let listener = match TcpListener::bind(addr) {
                Ok(s) => s,
                Err(_) if addr.starts_with('[') => continue,
                Err(e) => panic!("{e}"),
            };
            let local = listener.local_addr().unwrap();
            // Some Windows hosts allow binding ::1 while denying outbound
            // IPv6 loopback (WSAEACCES). Still verify the listener and UDP
            // socket there. IPv4 must always exercise both connected ends.
            let connection = match TcpStream::connect(local) {
                Ok(client) => Some((client, listener.accept().unwrap())),
                Err(e) if local.is_ipv6() && e.raw_os_error() == Some(10013) => {
                    eprintln!("Windows denied IPv6 loopback. Checking the IPv6 listener and UDP socket only.");
                    None
                }
                Err(e) => panic!("connecting to {local}: {e}"),
            };
            let socket = UdpSocket::bind(addr).unwrap();
            let udp = socket.local_addr().unwrap();
            let snap = read(Key { pid, born }).unwrap();
            assert!(snap
                .rows
                .iter()
                .any(|e| e.local == local && e.kind == Kind::Listener && e.remote.is_none()));
            if let Some((client, (_stream, peer))) = connection {
                assert!(snap.rows.iter().any(|e| e.local == local
                    && e.remote == Some(peer)
                    && e.status() == "Established"));
                assert!(snap
                    .rows
                    .iter()
                    .any(|e| e.local == client.local_addr().unwrap() && e.remote == Some(local)));
            }
            assert!(snap
                .rows
                .iter()
                .any(|e| e.local == udp && e.kind == Kind::Udp && e.remote.is_none()));
        }
    }
}
