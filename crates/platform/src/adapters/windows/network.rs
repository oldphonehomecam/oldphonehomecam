//! The network's size, on Windows 10 and later.

use std::net::IpAddr;

use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::NetworkManagement::IpHelper::{GetAdaptersAddresses, IP_ADAPTER_ADDRESSES_LH};
use windows_sys::Win32::Networking::WinSock::{AF_INET, AF_INET6, AF_UNSPEC, SOCKADDR_IN, SOCKADDR_IN6};

/// The network's mask at `ip`, an address of this computer.
#[allow(
    clippy::cast_ptr_alignment,
    reason = "Windows places each address as its own type needs"
)]
pub fn netmask(ip: IpAddr) -> Option<IpAddr> {
    let mut size = 32 * 1024u32;
    // u64s: the list needs their alignment
    let mut buf: Vec<u64>;
    loop {
        buf = vec![0; size as usize / 8 + 1];
        let list = buf.as_mut_ptr().cast::<IP_ADAPTER_ADDRESSES_LH>();
        let before = size;
        // SAFETY: a live buffer of `size` bytes
        let r = unsafe { GetAdaptersAddresses(u32::from(AF_UNSPEC), 0, std::ptr::null(), list, &raw mut size) };
        if r == ERROR_SUCCESS {
            break;
        }
        // too small: it said how much it needs
        if size <= before || size > 4 << 20 {
            return None;
        }
    }
    // SAFETY: the lists are walked only until their null ends, inside the buffer that is still alive; the
    // family says which address type a pointer refers to
    unsafe {
        let mut adapter = buf.as_ptr().cast::<IP_ADAPTER_ADDRESSES_LH>();
        while let Some(a) = adapter.as_ref() {
            let mut one = a.FirstUnicastAddress;
            while let Some(u) = one.as_ref() {
                if let Some(sa) = u.Address.lpSockaddr.as_ref() {
                    let bits = u32::from(u.OnLinkPrefixLength);
                    let found = match sa.sa_family {
                        AF_INET => {
                            let s = &*u.Address.lpSockaddr.cast::<SOCKADDR_IN>();
                            (
                                IpAddr::from(s.sin_addr.S_un.S_addr.to_ne_bytes()),
                                IpAddr::from(u32::MAX.checked_shl(32 - bits.min(32)).unwrap_or(0).to_be_bytes()),
                            )
                        }
                        AF_INET6 => {
                            let s = &*u.Address.lpSockaddr.cast::<SOCKADDR_IN6>();
                            (
                                IpAddr::from(s.sin6_addr.u.Byte),
                                IpAddr::from(u128::MAX.checked_shl(128 - bits.min(128)).unwrap_or(0).to_be_bytes()),
                            )
                        }
                        _ => (IpAddr::from([0, 0, 0, 0]), IpAddr::from([0, 0, 0, 0])),
                    };
                    if found.0 == ip {
                        return Some(found.1);
                    }
                }
                one = u.Next;
            }
            adapter = a.Next;
        }
    }
    None
}
