//! Public byte corpus for comparison with Iroha's locked percent-encoding crate.
use percent_encoding::{AsciiSet, CONTROLS, NON_ALPHANUMERIC, percent_decode, percent_encode};

fn emit(bytes: impl IntoIterator<Item = u8>) {
    for byte in bytes {
        print!("{byte} ");
    }
    println!();
}

fn main() {
    const EMPTY: AsciiSet = AsciiSet::EMPTY;
    const CUSTOM: AsciiSet = CONTROLS
        .add(b'%')
        .add(b'/')
        .remove(0)
        .union(EMPTY.add(b'+'));
    const INVERSE: AsciiSet = CUSTOM.complement();
    const URI_COMPONENT: AsciiSet = NON_ALPHANUMERIC
        .remove(b'-')
        .remove(b'.')
        .remove(b'_')
        .remove(b'~');
    let bytes: Vec<_> = (0..=255u8).collect();
    for set in [
        &EMPTY,
        CONTROLS,
        NON_ALPHANUMERIC,
        &CUSTOM,
        &INVERSE,
        &URI_COMPONENT,
    ] {
        emit(percent_encode(&bytes, set).to_string().bytes());
    }
    emit(percent_decode(b"+%2b%%41%Q1%4%61%25FF%fF%00%a%"));
    for high in [true, false] {
        let mut candidates = Vec::new();
        for b in 0..=255u8 {
            let pair = if high { [b, b'0'] } else { [b'0', b] };
            candidates.extend_from_slice(&[b'%', pair[0], pair[1], b'!']);
        }
        emit(percent_decode(&candidates));
    }
}
