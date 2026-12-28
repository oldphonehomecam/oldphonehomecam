use crate::*;
use domain::hash;

#[test]
fn frames_reassemble_in_any_interleaving() {
    let a: Vec<u8> = (0..200_000u32).map(|i| i as u8).collect();
    let b = vec![7u8; 10];
    let (ha, hb) = (hash(&a), hash(&b));
    let fa: Vec<_> = piece_frames(&ha, &a).collect();
    let fb: Vec<_> = piece_frames(&hb, &b).collect();
    assert_eq!(fa.len(), 4);
    let mut asm = Assembler::default();
    let mut done = vec![];
    for f in [&fa[0], &fb[0], &fa[1], &fa[2], &fa[3]] {
        let (h, p) = decode_bin(f).unwrap();
        if let Some(x) = asm.push(&h, p).unwrap() {
            done.push(x);
        }
    }
    assert_eq!(done, vec![(hb, b), (ha, a)]);
}
