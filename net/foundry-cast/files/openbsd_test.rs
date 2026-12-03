// Exercise the native transport with one datagram per unnumbered HID report.
use super::exchange;
use std::{
    fs::File,
    os::{fd::OwnedFd, unix::net::UnixDatagram},
    thread,
    time::Duration,
};

const CONFIG: &[u8] = &[0xe0, 0x06, 0, 0, 0];
const ADDRESS: &[u8] = &[0xe0, 0x02, 0, 0, 5, 1, 0x80, 0, 0, 44];
const VERSION: &[u8] = &[1, 1, 17, 0, 0x90, 0];

fn pair() -> (File, UnixDatagram) {
    let (host, peer) = UnixDatagram::pair().unwrap();
    peer.set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    (File::from(OwnedFd::from(host)), peer)
}

fn expect_request(peer: &UnixDatagram, command: &[u8]) {
    let mut report = [0; 64];
    assert_eq!(peer.recv(&mut report).unwrap(), report.len());
    assert_eq!(&report[..5], &[1, 1, 5, 0, 0]);
    assert_eq!(
        u16::from_be_bytes([report[5], report[6]]) as usize,
        command.len()
    );
    assert_eq!(&report[7..7 + command.len()], command);
}

fn respond(peer: &UnixDatagram, data: &[u8]) {
    let mut payload = (data.len() as u16).to_be_bytes().to_vec();
    payload.extend_from_slice(data);
    for (seq, chunk) in payload.chunks(59).enumerate() {
        let mut frame = [0; 64];
        frame[..5].copy_from_slice(&[1, 1, 5, 0, seq as u8]);
        frame[5..5 + chunk.len()].copy_from_slice(chunk);
        assert_eq!(peer.send(&frame).unwrap(), frame.len());
    }
}

fn lookup(probes: usize, delayed: usize) {
    let (mut host, peer) = pair();
    let mut address = vec![0x41; 107]; // Multi-report Ethereum public key and address.
    address.extend_from_slice(&[0x90, 0]);
    thread::scope(|s| {
        s.spawn(|| {
            for _ in 0..probes {
                expect_request(&peer, CONFIG);
            }
            respond(&peer, VERSION);
            expect_request(&peer, ADDRESS);
            for _ in 0..delayed {
                respond(&peer, VERSION);
            }
            respond(&peer, &address);
        });
        assert_eq!(exchange(&mut host, 0x0101, ADDRESS).unwrap(), address);
    });
}

#[test]
fn responsive_device() {
    lookup(1, 0);
}

#[test]
fn lost_first_configuration_request() {
    lookup(2, 0);
}

#[test]
fn two_late_configuration_replies_before_address() {
    lookup(3, 2);
}

#[test]
fn silent_device_stops_after_three_probes() {
    let (mut host, peer) = pair();
    let err = exchange(&mut host, 0x0101, ADDRESS).unwrap_err();
    assert!(err.to_string().contains("after three attempts"));
    for _ in 0..3 {
        expect_request(&peer, CONFIG);
    }
    peer.set_nonblocking(true).unwrap();
    assert_eq!(
        peer.recv(&mut [0; 64]).unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
}

#[test]
fn app_error_is_returned_immediately() {
    let (mut host, peer) = pair();
    thread::scope(|s| {
        s.spawn(|| {
            expect_request(&peer, CONFIG);
            respond(&peer, &[0x69, 0x85]);
        });
        assert_eq!(exchange(&mut host, 0x0101, ADDRESS).unwrap(), [0x69, 0x85]);
    });
}

#[test]
fn signing_waits_for_one_response() {
    let (mut host, peer) = pair();
    let sign = [0xe0, 0x08, 0, 0, 1, 42];
    thread::scope(|s| {
        s.spawn(|| {
            expect_request(&peer, &sign);
            thread::sleep(Duration::from_millis(2100));
            peer.set_nonblocking(true).unwrap();
            assert_eq!(
                peer.recv(&mut [0; 64]).unwrap_err().kind(),
                std::io::ErrorKind::WouldBlock
            );
            respond(&peer, &[0x69, 0x85]);
        });
        assert_eq!(exchange(&mut host, 0x0101, &sign).unwrap(), [0x69, 0x85]);
    });
}
